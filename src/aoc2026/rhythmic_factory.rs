use regex::Regex;
use std::io::{self, BufRead};

pub fn numbers<R: BufRead>(reader: &mut R, _part: usize) -> Option<i64> {
    let input = io::read_to_string(reader).unwrap();
    let pattern = Regex::new(r"\[[^\[]+\]").unwrap();
    pattern
        .find_iter(&input)
        .map(|c| c.as_str())
        .for_each(|x| println!("{}", x));
    return Some(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn test_2026d5p1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(
            numbers(&mut BufReader::new(input.as_bytes()), 1).unwrap(),
            1
        );
    }
}
