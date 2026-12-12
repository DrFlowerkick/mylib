// utility traits, which are not required by MCTSAlgo, but may be useful
// for apps using MCTS

mod guaranteed_outcome;
mod prune_to_root;
mod reserve;
mod tree_size;

pub use guaranteed_outcome::*;
pub use prune_to_root::*;
pub use reserve::*;
pub use tree_size::*;

use super::MCTSGame;
