use lru_cache::LRUCache;
use std::io;

fn main() {
    let mut cache: LRUCache<String, String> = LRUCache::new(100);
    loop {
        let command: i32 = loop {
            let mut input = String::new();
            println!("[1] Set a key-value pair");
            println!("[2] Get the value for a key");
            println!("[3] Get all key-value pairs");
            println!("[4] Exit");
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            match input.trim().parse() {
                Ok(num) => {
                    if num < 1 || num > 4 {
                        println!("Invalid input. Please enter a number between 1 and 5.");
                        continue;
                    }
                    break num;
                }
                Err(_) => {
                    println!("Invalid input. Please enter a number.");
                    continue;
                }
            }
        };
        match command {
            1 => {
                let mut key = String::new();
                let mut value = String::new();
                println!("Enter a key: ");
                io::stdin()
                    .read_line(&mut key)
                    .expect("Failed to read line");
                println!("Enter a value: ");
                io::stdin()
                    .read_line(&mut value)
                    .expect("Failed to read line");
                cache.set(key.trim().to_string(), value.trim().to_string());
                println!("Key-value pair inserted.");
            }
            2 => {
                let mut key = String::new();
                println!("Enter a key: ");
                io::stdin()
                    .read_line(&mut key)
                    .expect("Failed to read line");
                if let Some(value) = cache.get(&key.trim().to_string()) {
                    println!("Value: {}", value);
                } else {
                    println!("Key not found.");
                }
            }
            3 => {
                for (key, value) in cache.get_all().iter() {
                    println!("{}: {}", key, value);
                }
            }
            4 => {
                println!("Exiting...");
                break;
            }
            _ => {
                println!("Invalid input. Please enter a number between 1 and 4.");
            }
        }
    }
    println!("Hello, world!");
}
