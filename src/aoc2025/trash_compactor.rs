use std::io::BufRead;
use std::iter::zip;

fn compute_preemptively<R: BufRead>(reader: &mut R) -> String {
    let mut line_iter = reader.lines().map(|l| l.unwrap());
    // Read the first line to bootstrap the vec
    let mut adder: Vec<i64> = line_iter
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse::<i64>().expect("foo"))
        .collect();
    let mut multiplier = adder.clone();

    loop {
        match line_iter.next() {
            Some(line) => {
                let nums = line
                    .split_whitespace()
                    .map(|x| x.parse::<i64>())
                    .collect::<Result<Vec<i64>, _>>();

                match nums {
                    Ok(vals) => {
                        adder = zip(adder, &vals).map(|(x, y)| x + y).collect();
                        multiplier = zip(multiplier, &vals).map(|(x, y)| x * y).collect();
                    }
                    Err(_) => {
                        // Select the data from the adder or multiplier
                        let ops: Vec<&str> = line.split_whitespace().collect();
                        return format!(
                            "{}",
                            zip(zip(&adder, &multiplier), &ops)
                                .map(|((a, m), &op)| if op == "*" { m } else { a })
                                .sum::<i64>()
                        );
                    }
                }
            }
            None => return "".to_string(),
        }
    }
}

fn compute_rtl<R: BufRead>(reader: &mut R) -> String {
    // Collect the digital along the column
    let mut line_iter = reader.lines().map(|l| l.unwrap());
    let mut numbers: Vec<i64> = line_iter
        .next()
        .unwrap()
        .chars()
        .map(|x| x.to_string())
        .map(|x| {
            if x == " " {
                0
            } else {
                x.parse::<i64>().expect("num_error")
            }
        })
        .collect();

    loop {
        match line_iter.next() {
            Some(line) => {
                let nums: Vec<String> = line.chars().map(|x| x.to_string()).collect();

                if line.contains('*') {
                    // The last line, apply the operations
                    let ops: Vec<(usize, char)> =
                        line.char_indices().filter(|(_, x)| *x != ' ').collect();

                    let mut acc = 0;
                    for (x, y) in zip(&ops, &ops[1..]) {
                        let (begin, end) = (x.0, y.0 - 1); // using inclusive..exclusive range here
                        let op = x.1;
                        acc += match op {
                            '*' => numbers[begin..end].iter().fold(1, |acc, &elem| acc * elem),
                            '+' => numbers[begin..end].iter().fold(0, |acc, &elem| acc + elem),
                            _ => 0,
                        }
                    }
                    // Handle the last range
                    let (index, op) = ops.last().unwrap();
                    acc += match op {
                        '*' => numbers[*index..].iter().fold(1, |acc, &elem| acc * elem),
                        '+' => numbers[*index..].iter().fold(0, |acc, &elem| acc + elem),
                        _ => 0,
                    };
                    return acc.to_string();
                } else {
                    numbers = zip(numbers, nums)
                        .map(|(acc, x)| {
                            if x == " " {
                                acc
                            } else {
                                acc * 10 + x.parse::<i64>().expect("foo")
                            }
                        })
                        .collect();
                }
            }
            None => break,
        }
    }
    "".to_string()
}

pub fn computer_cephalopod_number<R: BufRead>(reader: &mut R, part: usize) -> String {
    match part {
        1 => compute_preemptively(reader),
        2 => compute_rtl(reader),
        _ => panic!("Invalid part"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2025d6_compute_preemptively() {
        let mut reader = common::load_fixture("tests/fixtures/2025/day6.txt");
        assert_eq!(compute_preemptively(&mut reader), "4277556");
    }

    #[test]
    fn test_2025d6_compute_rtl() {
        let mut reader = common::load_fixture("tests/fixtures/2025/day6.txt");
        assert_eq!(compute_rtl(&mut reader), "3263827");
    }
}
