use log::debug;
use std::io::BufRead;

struct Counter {
    current: i32,
    limit: i32,
    count: i32,
}

impl Counter {
    fn increment(&mut self, direction: &str, amount: i32, count_passing: bool) {
        if count_passing {
            self.count += amount / self.limit;
        }

        let delta = amount % self.limit;
        let cursor = match direction {
            "L" => self.current - delta,
            "R" => self.current + delta,
            _ => self.current,
        };

        // Test the cursor whether pass by zero.
        if count_passing {
            // only count if crossing
            if (cursor < 0 && self.current > 0) || cursor > 100 {
                self.count += 1;
            }
        }

        self.current = cursor.rem_euclid(self.limit);
        if self.current == 0 {
            self.count += 1;
        }
        debug!("count = {}", self.count);
    }
}

pub fn get_password<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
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
        let count_passing = match part {
            1 => false,
            2 => true,
            _ => false,
        };
        counter.increment(direction, amount, count_passing);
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
        assert_eq!(get_password(&mut reader, 1).unwrap(), 3);
    }

    #[test]
    fn test_day1_part2() {
        let data = include_str!("tests/fixtures/day1.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(get_password(&mut reader, 2).unwrap(), 6);
    }
}
