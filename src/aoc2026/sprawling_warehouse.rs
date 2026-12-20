use std::collections::HashSet;
use std::io::BufRead;
use std::println;

fn eval(stmt: &str, acc: &mut i64) {
    // parse the stmt
    let tokens: Vec<&str> = stmt.split(' ').collect();
    if tokens.len() == 9 {
        // assign with if
        let operand = tokens[8].parse::<i64>().expect("Cannot parse number");
        let precondition = match tokens[7] {
            "<" => *acc < operand,
            ">" => *acc > operand,
            _ => panic!("unknown token"),
        };
        if !precondition {
            return;
        }
    }
    // Assign acc, t[2], t[3], t[4]
    let bin_op = tokens[3];
    let op1 = if tokens[2] == "acc" {
        *acc
    } else {
        tokens[2].parse::<i64>().unwrap()
    };
    let op2 = if tokens[4] == "acc" {
        *acc
    } else {
        tokens[4].parse::<i64>().unwrap()
    };
    *acc = match bin_op {
        "+" => op1 + op2,
        "-" => op1 - op2,
        _ => panic!("unknown token"),
    }
}

fn solve(stmt: &str, acc: i64) -> Vec<i64> {
    // Iterate q and evaluate possible outcome
    let tokens: Vec<&str> = stmt.split(' ').collect();
    let mut result: Vec<i64> = vec![];
    let value = match tokens[3] {
        "+" => {
            // acc = acc + -359  => val = acc - -349
            // acc = 19 + acc => val = acc - 19
            let op = if tokens[2] == "acc" {
                tokens[4]
            } else {
                tokens[2]
            };
            acc - op.parse::<i64>().unwrap()
        }
        "-" => {
            // acc = 4769 - acc  => val = 4769 - acc
            // acc = acc - 333  => val = acc + 333
            if tokens[2] == "acc" {
                acc + tokens[4].parse::<i64>().unwrap()
            } else {
                tokens[2].parse::<i64>().unwrap() - acc
            }
        }
        _ => panic!("operator not supported"),
    };

    if tokens.len() == 9 {
        // if predict(value) is true, add value
        // if predict(acc) is false, add acc
        let operand = tokens[8].parse::<i64>().expect("Cannot parse number");
        if match tokens[7] {
            "<" => value < operand,
            ">" => value > operand,
            _ => panic!("unknown token"),
        } {
            result.push(value);
        }

        if !match tokens[7] {
            "<" => acc < operand,
            ">" => acc > operand,
            _ => panic!("unknown token"),
        } {
            result.push(acc);
        }
    } else {
        result.push(value);
    }

    result
}

pub fn calc<R: BufRead>(reader: &mut R, part: usize) -> String {
    if part == 1 {
        let mut acc: i64 = 2026;
        reader
            .lines()
            .map(|x| x.unwrap())
            .for_each(|stmt| eval(&stmt, &mut acc));

        acc.to_string()
    } else {
        let mut q: HashSet<i64> = HashSet::new();
        q.insert(2026);

        let lines: Vec<String> = reader.lines().map(|x| x.unwrap()).collect();
        for stmt in lines.into_iter().rev() {
            println!("stmt={}, q={:?}", stmt, q.len());
            q = q
                .into_iter()
                .map(|acc| solve(&stmt, acc))
                .flatten()
                .collect();
        }
        q.len().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2026d11p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day11.txt");
        assert_eq!(calc(&mut reader, 1), "3545");
    }

    #[test]
    fn test_2026d11p2() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day11.txt");
        assert_eq!(calc(&mut reader, 2), "40");
    }
}
