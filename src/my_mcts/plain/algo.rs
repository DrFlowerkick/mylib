// Plain implementation of MCTS

use crate::my_mcts::MCTSObject;

use super::{
    ExpansionPolicy, Heuristic, MCTSAlgo, MCTSConfig, MCTSGame, MCTSTree, MoveStats,
    SelectMovePolicy, SimulationPolicy, SimulationScore, SolverPolicy, TwoPlayerScore, UCTPolicy,
};

pub type TwoPlayerPlainMCTS<G, H, MC, UP, EP, SP, MP, SO> =
    PlainMCTS<G, H, MC, UP, EP, SP, TwoPlayerScore, MP, SO>;

// Use PlainMCTS with your specific implementations of the MCTS traits.
#[derive(Clone, Copy)]
pub struct PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig<G::Player>,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    pub mcts_config: MC,
    pub heuristic_config: H::Config,
    phantom: std::marker::PhantomData<(UP, EP, SP, MP, SO)>,
}

impl<G, H, MC, UP, EP, SP, SS, MP, SO> PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig<G::Player>,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    pub fn new(mcts_config: MC, heuristic_config: H::Config) -> Self {
        Self {
            mcts_config,
            heuristic_config,
            phantom: std::marker::PhantomData,
        }
    }
}

impl<G, H, MC, UP, EP, SP, SS, MP, SO> MCTSAlgo<G, H>
    for PlainMCTS<G, H, MC, UP, EP, SP, SS, MP, SO>
