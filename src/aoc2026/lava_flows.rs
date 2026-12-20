use std::collections::{HashMap, HashSet};
use std::io::BufRead;

#[derive(Debug, PartialEq, Clone)]
enum Op {
    At { coord: (i64, i64) },
    From { delta: (i64, i64), from: String },
    Between { from: String, to: String },
    // extend from from to between or to between.
    Extend { from: String, to: String },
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

pub fn find_shovel<R: BufRead>(reader: &mut R, part: usize) -> String {
    // The input is a dependency graph, any unresolved symbols are intermediate nodes.
    // We can use dfs, but I am concerned this my cause stack overflow?
    // No, only 596 unique symbols.
    let mut ops: HashMap<String, Vec<Op>> = HashMap::new();
    let mut lut: HashMap<String, (i64, i64)> = HashMap::new();
    let mut visited: HashSet<String> = HashSet::new();
    reader.lines().map(|x| x.unwrap()).for_each(|x| {
        let (var, op) = parse(&x);
        match op.clone() {
            Op::At { coord } => {
                // Just resolve the variable
                lut.insert(var, coord);
            }
            Op::From { delta, from } => {
                ops.entry(var.clone()).or_default().push(op);
                // Also add from -> var rule
                let op2 = Op::From {
                    delta: (-delta.0, -delta.1),
                    from: (var),
                };
                ops.entry(from).or_default().push(op2)
            }
            Op::Between { from, to } => {
                ops.entry(var.to_string()).or_default().push(op);
                // Also add from extends to (to, var)
                let op2 = Op::Extend {
                    from: (to.to_string()),
                    to: (var.to_string()),
                };
                ops.entry(from.to_string()).or_default().push(op2);

                // Also add to extends to (from, var)
                let op3 = Op::Extend {
                    from: (from.to_string()),
                    to: (var),
                };
                ops.entry(to.to_string()).or_default().push(op3)
            }
            _ => {}
        }
    });

    let mut stack: Vec<String> = Vec::new();
    let target = if part == 1 { "SHOVEL" } else { "X" };
    stack.push(target.to_string());
    visited.insert(target.to_string());

    while !stack.is_empty() {
        println!("stack={:?}, lut={:?}, visited={:?}", stack, lut, visited);
        let el = &stack.last().unwrap().to_string();
        if lut.get(el).is_some() {
            stack.pop();
            continue;
        }
        // Find its dependencies
        match &ops.get(el) {
            Some(v) => {
                v.iter().for_each(|op| {
                    println!("el={}, op={:?}", el, op);
                    match op {
                        Op::From { delta, from } => match lut.get(from) {
                            Some(f) => {
                                lut.insert(el.clone(), (f.0 + delta.0, f.1 + delta.1));
                                stack.pop();
                            }
                            _ => {
                                if !visited.contains(from) {
                                    stack.push(from.to_string());
                                    visited.insert(from.to_string());
                                }
                            }
                        },
                        Op::Between { from, to } => match (lut.get(from), lut.get(to)) {
                            (Some(f), Some(t)) => {
                                lut.insert(el.clone(), ((f.0 + t.0) / 2, (f.1 + t.1) / 2));
                                stack.pop();
                            }
                            (Some(_), None) => {
                                if !visited.contains(to) {
                                    stack.push(to.to_string());
                                    visited.insert(to.to_string());
                                }
                            }
                            (None, Some(_)) => {
                                if !visited.contains(from) {
                                    stack.push(from.to_string());
                                    visited.insert(from.to_string());
                                }
                            }
                            (None, None) => {
                                if !visited.contains(from) {
                                    stack.push(from.to_string());
                                    visited.insert(from.to_string());
                                }
                                if !visited.contains(to) {
                                    stack.push(to.to_string());
                                    visited.insert(to.to_string());
                                }
                            }
                        },
                        Op::Extend { from, to } => match (lut.get(from), lut.get(to)) {
                            (Some(f), Some(t)) => {
                                lut.insert(
                                    el.clone(),
                                    (f.0 + (t.0 - f.0) * 2, f.1 + (t.1 - f.1) * 2),
                                );
                                stack.pop();
                            }
                            (Some(_), None) => {
                                if !visited.contains(to) {
                                    stack.push(to.to_string());
                                    visited.insert(to.to_string());
                                }
                            }
                            (None, Some(_)) => {
                                if !visited.contains(from) {
                                    stack.push(from.to_string());
                                    visited.insert(from.to_string());
                                }
                            }
                            (None, None) => {
                                if !visited.contains(from) {
                                    stack.push(from.to_string());
                                    visited.insert(from.to_string());
                                }
                                if !visited.contains(to) {
                                    stack.push(to.to_string());
                                    visited.insert(to.to_string());
                                }
                            }
                        },
                        _ => {}
                    };
                });
                // if the stack.last() is the same as el, this is a dead-end,
                // Add the el to visited, then stack.pop()
                match stack.last() {
                    Some(v) => {
                        if v == el {
                            visited.insert(el.to_string());
                            stack.pop();
                        }
                    }
                    None => {}
                }
            }
            None => panic!("No op found"),
        }
    }
    let coord = lut.get(target).unwrap();
    return format!("{},{}", coord.0, coord.1);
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
        assert_eq!(find_shovel(&mut reader, 1), "10185,13797");
    }
}
