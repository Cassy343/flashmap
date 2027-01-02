use std::{
    borrow::Borrow,
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hash},
};

use hashbrown::{
    HashTable,
    hash_table::{Drain, Entry, Iter},
};

use crate::util::Alias;

#[allow(unreachable_pub)]
pub struct Map<K, V, S = RandomState> {
    table: HashTable<(Alias<K>, Alias<V>)>,
    hash_builder: S,
}

impl<K, V, S> Map<K, V, S> {
    #[inline]
    pub(crate) fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self {
            table: HashTable::with_capacity(capacity),
            hash_builder,
        }
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.table.len()
    }

    #[cfg(test)]
    #[inline]
    pub(crate) fn capacity(&self) -> usize {
        self.table.capacity()
    }

    #[inline]
    pub(crate) fn iter(&self) -> Iter<'_, (Alias<K>, Alias<V>)> {
        self.table.iter()
    }

    #[inline]
    pub(crate) fn drain(&mut self) -> Drain<'_, (Alias<K>, Alias<V>)> {
        self.table.drain()
    }
}

impl<K, V, S> Map<K, V, S>
where
    S: BuildHasher,
{
    #[inline]
    pub(crate) fn hash_one<Q>(&self, key: &Q) -> u64
    where
        Q: Hash + ?Sized,
    {
        self.hash_builder.hash_one(key)
    }

    #[inline]
    pub(crate) fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q> + Eq + Hash,
        Q: Hash + Eq + ?Sized,
    {
        let hash = self.hash_one(key);
        self.table
            .find(hash, |(k, _)| <K as Borrow<Q>>::borrow(k) == key)
            .is_some()
    }

    #[inline]
    pub(crate) fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q> + Eq + Hash,
        Q: Hash + Eq + ?Sized,
    {
        let hash = self.hash_one(key);
        self.table
            .find(hash, |(k, _)| <K as Borrow<Q>>::borrow(k) == key)
            .map(|(_, v)| &**v)
    }
}

impl<K, V, S> Map<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher,
{
    #[inline]
    pub(crate) fn entry_hashed(&mut self, hash: u64, key: &K) -> Entry<'_, (Alias<K>, Alias<V>)> {
        let hash_builder = &self.hash_builder;
        self.table.entry(
            hash,
            |(k, _)| &**k == key,
            |(k, _)| hash_builder.hash_one(&**k),
        )
    }

    #[inline]
    pub(crate) fn insert_unique_hashed(&mut self, hash: u64, key: Alias<K>, value: Alias<V>) {
        let hash_builder = &self.hash_builder;
        self.table
            .insert_unique(hash, (key, value), |(k, _)| hash_builder.hash_one(&**k));
    }

    #[inline]
    pub(crate) fn find_mut_hashed(&mut self, hash: u64, key: &K) -> Option<&mut Alias<V>> {
        self.table
            .find_mut(hash, |(k, _)| &**k == key)
            .map(|(_, v)| v)
    }

    #[inline]
    pub(crate) fn remove_entry_hashed(
        &mut self,
        hash: u64,
        key: &K,
    ) -> Option<(Alias<K>, Alias<V>)> {
        self.table
            .find_entry(hash, |(k, _)| &**k == key)
            .ok()
            .map(|entry| entry.remove().0)
    }

    #[inline]
    pub(crate) fn reserve(&mut self, additional: usize) {
        let hash_builder = &self.hash_builder;
        self.table
            .reserve(additional, |(k, _)| hash_builder.hash_one(&**k));
    }
}