where
    G: MCTSGame,
    H: Heuristic<G, SS>,
    MC: MCTSConfig<G::Player>,
    UP: UCTPolicy<G, MC>,
    EP: ExpansionPolicy<G, SS, H, MC>,
    SP: SimulationPolicy<G, SS, H, MC>,
    SS: SimulationScore<G>,
    MP: SelectMovePolicy<G>,
    SO: SolverPolicy<G>,
{
    type Config = MC;
    type UCT = UP;
    type Expansion = EP;
    type Simulation = SP;
    type MoveSelect = MP;
    type Solver = SO;
    type Score = SS;

    fn set_root(
        &self,
        state: &G::State,
        tree: &mut impl MCTSTree<G, H, Self>,
        max_depth: usize,
    ) -> bool {
        // check for state in tree limited by max_depth
        if let Some(root_id) = tree.root_id()
            && let Some(node_of_state_id) = tree.get_node_id(state, root_id, max_depth)
        {
            tree.set_root(node_of_state_id);
            return true;
        }
        // state not found -> reinitialize root
        tree.init_root(state.clone());
        false
    }

    fn iterate(
        &self,
        tree: &mut impl MCTSTree<G, H, Self>,
        current_turn: usize,
    ) -> Option<G::Outcome> {
        let mut current_path_node = tree.root_path_node();
        if let Some(outcome) = tree.get_target_outcome(current_path_node) {
            return Some(outcome);
        }

        let mut path = vec![current_path_node];

        /* ----------------- Select & Expand ----------------- */
        // Select and expand until at least one new child is created or a leaf without children is found.
        // We need to place the selection and expansion in a loop, because it can happen that we reach a
        // node with no children, but all possible moves lead to states that are already in the
        // transposition table. In this case we cannot create any new child nodes, but we also cannot
        // simulate the node, since it has no children. Therefore we need to continue selection from the last
        // node in the path, which is now linked to one or mode nodes in the transposition table. The selection
        // can now continue to these newly linked nodes.

        'selection_and_expansion: loop {
            let mut force_expansion = false;
            // Selection
            while tree.count_children(tree.target(current_path_node)) > 0 {
                // if target is solved, return outcome
                if tree.get_target_outcome(current_path_node).is_some() {
                    break 'selection_and_expansion;
                }

                // check expansion policy
                if tree.should_target_expand(
                    current_path_node,
                    &self.mcts_config,
                    &self.heuristic_config,
                ) {
                    break;
                }

                // select child with best uct
                // There are 3 possible results:
                // 1.) best uct returned -> extend path and move on with selection
                // 2.) not fully expanded AND all expanded children filtered by solver -> force expansion
                // 3.) fully expanded and current_node solver state was not up to date (may happen with
                //     transposition table) -> parent solver state was updated and is now solved
                //     -> exit expansion and selection with current_path_node
                match tree.select_child_with_best_uct(current_path_node, &self.mcts_config) {
                    Ok(best_path_node) => {
                        path.push(best_path_node);
                        current_path_node = best_path_node;
                    }
                    Err(true) => {
                        // Force expansion
                        force_expansion = true;
                        break;
                    }
                    Err(false) => {
                        // fully expanded
                        break 'selection_and_expansion;
                    }
                }
            }

            // Expansion
            // path.len() > 1 -> path is not at root
            let current_id = tree.target(current_path_node);
            if (tree.get_target_visits(current_path_node) == 0 && path.len() > 1)
                || tree.get_target_outcome(current_path_node).is_some()
                || G::evaluate(tree.get_node_state(current_id)).is_some()
            {
                // If the node is not root and has not been visited yet or is terminal, we need to simulate it.
                break 'selection_and_expansion;
            }

            // If the node has been visited and is not terminal or if we are at root, we need to expand it.
            let mut selected_path_node = None;

            // generate new children nodes from expandable objects
            loop {
                let (new_state, mv) = match tree.pop_target_expandable_object(
                    current_turn,
                    current_path_node,
                    force_expansion,
                    &self.mcts_config,
                    &self.heuristic_config,
                ) {
                    MCTSObject::Move(mv) => {
                        let mut ns = G::apply_move(tree.get_node_state(current_id), &mv);
                        H::update_state(&mut ns, &self.heuristic_config);
                        (ns, mv)
                    }
                    MCTSObject::State(mv, st) => (st, mv),
                    MCTSObject::None => break,
                };
                if let Some(cached_node_id) = tree.get_cached_node_id(&new_state) {
                    let linked_path_node = tree.link_child(current_id, mv, cached_node_id);
                    if tree.get_target_visits(linked_path_node) == 0 {
                        // Node does exist, but has not been visited yet. This can happen, if the node was created
                        // in a previous iteration, but has not been selected yet.
                        selected_path_node = Some(linked_path_node);
                    } else {
                        // The existing node has already been visited. We select linked_path_node as current_path_node,
                        // add linked_path_node to path, and go back to selection.
                        path.push(linked_path_node);
                        current_path_node = linked_path_node;
                        continue 'selection_and_expansion;
                    }
                } else {
                    let new_child_path_node = tree.add_child(current_id, mv, new_state);
                    selected_path_node = Some(new_child_path_node);
                }
            }

            let Some(selected_path_node) = selected_path_node else {
                panic!(
                    "if a node is not final, there should always be at least on expandable move."
                );
            };
            path.push(selected_path_node);
            current_path_node = selected_path_node;
            break;
        }

        /* ----------------- Simulation ----------------- */
        // simulation result is expected as follows:
        // 1.0: win for me
        // 0.5: tie
        // 0.0: win for opponent
        // or some heuristic value between 0.0 and 1.0
        // WinDrawLoss implementation of GameOutcome provides these values with fn to_score()
        let mut current_state = tree.get_node_state(tree.target(current_path_node)).clone();
        let simulation_result: SS =
            if let Some(outcome) = tree.get_target_outcome(current_path_node) {
                // node is already solved -> use solved score
                outcome.into()
            } else if let Some(outcome) = G::evaluate(&current_state) {
                // leaf is terminal -> set outcome of leaf ...
                tree.set_node_outcome(tree.target(current_path_node), outcome);
                // ... and return outcome as score
                outcome.into()
            } else {
                let mut depth = 0;
                loop {
                    // check for heuristic cutoff
                    if let Some(heuristic) = SP::should_cutoff(
                        current_turn,
                        &current_state,
                        depth,
                        &self.mcts_config,
                        &self.heuristic_config,
                    ) {
                        break heuristic;
                    }

                    // set next state with move provided by simulation policy (default is random
                    // selection of available moves)
                    current_state = match SP::select_object(
                        current_turn,
                        &current_state,
                        depth,
                        &self.mcts_config,
                        &self.heuristic_config,
                    ) {
                        MCTSObject::Move(mv) => G::apply_move(&current_state, &mv),
                        MCTSObject::State(_, st) => st,
                        MCTSObject::None => panic!("No available object"),
                    };
                    depth += 1;

                    // check for terminal state
                    if let Some(outcome) = G::evaluate(&current_state) {
                        break outcome.into();
                    }
                }
            };

        /* ----------------- Back Propagation ----------------- */
        // unwrap() is save, since path is always at least one element long.
        let mut previous_solver_changed = tree.get_target_outcome(*path.last().unwrap()).is_some();
        for path_node in path.into_iter().rev() {
            tree.update_stats(path_node, simulation_result);
            previous_solver_changed = tree.update_solver(path_node, previous_solver_changed)
        }
        None
    }

    fn select_move<'a>(&'a self, tree: &'a mut impl MCTSTree<G, H, Self>) -> (&'a G::Move, f32) {
        let root_id = tree
            .root_id()
            .expect("Root node must be initialized before selecting a move");
        // make sure tree solver is up to date
        tree.update_root_solver();
        let candidates = tree
            .get_children_path_nodes(root_id)
            .filter(|pn| tree.filter_select_move(*pn))
            .filter_map(|pn| {
                let visits_from_parent = tree.get_visits_from_parent(pn);
                (visits_from_parent > 0).then(|| {
                    (
                        tree.get_move(pn).expect("expected move"),
                        MoveStats {
                            visits_from_parent,
                            accumulated_value: tree.get_target_accumulated_value(pn),
                            acc_visits: tree.get_target_visits(pn),
                        },
                    )
                })
            });
        Self::MoveSelect::select(candidates).expect("expect move")
    }
}
