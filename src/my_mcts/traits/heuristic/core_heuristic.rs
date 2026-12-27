// Heuristic is the core trait to the define heuristic of the game, which is represented by MCTSGame.
// It defines types for
//  - configuration of heuristic
//  - caching
//
// Heuristic depends upon MCTSGame for State and Move type amongst others.

use super::{HeuristicConfig, MCTSGame, SimulationScore};

pub trait Heuristic<G: MCTSGame, S: SimulationScore<G>>: Clone + Sync + Send {
    type Config: HeuristicConfig + Clone + Sync + Send;

    //
    fn evaluate_state(state: &G::State, heuristic_config: &Self::Config) -> S;
    // You may save heuristic data inside state. This data is updated with
    // update_state(). If you do so, implement evaluate_state() to read this
    // heuristic data from state.
    // During simulation update_state() is NOT explicitly called. If you want to use
    // it, you have to impl it inside select_object() of SimulationPolicy.
    // The reason behind this is, that you sometimes do not want to use
    // heuristic during simulation. Therefore we do not enabled it by default.
    fn update_state(state: &mut G::State, heuristic_config: &Self::Config);
}
