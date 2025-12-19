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

fn compare(num: i64, min_parts: &Vec<i64>, max_parts: &Vec<i64>) -> bool {
    let mut check_lb = true;
    let mut check_rb = true;

    for (&lb, &rb) in min_parts.iter().zip(max_parts.iter()) {
        if (check_lb && num < lb) || (check_rb && num > rb) {
            return false;
        }
        check_rb = num == rb;
        check_lb = num == lb;
    }
    return true;
}

fn find_invalid_ids(min: &str, max: &str, split_by: usize) -> Vec<i64> {
    assert!(max.len() - min.len() <= 1);

    let mut acc: Vec<i64> = vec![];
    debug!("min={}, max={}, split_by={}", min, max, split_by);

    match (min.len() % split_by, max.len() % split_by) {
        (0, 0) => {
            let expo: u32 = (min.len() / split_by) as u32;
            let factor: i64 = (0..split_by as u32).map(|x| 10_i64.pow(expo * x)).sum();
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

            return dbg!(acc.iter().map(|&x| x * factor).collect());
        }
        (0, 1) => {
            let size = min.len();
            find_invalid_ids(min, &("9".repeat(size)), split_by)
        }
        (1, 0) => {
            let size = max.len();
            find_invalid_ids(&(format!("1{}", "0".repeat(size - 1))), max, split_by)
        }
        _ => {
            // Pattern matching cannot handle (split_by - 1, 0)
            if min.len() % split_by == split_by - 1 && max.len() % split_by == 0 {
                let size = max.len();
                find_invalid_ids(&(format!("1{}", "0".repeat(size - 1))), max, split_by)
            } else {
                vec![]
            }
        }
    }
}

pub fn sum_invalid_ids<R: BufRead>(reader: &mut R) -> Option<i64> {
    println!("--- Day 2: Gift Shop ---");
    let mut acc: i64 = 0;

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        for range in line.split(',') {
            debug!("range={}", range);
            let parts: Option<(&str, &str)> = range.split_once('-');
            match parts {
                Some((min, max)) => {
                    acc += find_invalid_ids(min, max, 2).iter().sum::<i64>();
                }
                None => {}
            }
        }
    }
    println!("The sum of invalid IDs is {}", acc);
    return Some(acc);
}

pub fn sum_invalid_ids_part2<R: BufRead>(reader: &mut R) -> Option<i64> {
    println!("--- Day 2: Gift Shop Part 2---");
    let mut acc = HashSet::new();

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        for range in line.split(',') {
            debug!("range={}", range);
            let parts: Option<(&str, &str)> = range.split_once('-');
            match parts {
                Some((min, max)) => {
                    let partitions: [usize; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];
                    for split_by in partitions.iter() {
                        acc.extend(find_invalid_ids(min, max, *split_by));
                    }
                }
                None => {}
            }
        }
    }

    let result = acc.iter().sum::<i64>();
    println!("The sum of invalid IDs is {}", result);
    return Some(result);
}

#[cfg(test)]
mod tests {
    use parameterized::parameterized;
    use std::io::{BufReader, Cursor};

    use super::*;

    #[parameterized(num = {
        "1213",
        "123456",
        "11",
    }, expected = {
        vec![12, 13],
        vec![123, 456],
        vec![1, 1],
    })]
    fn test_split_number(num: &str, expected: Vec<i64>) {
        assert_eq!(split_number(num, 2), expected);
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
    fn test_find_invalid_ids(range: &str, expected: Vec<i64>) {
        let parts: Option<(&str, &str)> = range.split_once('-');
        match parts {
            Some((min, max)) => {
                assert_eq!(find_invalid_ids(min, max, 2), expected);
            }
            None => {}
        }
    }

    #[test]
    fn test_day2() {
        let data = include_str!("tests/fixtures/day2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(sum_invalid_ids(&mut reader).unwrap(), 1227775554);
    }

    #[test]
    fn test_day2_part2() {
        let data = include_str!("tests/fixtures/day2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(sum_invalid_ids_part2(&mut reader).unwrap(), 4174379265);
    }
}
