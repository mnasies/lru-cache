use std::collections::HashMap;
use std::collections::VecDeque;

struct LRUCache<K, V> {
    map: HashMap<K, V>,
    order: VecDeque<K>,
    capacity: usize,
}

impl<K: std::hash::Hash + Eq + Clone, V> LRUCache<K, V> {
    fn new(capacity: usize) -> Self {
        LRUCache {
            map: HashMap::new(),
            order: VecDeque::new(),
            capacity,
        }
    }
    fn get(&mut self, key: &K) -> Option<&V> {
        
    }

    fn set(&mut self, key: K, value: V) {}
}

fn main() {}
