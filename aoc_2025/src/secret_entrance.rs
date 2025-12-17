use log::{debug, info};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

struct Counter {
    current: i32,
    limit: i32,
    // TODO: how to avoid initializing count?
    count: i32,
}

impl Counter {
    fn increment(&mut self, direction: &str, amount: i32) {
        self.current = match direction {
            "L" => self.current - amount,
            "R" => self.current + amount,
            _ => self.current,
        }
        .rem_euclid(self.limit);
        if self.current == 0 {
            self.count += 1;
        }
    }
}

pub fn get_password() {
    println!("--- Day 1: Secret Entrance ---");
    let mut counter = Counter {
        current: 50,
        limit: 100,
        count: 0,
    };

    let file_path = Path::new("/tmp/day1.txt");
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);

    debug!("counter.current={}", counter.current);

    // Rust does not support yield?
    for line_result in reader.lines() {
        let line = line_result.unwrap();
        let (direction, amount_str) = line.split_at(1);
        let amount: i32 = amount_str.parse().expect("Failed to parse integer");
        counter.increment(direction, amount);
        debug!(
            "direction={}, amout={}, current={}",
            direction, amount, counter.current
        );
    }
    println!("The password is {}", counter.count);
}
