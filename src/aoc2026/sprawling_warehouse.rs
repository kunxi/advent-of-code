use std::io::BufRead;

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
        _ => panic!("unknonw token"),
    }
}

pub fn calc<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let mut acc: i64 = 2026;
    reader
        .lines()
        .map(|x| x.unwrap())
        .for_each(|stmt| eval(&stmt, &mut acc));

    Some(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2026d11p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day11.txt");
        assert_eq!(calc(&mut reader, 1), Some(3545));
    }
}
