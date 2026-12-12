// provide tree size of MCTS tree

pub trait TreeSize {
    fn get_tree_size(&self) -> usize;
}
