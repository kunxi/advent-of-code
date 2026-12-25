use log::debug;
use std::io::BufRead;

fn parse(input: &str) -> (i64, Vec<i64>) {
    match input.split_once(':') {
        Some((head, tail)) => {
            let target = head.parse::<i64>().expect("a number");
            let operands = tail
                .split_whitespace()
                .map(|x| x.parse::<i64>().expect("a number"))
                .collect();
            (target, operands)
        }
        _ => panic!("cannot parse"),
    }
}

fn resolve(target: i64, operands: &[i64]) -> bool {
    debug!("{target}? <== {operands:?}");
    match operands {
        [] => false,
        [single] => target == *single,
        [rest @ .., last] => {
            (*last != 0 && target % *last == 0 && resolve(target / *last, rest))
                || resolve(target - *last, rest)
        }
    }
}

fn solve(input: &str) -> i64 {
    let (target, operands) = parse(input);
    if resolve(target, &operands) {
        debug!("{target} = {operands:?}");
        target
    } else {
        0
    }
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| solve(&x))
        .sum::<i64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;
    use parameterized::parameterized;

    #[parameterized(input={
        "190: 10 19",
        "3267: 81 40 27"
    }, expected={
        (190, vec!(10, 19)),
        (3267, vec!(81, 40, 27))
    })]
    fn test_2024d7_parse(input: &str, expected: (i64, Vec<i64>)) {
        assert_eq!(parse(&input), expected);
    }

    #[test]
    fn test_2024d7_resolve() {
        assert!(!resolve(16183610, &vec!(62, 7, 96, 8, 6, 8, 52, 3, 3, 47)));
    }

    #[test]
    fn test_2024d7p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day7.txt");
        assert_eq!(main(&mut reader, 1), "3749");
    }
}
