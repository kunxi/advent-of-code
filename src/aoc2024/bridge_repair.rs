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

fn split(target: i64, operand: i64) -> Option<i64> {
    let mut base = operand;
    let mut result = target;

    if target <= operand {
        return None;
    }

    while base > 0 {
        let rem = base % 10;
        base /= 10;

        if rem != result % 10 {
            return None;
        }
        result /= 10;
    }
    Some(result)
}

fn resolve(target: i64, operands: &[i64], part: usize) -> bool {
    debug!("{target}? <== {operands:?}");
    match operands {
        [] => false,
        [single] => target == *single,
        [rest @ .., last] => {
            (*last != 0 && target % *last == 0 && resolve(target / *last, rest, part))
                || resolve(target - *last, rest, part)
                || (part == 2
                    && match split(target, *last) {
                        Some(rem) => resolve(rem, rest, part),
                        _ => false,
                    })
        }
    }
}

fn solve(input: &str, part: usize) -> i64 {
    let (target, operands) = parse(input);
    if resolve(target, &operands, part) {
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
        .map(|x| solve(&x, part))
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
        assert!(!resolve(
            16183610,
            &vec!(62, 7, 96, 8, 6, 8, 52, 3, 3, 47),
            1
        ));
    }

    #[parameterized(input={
        "156: 15 6",
        "7290: 6 8 6 15",
        "192: 17 8 14"
    }, expected={
        156, 7290, 192
    })]
    fn test_2024d7_solve2(input: &str, expected: i64) {
        assert_eq!(solve(&input, 2), expected);
    }

    #[test]
    fn test_2024d7p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day7.txt");
        assert_eq!(main(&mut reader, 1), "3749");
    }
}
