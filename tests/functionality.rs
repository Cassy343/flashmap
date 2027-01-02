//! Tests the functionality of the map. IE, these test focus on making sure map operations like
//! insert/remove etc. work as expected.
//!
//! Many of these tests are modified versions of the unit tests here:
//! https://github.com/rust-lang/hashbrown/blob/83a2a98131212f5999479b885188b85c0c8a79d6/src/map.rs

mod util;

use std::ops::Deref;

#[test]
pub fn insert() {
    let (mut write, read) = flashmap::new::<Box<u32>, Box<u32>>();
    assert_eq!(read.guard().len(), 0);
    assert!(write.guard().insert(Box::new(1), Box::new(2)).is_none());
    assert_eq!(read.guard().len(), 1);
    assert!(write.guard().insert(Box::new(2), Box::new(4)).is_none());
    assert_eq!(read.guard().len(), 2);
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
    assert_eq!(**write.guard().get(&2).unwrap(), 4);
    assert_eq!(**write.guard().insert(Box::new(1), Box::new(3)).unwrap(), 2);
    assert_eq!(read.guard().len(), 2);
    assert_eq!(**write.guard().get(&1).unwrap(), 3);
    assert_eq!(**read.guard().get(&1).unwrap(), 3);
}

#[test]
fn test_empty_remove() {
    let (mut write, _read) = flashmap::new::<u32, u32>();
    assert!(write.guard().remove(0).is_none());
}

#[test]
fn test_empty_iter() {
    let (mut _write, read) = flashmap::new::<u32, u32>();
    assert!(read.guard().iter().next().is_none());
    assert!(read.guard().keys().next().is_none());
    assert!(read.guard().values().next().is_none());
    assert!(read.guard().is_empty());
}

#[test]
fn test_lots_of_insertions() {
    if cfg!(miri) {
        println!("This test will take a few seconds when run with miri.");
    }

    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();

    const MIN: i32 = 0;
    const MID: i32 = 10;
    const MAX: i32 = 20;

    // Try this a few times to make sure we never screw up the map's internal state.
    for _ in 0..10 {
        assert!(read.guard().is_empty());

        for i in MIN..MID {
            assert!(write.guard().insert(Box::new(i), Box::new(i)).is_none());

            for j in MIN..=i {
                assert_eq!(read.guard().get(&j).map(Deref::deref), Some(&j));
            }

            for j in i + 1..MID {
                assert_eq!(read.guard().get(&j).map(Deref::deref), None);
            }
        }

        for i in MID..MAX {
            assert!(!read.guard().contains_key(&i));
        }

        // remove forwards
        for i in MIN..MID {
            assert!(write.guard().remove(Box::new(i)).is_some());

            for j in MIN..=i {
                assert!(!read.guard().contains_key(&j));
            }

            for j in i + 1..MID {
                assert!(read.guard().contains_key(&j));
            }
        }

        for i in MIN..MID {
            assert!(!read.guard().contains_key(&i));
        }

        for i in MIN..MID {
            assert!(write.guard().insert(Box::new(i), Box::new(i)).is_none());
        }

        // remove backwards
        for i in (MIN..MID).rev() {
            assert!(write.guard().remove(Box::new(i)).is_some());

            for j in i..MID {
                assert!(!read.guard().contains_key(&j));
            }

            for j in MIN..i {
                assert!(read.guard().contains_key(&j));
            }
        }
    }
}

#[test]
fn test_replace() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    let mut guard = write.guard();
    assert!(guard.insert(Box::new(1), Box::new(12)).is_none());
    assert!(guard.insert(Box::new(2), Box::new(8)).is_none());
    assert!(guard.insert(Box::new(5), Box::new(14)).is_none());
    drop(guard);
    let new = 100;
    write
        .guard()
        .replace(Box::new(5), |_| Box::new(new))
        .unwrap();
    assert_eq!(read.guard().get(&5).map(Deref::deref), Some(&new));
}

