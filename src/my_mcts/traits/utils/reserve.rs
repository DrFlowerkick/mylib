// reserve new memory for tree of MCTS

pub trait Reserve {
    fn reserve(&mut self, additional: usize);
}
