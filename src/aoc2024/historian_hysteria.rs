use std::collections::HashMap;
use std::io::BufRead;

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut left = vec![];
    let mut right = vec![];

    for line in reader.lines().map(|x| x.unwrap()) {
        let data: Vec<&str> = line.split_whitespace().collect();
        left.push(data[0].parse::<i64>().unwrap());
        right.push(data[1].parse::<i64>().unwrap());
    }

    if part == 1 {
        left.sort();
        right.sort();

        left.iter()
            .zip(right.iter())
            .map(|(&x, &y)| (y - x).abs())
            .sum::<i64>()
            .to_string()
    } else {
        // part 2
        let mut counter: HashMap<i64, i64> = HashMap::new();
        for &x in right.iter() {
            counter.entry(x).and_modify(|c| *c += 1).or_insert(1);
        }
        left.iter()
            .map(|&x| x * counter.get(&x).map_or(0, |&x| x))
            .sum::<i64>()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn test_2024d1p1() {
        let input = "3   4
4   3
2   5
1   3
3   9
3   3";
        assert_eq!(main(&mut BufReader::new(input.as_bytes()), 1), "11");
    }

    #[test]
    fn test_2024d1p2() {
        let input = "3   4
4   3
2   5
1   3
3   9
3   3";
        assert_eq!(main(&mut BufReader::new(input.as_bytes()), 2), "31");
    }
}