#[test]
fn test_insert_overwrite() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    assert!(write.guard().insert(Box::new(1), Box::new(2)).is_none());
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
    assert!(write.guard().insert(Box::new(1), Box::new(3)).is_some());
    assert_eq!(**read.guard().get(&1).unwrap(), 3);
}

#[test]
fn test_insert_conflicts() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    let mut guard = write.guard();
    assert!(guard.insert(Box::new(1), Box::new(2)).is_none());
    assert!(guard.insert(Box::new(5), Box::new(3)).is_none());
    assert!(guard.insert(Box::new(9), Box::new(4)).is_none());
    guard.publish();
    assert_eq!(**read.guard().get(&9).unwrap(), 4);
    assert_eq!(**read.guard().get(&5).unwrap(), 3);
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
}

#[test]
fn test_conflict_remove() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    assert!(write.guard().insert(Box::new(1), Box::new(2)).is_none());
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
    assert!(write.guard().insert(Box::new(5), Box::new(3)).is_none());
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
    assert_eq!(**read.guard().get(&5).unwrap(), 3);
    assert!(write.guard().insert(Box::new(9), Box::new(4)).is_none());
    assert_eq!(**read.guard().get(&1).unwrap(), 2);
    assert_eq!(**read.guard().get(&5).unwrap(), 3);
    assert_eq!(**read.guard().get(&9).unwrap(), 4);
    assert!(write.guard().remove(Box::new(1)).is_some());
    assert_eq!(**read.guard().get(&9).unwrap(), 4);
    assert_eq!(**read.guard().get(&5).unwrap(), 3);
}

#[test]
fn test_is_empty() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    assert!(write.guard().insert(Box::new(1), Box::new(2)).is_none());
    assert!(!read.guard().is_empty());
    assert!(write.guard().remove(Box::new(1)).is_some());
    assert!(write.guard().is_empty() && read.guard().is_empty());
}

#[test]
fn test_remove() {
    let (mut write, _read) = flashmap::new::<Box<i32>, Box<i32>>();
    write.guard().insert(Box::new(1), Box::new(2));
    assert_eq!(**write.guard().remove(Box::new(1)).unwrap(), 2);
    assert!(write.guard().remove(Box::new(1)).is_none());
}

#[test]
fn test_iterate() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();
    let mut guard = write.guard();
    for i in 0..32 {
        assert!(guard.insert(Box::new(i), Box::new(i * 2)).is_none());
    }
    drop(guard);
    assert_eq!(read.guard().len(), 32);

    let mut observed: u32 = 0;

    for (k, v) in read.guard().iter() {
        assert_eq!(**v, **k * 2);
        observed |= 1 << **k;
    }
    assert_eq!(observed, 0xFFFF_FFFF);
}

#[test]
fn test_keys() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<char>>();

    let mut guard = write.guard();
    guard.insert(Box::new(1), Box::new('a'));
    guard.insert(Box::new(2), Box::new('b'));
    guard.insert(Box::new(3), Box::new('c'));
    drop(guard);

    let keys: Vec<_> = read.guard().keys().map(|k| **k).collect();
    assert_eq!(keys.len(), 3);
    assert!(keys.contains(&1));
    assert!(keys.contains(&2));
    assert!(keys.contains(&3));
}

#[test]
fn test_values() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<char>>();

    let mut guard = write.guard();
    guard.insert(Box::new(1), Box::new('a'));
    guard.insert(Box::new(2), Box::new('b'));
    guard.insert(Box::new(3), Box::new('c'));
    drop(guard);

    let values: Vec<_> = read.guard().values().map(|v| **v).collect();
    assert_eq!(values.len(), 3);
    assert!(values.contains(&'a'));
    assert!(values.contains(&'b'));
    assert!(values.contains(&'c'));
}

