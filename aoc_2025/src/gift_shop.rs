use log::debug;
use std::io::BufRead;

fn split_number(num: &str) -> (i64, i64) {
    let (msb, lsb) = num.split_at(num.len() / 2);
    return (
        msb.parse::<i64>().expect("Failed to parse msb"),
        lsb.parse::<i64>().expect("Failed to parse lsb"),
    );
}

fn find_invalid_ids(min: &str, max: &str) -> Vec<i64> {
    // min <= max
    let mut acc: Vec<i64> = vec![];
    debug!("min={}, max={}", min, max);

    match (min.len() % 2, max.len() % 2) {
        (0, 0) => {
            let expo: u32 = (min.len() / 2) as u32;
            let factor = 10u32.pow(expo as u32) as i64;
            let (min_msb, min_lsb) = split_number(min);
            let (max_msb, max_lsb) = split_number(max);
            for x in min_msb..=max_msb {
                if x == min_msb {
                    if x == max_msb {
                        if max_lsb >= x && x >= min_lsb {
                            acc.push(x);
                        }
                    } else {
                        // x < max_msb
                        if x >= min_lsb {
                            acc.push(x)
                        }
                    }
                } else if x < max_msb {
                    acc.push(x)
                } else {
                    // x == max_msb
                    if x <= max_lsb {
                        acc.push(x)
                    }
                }
            }
            return acc.iter().map(|&x| x * factor + x).collect();
        }
        (0, 1) => {
            let size = min.len();
            find_invalid_ids(min, &("9".repeat(size)))
        }
        (1, 0) => {
            let size = max.len();
            find_invalid_ids(&(format!("1{}", "0".repeat(size - 1))), max)
        }
        (1, 1) => vec![],
        _ => vec![],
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
                    acc += find_invalid_ids(min, max).iter().sum::<i64>();
                }
                None => {}
            }
        }
    }
    println!("The sum of invalid IDs is {}", acc);
    return Some(acc);
}

#[cfg(test)]
mod tests {
    use parameterized::parameterized;
    use std::io::{BufReader, Cursor};

    use crate::gift_shop::{find_invalid_ids, split_number, sum_invalid_ids};

    #[parameterized(num = {
        "1213",
        "123456",
        "11",
    }, expected = {
        (12, 13),
        (123, 456),
        (1, 1),
    })]
    fn test_split_number(num: &str, expected: (i64, i64)) {
        assert_eq!(split_number(num), expected);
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
                assert_eq!(find_invalid_ids(min, max), expected);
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
}
