use counter::Counter;
use std::io::BufRead;

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let mut left = vec![];
    let mut right = vec![];

    let line_iter = reader.lines().map(|l| l.unwrap());
    for line in line_iter {
        let data: Vec<&str> = line.split_whitespace().collect();
        left.push(data[0].parse::<i64>().unwrap());
        right.push(data[1].parse::<i64>().unwrap());
    }

    if part == 1 {
        left.sort();
        right.sort();

        Some(
            left.iter()
                .zip(right.iter())
                .map(|(&x, &y)| (y - x).abs())
                .sum(),
        )
    } else {
        // part 2
        let counter = right.iter().collect::<Counter<_>>();
        Some(left.iter().map(|&x| x * counter[&x] as i64).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::BufReader;
    use std::path::PathBuf;

    #[test]
    fn test_day1() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day1.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(main(&mut reader, 1), Some(11));
    }

    #[test]
    fn test_day1_part2() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day1.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(main(&mut reader, 2), Some(31));
    }
}