#[test]
fn complex_oplog() {
    let (mut write, read) = flashmap::new::<Box<i32>, Box<i32>>();

    let mut guard = write.guard();
    guard.insert(Box::new(10), Box::new(20));
    guard.insert(Box::new(20), Box::new(40));
    guard.insert(Box::new(40), Box::new(80));
    guard.insert(Box::new(10), Box::new(10));
    guard.replace(Box::new(20), |_| Box::new(20));
    guard.remove(Box::new(20));
    guard.remove(Box::new(40));
    guard.insert(Box::new(40), Box::new(100));
    drop(guard);

    let guard = read.guard();
    assert_eq!(**guard.get(&10).unwrap(), 10);
    assert!(guard.get(&20).is_none());
    assert_eq!(**guard.get(&40).unwrap(), 100);
}

#[test]
#[should_panic]
#[cfg(not(miri))] // This test leaks memory, but that's expected
fn invalid_reclamation() {
    let (mut w1, _r1) = flashmap::new::<Box<i32>, Box<i32>>();
    let (w2, _r2) = flashmap::new::<Box<i32>, Box<i32>>();

    let mut guard = w1.guard();
    guard.insert(Box::new(1), Box::new(1));
    let leaked = guard
        .remove(Box::new(1))
        .map(flashmap::Evicted::leak)
        .unwrap();
    drop(guard);
    w2.reclaim_one(leaked);
}

#[test]
#[should_panic]
#[cfg(not(miri))] // This test leaks memory, but that's expected
fn invalid_lazy_drop() {
    let (mut w1, _r1) = flashmap::new::<Box<i32>, Box<i32>>();
    let (mut w2, _r2) = flashmap::new::<Box<i32>, Box<i32>>();

    let mut guard = w1.guard();
    guard.insert(Box::new(1), Box::new(1));
    let leaked = guard
        .remove(Box::new(1))
        .map(flashmap::Evicted::leak)
        .unwrap();
    w2.guard().drop_lazily(leaked);
    drop(guard);
}

#[test]
fn custom_cloned_hasher_with_distinct_seed() {
    use std::{
        hash::{BuildHasher, Hasher},
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
        },
    };

    struct SeedChangingHasher {
        seed: u64,
        next: Arc<AtomicU64>,
    }

    impl SeedChangingHasher {
        fn new(seed: u64) -> Self {
            Self {
                seed,
                next: Arc::new(AtomicU64::new(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))),
            }
        }
    }

    impl Clone for SeedChangingHasher {
        fn clone(&self) -> Self {
            let seed = self
                .next
                .fetch_add(0x517C_C1B7_2722_0A95, Ordering::Relaxed);
            Self {
                seed,
                next: Arc::clone(&self.next),
            }
        }
    }

    struct SeededHasher(u64);

    impl Hasher for SeededHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            for &b in bytes {
                self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3) ^ u64::from(b);
            }
        }
    }

    impl BuildHasher for SeedChangingHasher {
        type Hasher = SeededHasher;

        fn build_hasher(&self) -> Self::Hasher {
            SeededHasher(self.seed)
        }
    }

    let (mut write, read) = unsafe {
        flashmap::Builder::new()
            .with_hasher(SeedChangingHasher::new(1))
            .build::<u64, Box<u64>>()
    };

    // Populate first map, publish, then trigger replay onto second map with different seed
    {
        let mut guard = write.guard();
        for k in 0..64u64 {
            assert!(guard.insert(k, Box::new(k * 10)).is_none());
        }
        guard.publish();
    }

    // Mutate second map (flushing first batch first), exercising InsertUnique, Replace, Remove, leak
    let leaked_val;
    {
        let mut guard = write.guard();
        for k in 0..64u64 {
            assert_eq!(**guard.get(&k).unwrap(), k * 10);
        }
        let evicted = guard.replace(0, |v| Box::new(**v + 1)).unwrap();
        assert_eq!(**evicted, 0);
        let evicted_ow = guard.insert(1, Box::new(111)).unwrap();
        assert_eq!(**evicted_ow, 10);
        leaked_val = flashmap::Evicted::leak(evicted_ow);
        assert_eq!(**guard.remove(2).unwrap(), 20);
        assert!(guard.insert(64, Box::new(640)).is_none());
        guard.publish();
    }

    // Flush second batch onto first map and verify both reader and writer views
    {
        let guard = write.guard();
        assert_eq!(**guard.get(&0).unwrap(), 1);
        assert_eq!(**guard.get(&1).unwrap(), 111);
        assert!(guard.get(&2).is_none());
        assert_eq!(**guard.get(&64).unwrap(), 640);
        assert_eq!(guard.len(), 64);
    }

    let rg = read.guard();
    assert_eq!(**rg.get(&0).unwrap(), 1);
    assert_eq!(**rg.get(&1).unwrap(), 111);
    assert!(rg.get(&2).is_none());
    assert_eq!(**rg.get(&64).unwrap(), 640);
    drop(rg);

    assert_eq!(*write.reclaim_one(leaked_val), 10);
}

