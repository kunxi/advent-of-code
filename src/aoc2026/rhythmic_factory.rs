use regex::Regex;
use std::io::BufRead;

fn oct(n: i64) -> i64 {
    let mut acc = 0;
    let mut val = n;
    let mut factor = 1;
    while val > 0 {
        let reminder = val % 8;
        val = val / 8;
        acc = acc + factor * reminder;
        factor = factor * 10;
    }
    return acc;
}

fn tokenize(input: &str) -> Vec<&str> {
    let pattern = Regex::new(r"\[[^\[]+\]").unwrap();
    return pattern.find_iter(&input).map(|c| c.as_str()).collect();
}

pub fn numbers<R: BufRead>(reader: &mut R, _part: usize) -> Option<i64> {
    return Some(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    // use std::io::BufReader;

    #[test]
    fn test_2026d5_tokenize() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(
            tokenize(input),
            vec!["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"]
        );
    }

    #[parameterized(n={
        8, 12, 25, 83, 100
    }, expected={
        10, 14, 31, 123, 144
    })]
    fn test_2026d5_oct(n: i64, expected: i64) {
        assert_eq!(oct(n), expected)
    }
}
