use regex::Regex;
use std::collections::VecDeque;
use std::{
    collections::HashSet,
    io::{self, BufRead},
};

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

fn repl(pattern: i64, repl: i64) -> Box<dyn Fn(i64) -> i64> {
    return Box::new(move |n| {
        let mut acc = 0;
        let mut val = n;
        let mut factor = 1;

        // Special case: pattern = 0
        if val == 0 && pattern == 0 {
            return repl;
        }

        while val > 0 {
            let reminder = val % 10;
            val = val / 10;
            let digit = if reminder == pattern { repl } else { reminder };
            acc = acc + factor * digit;
            factor = factor * 10;
        }
        return acc;
    });
}

fn tokenize(input: &str) -> Vec<&str> {
    let pattern = Regex::new(r"\[[^\[]+\]").unwrap();
    return pattern.find_iter(&input).map(|c| c.as_str()).collect();
}

fn parse(tokens: Vec<&str>) -> Vec<Box<dyn Fn(i64) -> i64>> {
    let pattern = Regex::new(r"\[(\d+)->(\d+)\]").unwrap();
    return tokens
        .iter()
        .map(|&t| -> Box<dyn Fn(i64) -> i64> {
            match t {
                "[oct]" => Box::new(oct),
                "[bksp]" => Box::new(|x| x / 10),
                s if s.starts_with("[*") => {
                    let factor = s[2..].trim_end_matches(']').parse::<i64>().unwrap();
                    Box::new(move |x| x * factor)
                }
                s if s.starts_with("[/") => {
                    let factor = s[2..].trim_end_matches(']').parse::<i64>().unwrap();
                    Box::new(move |x| x / factor)
                }
                // [N]: type digit N, the inverse of [bksp]
                s if s[1..].trim_end_matches(']').parse::<i64>().is_ok() => {
                    let n = s[1..].trim_end_matches(']').parse::<i64>().unwrap();
                    Box::new(move |x| x * 10 + n)
                }
                s => match pattern.captures(s).map(|c| c.extract()) {
                    Some((_, [p, r])) => repl(p.parse().unwrap(), r.parse().unwrap()),
                    None => panic!("unknown operator"),
                },
            }
        })
        .collect();
}

pub fn numbers<R: BufRead>(reader: &mut R, part: usize) -> String {
    let input = io::read_to_string(reader).unwrap();
    let ops = parse(tokenize(&input));
    // Distinct values from applying 1, 2, or 3 ops in sequence to 0
    let mut set: HashSet<i64> = HashSet::new();
    if part == 1 {
        for op1 in &ops {
            let v1 = op1(0);
            set.insert(v1);
            for op2 in &ops {
                let v2 = op2(v1);
                set.insert(v2);
                for op3 in &ops {
                    set.insert(op3(v2));
                }
            }
        }
    } else {
        // Without the op limit, we can consider this BFS.
        // Enqueue ALL op1
        let mut deque: VecDeque<i64> = ops.iter().map(|f| f(0)).collect();
        set.extend(deque.clone());

        while !deque.is_empty() {
            let v1 = deque.pop_front().unwrap();
            for op in &ops {
                let v2 = op(v1);
                if !set.contains(&v2) && v2 < 10000 {
                    set.insert(v2);
                    deque.push_back(v2);
                }
            }
        }
    }
    return format!("{}", set.iter().sum::<i64>());
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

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

    // [2->5]
    #[parameterized(n={
        1, 12, 25, 83, 100
    }, expected={
        1, 15, 55, 83, 100
    })]
    fn test_2026d5_repl2_to_5(n: i64, expected: i64) {
        let op = repl(2, 5);
        assert_eq!(op(n), expected)
    }

    // [3->0]
    #[parameterized(n={
        1, 12, 35, 33, 123
    }, expected={
        1, 12, 5, 0, 120
    })]
    fn test_2026d5_repl3_to_0(n: i64, expected: i64) {
        let op = repl(3, 0);
        assert_eq!(op(n), expected)
    }

    // [0->9]
    #[parameterized(n={
        1, 12, 10, 0, 101
    }, expected={
        1, 12, 19, 9, 191
    })]
    fn test_2026d5_repl0_to_9(n: i64, expected: i64) {
        let op = repl(0, 9);
        assert_eq!(op(n), expected)
    }

    #[test]
    fn test_2026d5p1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(numbers(&mut input.as_bytes(), 1), "4268");
    }

    #[test]
    fn test_2026d5p2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(numbers(&mut input.as_bytes(), 2), "35332647");
    }
}
