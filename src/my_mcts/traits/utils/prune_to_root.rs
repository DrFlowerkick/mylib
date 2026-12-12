// if root of tree is set to new root, this util may be used to remove all nodes before new root

pub trait PruneToRoot {
    fn prune_to_root(&mut self);
    // pred input: total size of tree and size of tree from root
    fn prune_to_root_if<F>(&mut self, pred: F)
    where
        F: Fn(usize, usize) -> bool;
}
