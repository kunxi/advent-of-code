use log::debug;
use std::collections::HashSet;
use std::io::BufRead;

fn split_number(num: &str, split_by: usize) -> Vec<i64> {
    let chars: Vec<char> = num.chars().collect();
    chars
        .chunks(num.len() / split_by)
        .map(|chunk| chunk.iter().collect::<String>())
        .map(|s| s.parse::<i64>().expect("failed to parse chunk"))
        .collect::<Vec<i64>>()
}

fn computer_factor(l: usize, split_by: usize) -> i64 {
    let expo: u32 = (l / split_by) as u32;
    (0..split_by as u32).map(|x| 10_i64.pow(expo * x)).sum()
}

fn compare(num: i64, min_parts: &Vec<i64>, max_parts: &Vec<i64>) -> bool {
    let mut check_lb = true;
    let mut check_rb = true;

    for (&lb, &rb) in min_parts.iter().zip(max_parts.iter()) {
        if (check_lb && num < lb) || (check_rb && num > rb) {
            return false;
        }
        // As long as one part suggests no check, the corresponding bit is no longer need to be checked.
        check_rb &= num == rb;
        check_lb &= num == lb;
        if !check_lb && !check_rb {
            return true;
        }
    }
    return true;
}

fn enumerate_invalid_ids(min: &str, max: &str, split_by: usize) -> Vec<i64> {
    assert!(max.len() - min.len() <= 1);

    let mut acc: Vec<i64> = vec![];
    debug!("min={}, max={}, split_by={}", min, max, split_by);

    match (min.len() % split_by, max.len() % split_by) {
        (0, 0) => {
            let factor: i64 = computer_factor(min.len(), split_by);
            let min_parts = split_number(min, split_by);
            let max_parts = split_number(max, split_by);

            // Using the cursor, x to iterate min_parts, and max_parts
            for x in min_parts[0]..=max_parts[0] {
                // Scan from msb to lsb, we can add x if:
                // - max_parts[i] >= x >= min_parts[i] if max_parts[i-1] == min_parts[i-1]
                // - else x <= max_parts[i]
                if compare(x, &min_parts, &max_parts) {
                    acc.push(x);
                }
            }

            return acc.iter().map(|&x| x * factor).collect();
        }
        (0, 1) => {
            let size = min.len();
            enumerate_invalid_ids(min, &("9".repeat(size)), split_by)
        }
        _ => {
            // Pattern matching cannot handle (split_by - 1, 0)
            if min.len() % split_by == split_by - 1 && max.len() % split_by == 0 {
                let size = max.len();
                enumerate_invalid_ids(&(format!("1{}", "0".repeat(size - 1))), max, split_by)
            } else {
                vec![]
            }
        }
    }
}

pub fn sum_invalid_ids<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let mut acc = HashSet::new();
    let partitions = match part {
        1 => vec![2],
        2 => vec![2, 3, 5, 7, 11],
        _ => vec![],
    };

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        for range in line.split(',') {
            debug!("range={}", range);
            let parts: Option<(&str, &str)> = range.split_once('-');
            match parts {
                Some((min, max)) => {
                    for split_by in partitions.iter() {
                        acc.extend(enumerate_invalid_ids(min, max, *split_by));
                    }
                }
                None => {}
            }
        }
    }

    let result = acc.iter().sum::<i64>();
    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    use std::io::{BufReader, Cursor};

    #[parameterized(num = {
        "1213",
        "123456",
        "11",
    }, expected = {
        vec![12, 13],
        vec![123, 456],
        vec![1, 1],
    })]
    fn test_day2_split_number(num: &str, expected: Vec<i64>) {
        assert_eq!(split_number(num, 2), expected);
    }

    #[parameterized(input = {
        (5, 5),
        (6, 6),
        (6, 3),
        (6, 2),
        (9, 3),
    }, expected = {
        11111,
        111111,
        10101,
        1001,
        1001001,
    })]
    fn test_day2_compute_factor(input: (usize, usize), expected: i64) {
        let (l, split_by) = input;
        assert_eq!(computer_factor(l, split_by), expected);
    }

    #[parameterized(range = {
        "11-22",
        "95-115",
        "998-1012",
        "1188511880-1188511890",
        "222220-222224",
        "1698522-1698528",
        "446443-446449",
        "38593856-38593862",
        "565653-565659",
        "25-39",
    }, expected = {
        vec![11, 22],
        vec![99],
        vec![1010],
        vec![1188511885],
        vec![222222],
        vec![],
        vec![446446],
        vec![38593859],
        vec![],
        vec![33],
    })]
    fn test_day2_enumerate_invalid_ids_by_two(range: &str, expected: Vec<i64>) {
        let parts: Option<(&str, &str)> = range.split_once('-');
        match parts {
            Some((min, max)) => {
                assert_eq!(enumerate_invalid_ids(min, max, 2), expected);
            }
            None => {}
        }
    }

    #[test]
    fn test_day2_bug() {
        assert_eq!(
            enumerate_invalid_ids("1061119", "1154492", 7),
            vec![1111111]
        );
    }

    #[test]
    fn test_day2() {
        let data = include_str!("tests/fixtures/day2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(sum_invalid_ids(&mut reader, 1).unwrap(), 1227775554);
    }

    #[test]
    fn test_day2_part2() {
        let data = include_str!("tests/fixtures/day2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(sum_invalid_ids(&mut reader, 2).unwrap(), 4174379265);
    }
}
