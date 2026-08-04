use lru_cache::LRUCache;
use std::io;
use std

fn main() {
    let mut cache: LRUCache<String, String> = LRUCache::new(100);
    let mut command: i32 = loop {
        let mut input = String::new();
        println!("[1] Insert a new key-value pair");
        println!("[2] Get the value for a key");
        println!("[3] Update a key-value pair");
        println!("[4] Exit");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match input.trim().parse() {
            Ok(num) => break num,
            Err(_) => {
                println!("Invalid input. Please enter a number.");
                continue;
            }
        }
    };
    println!("Hello, world!");
}
