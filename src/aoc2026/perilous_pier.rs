use std::cmp::max;
use std::{collections::HashSet, io::BufRead};

fn count(barcode: &str) -> i64 {
    let set = HashSet::<_>::from_iter(barcode.chars());
    // The minimum instruction is the number of unique colors, excluding '?'
    let min_ops = max(1, set.len() - (if set.contains(&'?') { 1 } else { 0 }));

    for ops in min_ops..=barcode.len() {
        let mut chars = barcode.chars();
        // The prefix repeats to cover the whole barcode; a '?' is pinned to
        // the char it first matches, and later periods must agree.
        let mut pattern: Vec<char> = chars.by_ref().take(ops).collect();
        let mut mismatched = false;
        for (i, y) in chars.enumerate() {
            let x = pattern[i % ops];
            if x == '?' {
                pattern[i % ops] = y;
            } else if x != y && y != '?' {
                mismatched = true;
                break;
            }
        }
        if !mismatched {
            return ops as i64;
        }
    }
    return barcode.len() as i64;
}

pub fn print<R: BufRead>(reader: &mut R, part: usize) -> String {
    if part == 1 {
        return format!(
            "{}",
            reader
                .lines()
                .map(|x| x.unwrap())
                .map(|x| count(&x))
                .sum::<i64>()
        );
    } else {
        // Drop the newline
        let barcode = reader
            .lines()
            .map(|x| x.unwrap())
            .collect::<Vec<_>>()
            .join("");
        return format!("{}", count(&barcode));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;
    use parameterized::parameterized;

    #[parameterized(input = {
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
        "a?aa?b"
    }, expected = {
        3, 2, 5, 4, 1, 1, 4
    })]
    fn test_2026d4p1_count(input: &str, expected: i64) {
        assert_eq!(count(input), expected);
    }

    #[test]
    fn test_2026d4p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day4.txt");
        assert_eq!(print(&mut reader, 1), "16");
    }

    #[test]
    fn test_2026d4p2() {
        assert_eq!(
            count("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }
}
