// provide guaranteed outcome of MCTS tree

use super::MCTSGame;

pub trait GuaranteedOutcome<G: MCTSGame> {
    fn get_guaranteed_outcome(&self) -> Option<G::Outcome>;
}