#[test]
fn custom_hasher_generator_distinct_seeds() {
    use std::{
        hash::{BuildHasher, Hasher},
        sync::atomic::{AtomicU64, Ordering},
    };

    static GEN_SEED: AtomicU64 = AtomicU64::new(100);

    struct GenBuildHasher(u64);
    struct GenHasher(u64);

    impl Hasher for GenHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            for &b in bytes {
                self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(b));
            }
        }
    }

    impl BuildHasher for GenBuildHasher {
        type Hasher = GenHasher;

        fn build_hasher(&self) -> Self::Hasher {
            GenHasher(self.0)
        }
    }

    fn make_hasher() -> GenBuildHasher {
        GenBuildHasher(GEN_SEED.fetch_add(0x1234_5678, Ordering::Relaxed))
    }

    let (mut write, read) = unsafe {
        flashmap::Builder::new()
            .with_hasher_generator(make_hasher)
            .build::<u64, u64>()
    };

    {
        let mut guard = write.guard();
        for k in 0..32u64 {
            guard.insert(k, k + 100);
        }
        guard.publish();
    }
    {
        let mut guard = write.guard();
        guard.replace(5, |v| v + 1);
        guard.remove(10);
        guard.insert(32, 132);
        guard.publish();
    }
    {
        let guard = write.guard();
        assert_eq!(guard.len(), 32);
        assert_eq!(*guard.get(&5).unwrap(), 106);
        assert!(guard.get(&10).is_none());
        assert_eq!(*guard.get(&32).unwrap(), 132);
    }
    let rg = read.guard();
    assert_eq!(*rg.get(&5).unwrap(), 106);
    assert!(rg.get(&10).is_none());
    assert_eq!(*rg.get(&32).unwrap(), 132);
}

#[test]
fn noop_write_guard_and_lazy_drop_only_guard() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    struct Tracked {
        val: u64,
        drops: Arc<AtomicUsize>,
    }

    impl Drop for Tracked {
        fn drop(&mut self) {
            self.drops.fetch_add(1, Ordering::Relaxed);
        }
    }

    let drops = Arc::new(AtomicUsize::new(0));
    let mk = |val| Tracked {
        val,
        drops: Arc::clone(&drops),
    };

    let (mut write, read) = flashmap::new::<u64, Tracked>();
    {
        let mut guard = write.guard();
        guard.insert(1, mk(10));
        guard.insert(2, mk(20));
        guard.publish();
    }

    // Hold a reader snapshot across an empty guard and a miss-only guard
    let snapshot = read.guard();
    {
        let guard = write.guard();
        assert_eq!(guard.get(&1).unwrap().val, 10);
    }
    {
        let mut guard = write.guard();
        assert!(guard.remove(999).is_none());
        assert!(guard.replace(999, |_| mk(0)).is_none());
    }
    assert_eq!(snapshot.get(&1).unwrap().val, 10);
    drop(snapshot);

    // Leak a value, then schedule drop_lazily as the ONLY operation in a write guard
    let leaked = {
        let mut guard = write.guard();
        flashmap::Evicted::leak(guard.remove(2).unwrap())
    };
    {
        let guard = write.guard();
        guard.drop_lazily(leaked);
        guard.publish();
    }
    // Next guard synchronizes and flushes the Drop operation
    drop(write.guard());
    assert_eq!(drops.load(Ordering::Relaxed), 1);

    drop(write);
    drop(read);
    assert_eq!(drops.load(Ordering::Relaxed), 2);
}

