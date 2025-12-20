use std::io::BufRead;
use std::iter::zip;

pub fn compute_preemptively<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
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
        assert_eq!(compute_preemptively(&mut reader, 1), Some(4277556));
    }
}
