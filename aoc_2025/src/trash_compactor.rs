use std::io::BufRead;
use std::iter::zip;

fn compute_preemptively<R: BufRead>(reader: &mut R) -> Option<i64> {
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
                        return Some(
                            zip(zip(&adder, &multiplier), &ops)
                                .map(|((a, m), &op)| if op == "*" { m } else { a })
                                .sum(),
                        );
                    }
                }
            }
            None => break,
        }
    }
    None
}

fn compute_rtl<R: BufRead>(reader: &mut R) -> Option<i64> {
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
                let nums = line
                    .chars()
                    .map(|x| x.to_string())
                    .map(|x| {
                        if x == " " {
                            "0".parse::<i64>()
                        } else {
                            x.parse::<i64>()
                        }
                    })
                    .collect::<Result<Vec<i64>, _>>();

                match nums {
                    Ok(vals) => {
                        let numbers = zip(numbers, vals).map(|(x, y)| x * 10 + y).collect();
                    }
                    Err(_) => {
                        // Reach the bottom, parse the op
                        let ops: Vec<usize, String> =
                            line.char_indices().map(|(index, c)| (index, c.to_string()))
                                .fitler(|(_, x)| x != " ")
                                .collect()

                        let mut acc = 0;
                        for (x, y) in zip(&ops, &ops[1..]) {
                            let (begin, end) = (x.0, y.0); // using inclusive..exclusive raninge here
                            let op = x.1;
                            acc += match op {
                                '*' => numbers[begin..end].iter().fold(1, |acc, &elem| acc * elem),
                                '+' => numbers[begin..end].iter().fold(0, |acc, &elem| acc + elem),
                                _ => 0,
                            }
                        }
                        // Handle the last range
                        let (index, op) = ops.last();
                        acc += match op {
                            '*' => numbers[index..].iter().fold(1, |acc, &elem| acc * elem),
                            '+' => numbers[index..].iter().fold(0, |acc, &elem| acc + elem),
                            _ => 0,
                        };
                        return Some(acc);
                    }
                }
            }
            None => break,
        }
    }
    None
}

pub fn computer_cephalopod_number<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    match part {
        1 => compute_preemptively(reader),
        2 => compute_rtl(reader),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::BufReader;
    use std::path::PathBuf;

    #[test]
    fn test_compute_preemptively() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day6.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(compute_preemptively(&mut reader), Some(4277556));
    }

    #[test]
    fn test_compute_rtl() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day6.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(compute_rtl(&mut reader), Some(3263827));
    }
}
