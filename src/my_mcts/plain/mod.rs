// plain implementation of mcts traits
// - a plain implementation of MCTSNode
// - a base implementation of MCTSTree, using Vec to store nodes of type MCTSNode
//   and edges. An edge contains the ID of a child of a node and the corresponding
//   move, which creates this child.
// - a base implementation of MCTSAlgo, using all defined traits of MCTS

mod algo;
mod tree;

pub use algo::*;
pub use tree::*;

use super::{
    BaseEdge, BaseNode, BfsWalker, ExpansionPolicy, GuaranteedOutcome, Heuristic, MCTSAlgo,
    MCTSConfig, MCTSEdge, MCTSGame, MCTSNode, MCTSObject, MCTSTree, MoveStats, PruneToRoot,
    Reserve, SelectMovePolicy, SimulationPolicy, SimulationScore, SolverPolicy,
    TranspositionHashMap, TranspositionTable, TreeSize, TwoPlayerScore, UCTPolicy, UCTStatsPolicy,
};