#[test]
fn batched_mixed_ops_match_std_hashmap_and_drop_counts() {
    use std::{
        collections::HashMap,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };

    struct Counted {
        id: u64,
        drops: Arc<AtomicUsize>,
    }

    impl Drop for Counted {
        fn drop(&mut self) {
            self.drops.fetch_add(1, Ordering::Relaxed);
        }
    }

    let drops = Arc::new(AtomicUsize::new(0));
    let mut created = 0usize;
    let mut mk = |id: u64| {
        created += 1;
        Counted {
            id,
            drops: Arc::clone(&drops),
        }
    };

    let n = if cfg!(miri) { 32u64 } else { 512u64 };
    let mut reference = HashMap::new();
    {
        let (mut write, read) = flashmap::new::<String, Counted>();

        // Batch 1: insert n keys
        {
            let mut guard = write.guard();
            for i in 0..n {
                let k = format!("k-{i:04}");
                assert!(guard.insert(k.clone(), mk(i)).is_none());
                reference.insert(k, i);
            }
            guard.publish();
        }

        // Batch 2: overwrite, replace, remove, leak, and insert new keys
        let mut leaked = Vec::new();
        {
            let mut guard = write.guard();
            let q = n / 4;
            for i in 0..q {
                let k = format!("k-{i:04}");
                let ev = guard.insert(k.clone(), mk(i + 10_000)).unwrap();
                assert_eq!(ev.id, reference.insert(k, i + 10_000).unwrap());
                if i % 2 == 0 {
                    leaked.push(flashmap::Evicted::leak(ev));
                }
            }
            for i in q..2 * q {
                let k = format!("k-{i:04}");
                let ev = guard.replace(k.clone(), |old| mk(old.id + 20_000)).unwrap();
                let entry = reference.get_mut(&k).unwrap();
                assert_eq!(ev.id, *entry);
                *entry += 20_000;
            }
            for i in 2 * q..3 * q {
                let k = format!("k-{i:04}");
                let ev = guard.remove(k.clone()).unwrap();
                assert_eq!(ev.id, reference.remove(&k).unwrap());
                if i % 2 == 0 {
                    leaked.push(flashmap::Evicted::leak(ev));
                }
            }
            for i in n..n + q {
                let k = format!("k-{i:04}");
                assert!(guard.insert(k.clone(), mk(i)).is_none());
                reference.insert(k, i);
            }
            guard.publish();
        }

        // Flush and check both write guard and read guard match std::collections::HashMap
        {
            let guard = write.guard();
            assert_eq!(guard.len(), reference.len());
            for (k, &v) in &reference {
                assert_eq!(guard.get(k.as_str()).unwrap().id, v);
            }
        }
        {
            let rg = read.guard();
            assert_eq!(rg.len(), reference.len());
            for (k, &v) in &reference {
                assert_eq!(rg.get(k.as_str()).unwrap().id, v);
            }
        }

        // Reclaim half and lazily drop half
        let mid = leaked.len() / 2;
        let lazy = leaked.split_off(mid);
        let reclaimer = write.reclaimer();
        for item in leaked {
            drop(reclaimer(item));
        }
        drop(reclaimer);
        {
            let guard = write.guard();
            for item in lazy {
                guard.drop_lazily(item);
            }
            guard.publish();
        }
    }

    assert_eq!(drops.load(Ordering::Relaxed), created);
}
