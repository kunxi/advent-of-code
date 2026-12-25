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

fn solve(input: &str) -> i64 {
    0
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
}
