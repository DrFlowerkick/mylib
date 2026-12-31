// base implementations for all caching traits including TranspositionTable

use super::{Reserve, TranspositionTable};
use std::{collections::HashMap, ops::SubAssign};

// base implementation of TranspositionTable

#[derive(Clone)]
pub struct NoTranspositionTable {}

impl<State, ID> TranspositionTable<State, ID> for NoTranspositionTable {
    fn new(_expected_num_nodes: usize) -> Self {
        NoTranspositionTable {}
    }
}

#[derive(Clone)]
pub struct TranspositionHashMap<State, ID>
where
    State: Eq + std::hash::Hash + Clone + Sync + Send,
    ID: Clone + Sync + Send,
{
    pub table: HashMap<State, ID>,
}

impl<State, ID> TranspositionTable<State, ID> for TranspositionHashMap<State, ID>
where
    State: Eq + std::hash::Hash + Clone + Sync + Send,
    ID: Copy + Clone + Sync + Send + PartialOrd + SubAssign,
{
    fn new(expected_num_nodes: usize) -> Self {
        Self {
            table: HashMap::with_capacity(expected_num_nodes),
        }
    }

    fn get(&self, state: &State) -> Option<&ID> {
        self.table.get(state)
    }

    fn insert(&mut self, state: State, value: ID) {
        // make sure that always a state is given to insert.
        assert!(self.table.insert(state, value).is_none());
    }

    fn update_ids(&mut self, min_id: ID) {
        // calling count to "execute" the iterator
        self.table
            .extract_if(|_k, v| {
                if *v >= min_id {
                    *v -= min_id;
                    false
                } else {
                    true
                }
            })
            .count();
    }

    fn clear(&mut self) {
        self.table.clear();
    }
}

impl<State, ID> Reserve for TranspositionHashMap<State, ID>
where
    State: Eq + std::hash::Hash + Clone + Sync + Send,
    ID: Clone + Sync + Send,
{
    fn reserve(&mut self, additional: usize) {
        self.table.reserve(additional);
    }
}
