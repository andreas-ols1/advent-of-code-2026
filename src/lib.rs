use std::collections::HashMap;
use std::hash::Hash;

pub mod template;

// Use this file to add helper functions and additional modules.
pub trait CountableExt: Iterator {
    fn counts(self) -> HashMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Eq + Hash,
    {
        self.fold(HashMap::new(), |mut map, x| {
            *map.entry(x).or_insert(0) += 1;
            map
        })
    }
}

impl<I: Iterator> CountableExt for I {}
