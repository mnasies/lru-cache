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
        let value = self.map.get(&key);
        match value {
            Some(_) => {
                self.order.retain(|k| k != key);
                self.order.push_front(key.clone());
            }
            None => {}
        }
        value
    }

    fn set(&mut self, key: K, value: V) {
        self.map.insert(key.clone(), value);
        if self.order.contains(&key) {
            self.order.retain(|k| k != &key);
        }
        self.order.push_front(key.clone());
        if self.order.len() == self.capacity + 1 {
            self.map.remove(&self.order[self.order.len() - 1]);
            self.order.pop_back();
        }
    }
}

fn main() {}
