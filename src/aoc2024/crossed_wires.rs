use std::cmp::Reverse;
use std::{collections::HashMap, io::BufRead};

use itertools::Itertools;

#[derive(Debug, Copy, Clone)]
enum Operand {
    AND,
    OR,
    XOR,
}

#[derive(Debug)]
struct Stmt {
    op1: String,
    operand: Operand,
    op2: String,
    target: String,
}

fn parse(input: &str) -> (String, u8) {
    match input.split_once(": ") {
        Some((reg, value)) => (reg.to_string(), value.parse::<u8>().unwrap()),
        None => panic!("not parsable."),
    }
}

fn parse_stmt(input: &str) -> Stmt {
    // ntg XOR fgs -> mjb
    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.len() != 5 {
        panic!("not parsable.");
    }
    let operand = match tokens[1] {
        "OR" => Operand::OR,
        "AND" => Operand::AND,
        "XOR" => Operand::XOR,
        _ => panic!("not parsable"),
    };

    Stmt {
        op1: tokens[0].to_string(),
        operand: operand,
        op2: tokens[2].to_string(),
        target: tokens[4].to_string(),
    }
}

fn apply(op1: u8, operand: Operand, op2: u8) -> u8 {
    match operand {
        Operand::AND => op1 & op2,
        Operand::OR => op1 | op2,
        Operand::XOR => op1 ^ op2,
    }
}

fn resolve(target: &str, stmts: &HashMap<String, Stmt>, registers: &mut HashMap<String, u8>) -> u8 {
    match registers.get(target) {
        Some(&v) => v,
        None => {
            let stmt = stmts.get(target).unwrap();
            let op1 = resolve(&stmt.op1, &stmts, registers);
            let op2 = resolve(&stmt.op2, &stmts, registers);
            let result = apply(op1, stmt.operand, op2);
            registers.insert(target.to_string(), result);
            result
        }
    }
}

pub fn main<R: BufRead>(reader: &mut R, _part: usize) -> String {
    let mut lines = reader.lines();
    let mut registers: HashMap<String, u8> = HashMap::new();

    // Parse registers
    for line_result in &mut lines {
        let line = line_result.unwrap();
        if line.trim() == "" {
            break;
        }
        let (register, value) = parse(&line);
        registers.insert(register, value);
    }

    // Parse the operation, assume no duplication.
    let stmts: HashMap<String, Stmt> = lines
        .map(|line_result| {
            let line = line_result.unwrap();
            let stmt = parse_stmt(&line);
            (stmt.target.clone(), stmt)
        })
        .collect();

    for (target, stmt) in &stmts {
        let op1 = resolve(&stmt.op1, &stmts, &mut registers);
        let op2 = resolve(&stmt.op2, &stmts, &mut registers);
        registers.insert(target.clone(), apply(op1, stmt.operand, op2));
    }
    // Sample znn to z00.
    let mut sorted: Vec<_> = registers
        .iter()
        .filter(|&(k, _)| k.starts_with("z"))
        .collect();
    sorted.sort_unstable_by_key(|&(k, _)| Reverse(k));

    let result: Vec<String> = sorted.iter().map(|&(_, v)| v.to_string()).collect();
    let num = i64::from_str_radix(&result.join(""), 2).unwrap();
    num.to_string()
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::common;

    #[test]
    fn test_2024d24p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day24.txt");
        assert_eq!(main(&mut reader, 1), "2024");
    }
}
