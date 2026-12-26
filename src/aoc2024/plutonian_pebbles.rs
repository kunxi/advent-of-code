use std::collections::VecDeque;
use std::io::BufRead;

fn split(num: i64) -> Option<(i64, i64)> {
    let s = num.to_string();
    if s.len() % 2 == 0 {
        let x = &s[0..s.len() / 2];
        let y = &s[s.len() / 2..];
        Some((x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()))
    } else {
        None
    }
}

fn mutate(numbers: &mut VecDeque<i64>) {
    // Apply the rule
    let mut i = 0;
    while i < numbers.len() {
        if numbers[i] == 0 {
            numbers[i] = 1;
        } else {
            match split(numbers[i]) {
                Some((x, y)) => {
                    numbers[i] = x;
                    numbers.insert(i + 1, y);
                    i += 1;
                }
                None => numbers[i] = numbers[i] * 2024,
            }
        }
        i += 1;
    }
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut buf = String::new();
    reader.read_to_string(&mut buf).unwrap();
    let mut numbers: VecDeque<_> = buf
        .split_whitespace()
        .map(|x| x.parse::<i64>().unwrap())
        .collect();

    let loops: usize = if part == 1 { 25 } else { 75 };

    for _ in 0..loops {
        mutate(&mut numbers);
    }
    numbers.len().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2024d11p1() {
        let input = "125 17";
        assert_eq!(main(&mut input.as_bytes(), 1), "55312");
    }
}
