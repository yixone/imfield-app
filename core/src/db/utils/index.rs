use std::{collections::HashMap, hash::Hash};

/// Provides indexing operations for vectors of values
///
/// Allows consuming a vector and organizing its elements into hash maps
/// using key derived from each element
pub trait IndexableVec<T> {
    /// Consumes the vector and indexing its elements by a derived key
    fn try_index<F, K>(self, f: F) -> HashMap<K, T>
    where
        F: Fn(&T) -> K,
        K: Eq + Hash;

    /// Consumes the vector and groups its elements by a derived key
    fn try_index_group<F, K>(self, f: F) -> HashMap<K, Vec<T>>
    where
        F: Fn(&T) -> K,
        K: Eq + Hash;
}

impl<T: Sized> IndexableVec<T> for Vec<T> {
    fn try_index<F, K>(self, f: F) -> HashMap<K, T>
    where
        F: Fn(&T) -> K,
        K: Eq + Hash,
    {
        let mut idx = HashMap::with_capacity(self.len());

        for i in self {
            let key = f(&i);
            idx.insert(key, i);
        }

        idx
    }

    fn try_index_group<F, K>(self, f: F) -> HashMap<K, Vec<T>>
    where
        F: Fn(&T) -> K,
        K: Eq + Hash,
    {
        let mut idx = HashMap::with_capacity(self.len());

        for i in self {
            let key = f(&i);
            idx.entry(key).or_insert(Vec::with_capacity(1)).push(i);
        }

        idx
    }
}
