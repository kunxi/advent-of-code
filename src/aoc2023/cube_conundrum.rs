use std::cmp::max;
use std::collections::HashMap;
use std::io::BufRead;

fn eval(input: &str) -> bool {
    input.trim().split(", ").all(|s| match s.split_once(" ") {
        Some((num, color)) => {
            let n = num.parse::<i32>().expect("bad number");
            match color {
                "blue" => n <= 14,
                "green" => n <= 13,
                "red" => n <= 12,
                _ => true,
            }
        }
        None => false,
    })
}

fn count(input: &str) -> HashMap<String, i32> {
    input
        .trim()
        .split(", ")
        .map(|s| match s.split_once(" ") {
            Some((num, color)) => {
                let n = num.parse::<i32>().expect("bad number");
                Some((color.to_string(), n))
            }
            None => None,
        })
        .filter(|x| x.is_some())
        .map(|x| x.unwrap())
        .collect::<HashMap<String, i32>>()
}

fn ok(input: &str) -> i32 {
    match input.split_once(':') {
        Some((game, rest)) => {
            let id = game[5..].parse::<i32>().expect("bad number");
            if rest.split("; ").all(|line| eval(line)) {
                id
            } else {
                0
            }
        }
        _ => 0,
    }
}

fn sum(input: &str) -> i32 {
    match input.split_once(':') {
        Some((_, rest)) => rest
            .split("; ")
            .map(|line| count(&line))
            .reduce(|mut acc, x| {
                for (k, v) in x {
                    acc.entry(k)
                        .and_modify(|ex| *ex = (*ex).max(v))
                        .or_insert(v);
                }
                acc
            })
            .unwrap()
            .values()
            .product(),
        None => 0,
    }
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| if part == 1 { ok(&x) } else { sum(&x) })
        .sum::<i32>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2023d2p1() {
        let mut reader = common::load_fixture("tests/fixtures/2023/day2.txt");
        assert_eq!(main(&mut reader, 1), "8");
    }

    #[test]
    fn test_2023d2p2() {
        let mut reader = common::load_fixture("tests/fixtures/2023/day2.txt");
        assert_eq!(main(&mut reader, 2), "2286");
    }
}
