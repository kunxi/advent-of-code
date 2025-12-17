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

pub fn get_password(file_path: &Path) -> Option<i32> {
    println!("--- Day 1: Secret Entrance ---");
    info!("Loading data from {} ...", file_path.display());
    let mut counter = Counter {
        current: 50,
        limit: 100,
        count: 0,
    };

    let file = File::open(file_path).ok()?;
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
    return Some(counter.count);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use test_log::test;

    #[test]
    fn test_day1() {
        let mut d = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        d.push(r"src/tests/fixtures/day1.txt");
        assert_eq!(get_password(&d).unwrap(), 3);
    }
}
