use log::debug;
use std::io::BufRead;

struct Counter {
    current: i32,
    limit: i32,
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

pub fn get_password<R: BufRead>(reader: &mut R, _part: Option<usize>) -> Option<i64> {
    let mut counter = Counter {
        current: 50,
        limit: 100,
        count: 0,
    };

    debug!("counter.current={}", counter.current);

    // Rust does not support yield?
    for line_result in reader.lines() {
        let line = line_result.unwrap();
        let (direction, amount_str) = line.split_at(1);
        let amount: i32 = amount_str.parse().expect("Failed to parse integer");
        counter.increment(direction, amount);
        debug!(
            "direction={}, amount={}, current={}",
            direction, amount, counter.current
        );
    }
    return Some(counter.count as i64);
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};
    use test_log::test;

    use crate::secret_entrance::get_password;

    #[test]
    fn test_day1() {
        let data = include_str!("tests/fixtures/day1.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(get_password(&mut reader, None).unwrap(), 3);
    }
}
