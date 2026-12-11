use std::collections::HashMap;
use std::io::BufRead;

#[derive(Debug, PartialEq)]
enum Op {
    At { coord: (i64, i64) },
    From { delta: (i64, i64), from: String },
    Between { from: String, to: String },
}

fn parse_coord(input: &str) -> (i64, i64) {
    let v: Vec<i64> = input
        .split(",")
        .map(|x| x.parse::<i64>().unwrap())
        .collect();
    return (v[0], v[1]);
}

fn parse(input: &str) -> (String, Op) {
    let parts: Vec<&str> = input.split(" ").collect();
    let var = parts[0];
    let op: Op = match parts {
        parts if parts[2] == "at" => Op::At {
            coord: parse_coord(parts[3]),
        },
        parts if parts[3] == "from" => Op::From {
            delta: parse_coord(parts[2]),
            from: parts[4].to_string(),
        },
        parts if parts[2] == "between" => Op::Between {
            from: parts[3].to_string(),
            to: parts[5].to_string(),
        },
        _ => panic!("Invalid data"),
    };
    println!("var={}, op={:?}", var, op);
    return (var.to_string(), op);
}

pub fn find_shovel<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let ops: HashMap<String, Op> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| parse(&x))
        .collect();
    println!("Init: ops={:?}", ops);

    let mut stack: Vec<String> = vec!["SHOVEL".to_string()];
    let mut lut: HashMap<String, (i64, i64)> = HashMap::new();
    println!("Init: stack={:?}", stack);
    while !stack.is_empty() {
        println!("stack={:?}", stack);
        let el = stack.last().unwrap();
        match &ops[el] {
            Op::At { coord } => {
                lut.insert(el.clone(), *coord);
                stack.pop();
            }
            Op::Between { from, to } => match (lut.get(from), lut.get(to)) {
                (Some(f), Some(t)) => {
                    lut.insert(el.clone(), ((f.0 + t.0) / 2, (f.1 + t.1) / 2));
                    stack.pop();
                }
                _ => {
                    stack.push(from.clone());
                    stack.push(to.clone());
                }
            },
            Op::From { delta, from } => match lut.get(from) {
                Some(f) => {
                    lut.insert(el.clone(), (f.0 + delta.0, f.1 + delta.1));
                    stack.pop();
                }
                _ => {
                    stack.push(from.clone());
                }
            },
        }
    }
    println!("SHOVEL is found at {:?}", lut.get("SHOVEL"));
    return Some(1);
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;
    use crate::common;
    use parameterized::parameterized;

    #[parameterized(input = {
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "E is at 10379,13888",
        "D is between E and B"
    }, var = { "A", "B", "E", "D" },
        op = {
        Op::At{ coord: (10606, 13707)},
        Op::From{ from: "A".to_string(), delta: (17, -161)},
        Op::At{ coord: (10379, 13888)},
        Op::Between{ from: "E".to_string(), to: "B".to_string()},
    })]
    fn test_2026d7_parse(input: &str, var: &str, op: Op) {
        assert_eq!(parse(input), (var.to_string(), op));
    }

    #[test]
    fn test_2026d7p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day7.txt");
        assert_eq!(find_shovel(&mut reader, 1), Some(1));
    }
}
