// plain implementation of MCTSNode

use crate::my_mcts::{ExpansionPolicy, SolverPolicy};

use super::{GuaranteedOutcome, Heuristic, MCTSAlgo, MCTSGame, MCTSNode, MCTSObject, UCTCache};

#[derive(Clone)]
pub struct BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    state: G::State,
    uct_cache: UC,
    expansion_policy: A::Expansion,
    solver: A::Solver,
}

impl<G, H, A, UC> MCTSNode<G, H, A> for BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    fn new(state: G::State) -> Self {
        BaseNode {
            state,
            uct_cache: UC::default(),
            expansion_policy: A::Expansion::default(),
            solver: A::Solver::default(),
        }
    }

    fn get_state(&self) -> &G::State {
        &self.state
    }

    // -------------- UCT --------------
    fn calc_exploitation_score(&self) -> f32 {
        self.uct_cache.calc_exploitation_score()
    }

    fn calc_exploration_score(&mut self, parent_visits: usize, mcts_config: &A::Config) -> f32 {
        self.uct_cache.calc_exploration_score(
            parent_visits,
            mcts_config,
            G::previous_player(&self.state),
        )
    }

    fn update_stats(&mut self, result: f32) {
        self.uct_cache.update_stats(result);
    }

    fn get_visits(&self) -> Option<usize> {
        self.uct_cache.get_visits()
    }

    fn get_accumulated_value(&self) -> Option<f32> {
        self.uct_cache.get_accumulated_value()
    }

    // -------------- Expansion --------------
    fn should_expand(
        &self,
        visits: usize,
        num_children: usize,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> bool {
        self.expansion_policy
            .should_expand(visits, num_children, mcts_config, heuristic_config)
    }

    fn pop_expandable_object(
        &mut self,
        current_turn: usize,
        visits: usize,
        num_children: usize,
        force: bool,
        mcts_config: &A::Config,
        heuristic_config: &H::Config,
    ) -> MCTSObject<G> {
        let (state, ep) = (&self.state, &mut self.expansion_policy);
        ep.pop_expandable_object(
            current_turn,
            state,
            visits,
            num_children,
            force,
            mcts_config,
            heuristic_config,
        )
    }

    fn is_fully_expanded(&self) -> bool {
        self.expansion_policy.is_fully_expanded()
    }

    // -------------- Solver --------------
    fn set_outcome(&mut self, outcome: G::Outcome) {
        self.solver
            .set_outcome(outcome, G::current_player(&self.state));
    }
    fn get_outcome(&self) -> Option<G::Outcome> {
        self.solver.get_outcome(G::current_player(&self.state))
    }
    fn filter_selection(&self, child: &Self) -> bool {
        self.solver.filter_selection(&child.solver)
    }
    fn update_solver<'a>(&'a mut self, children: impl Iterator<Item = &'a Self>) -> bool {
        let is_fully_expanded = self.expansion_policy.is_fully_expanded();
        self.solver
            .update(children.map(|c| &c.solver), is_fully_expanded)
    }
    fn filter_select_move(&self, child: &Self) -> bool {
        self.solver.filter_select_move(&child.solver)
    }
}

impl<G, H, A, UC> GuaranteedOutcome<G> for BaseNode<G, H, A, UC>
where
    G: MCTSGame,
    H: Heuristic<G, A::Score>,
    A: MCTSAlgo<G, H>,
    UC: UCTCache<G, A::UCT, A::Config>,
{
    fn get_guaranteed_outcome(&self) -> Option<G::Outcome> {
        self.solver
            .get_guaranteed_outcome(G::current_player(&self.state))
    }
}
