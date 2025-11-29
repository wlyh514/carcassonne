
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub struct UnionFind<T>
where
    T: Eq + Hash + Clone,
{
    parent: HashMap<T, T>,
    rank: HashMap<T, usize>,
}

impl<T> UnionFind<T>
where
    T: Eq + Hash + Clone,
{
    pub fn new() -> Self {
        Self {
            parent: HashMap::new(),
            rank: HashMap::new(),
        }
    }

    pub fn make_set(&mut self, x: T) {
        self.parent.entry(x.clone()).or_insert(x.clone());
        self.rank.entry(x).or_insert(0);
    }

    pub fn find(&mut self, x: &T) -> Option<T> {
        let mut px = self.parent.get(x)?.clone();
        if &px != x {
            // Path compression
            px = self.find(&px)?;
            self.parent.insert(x.clone(), px.clone());
        }
        Some(px)
    }

    pub fn union(&mut self, x: &T, y: &T) {
        let x_root = match self.find(x) {
            Some(r) => r,
            None => return,
        };
        let y_root = match self.find(y) {
            Some(r) => r,
            None => return,
        };
        if x_root == y_root {
            return;
        }
        let x_rank = *self.rank.get(&x_root).unwrap_or(&0);
        let y_rank = *self.rank.get(&y_root).unwrap_or(&0);

        if x_rank < y_rank {
            self.parent.insert(x_root, y_root);
        } else if x_rank > y_rank {
            self.parent.insert(y_root, x_root.clone());
        } else {
            self.parent.insert(y_root, x_root.clone());
            self.rank.insert(x_root, x_rank + 1);
        }
    }

    pub fn connected(&mut self, x: &T, y: &T) -> bool {
        match (self.find(x), self.find(y)) {
            (Some(rx), Some(ry)) => rx == ry,
            _ => false,
        }
    }

    /// Returns a vector of sets, where each set is the representatives and members of a disjoint set.
    pub fn sets(&self) -> Vec<HashSet<T>> 
    where 
        T: Eq + Hash + Clone,
    {
        let mut parent_map: HashMap<T, HashSet<T>> = HashMap::new();
        for key in self.parent.keys() {
            // Find the root/representative of each key
            let mut current = key;
            while let Some(parent) = self.parent.get(current) {
                if parent == current {
                    break;
                }
                current = parent;
            }
            parent_map.entry(current.clone()).or_default().insert(key.clone());
        }
        parent_map.into_values().collect()
    }
}
