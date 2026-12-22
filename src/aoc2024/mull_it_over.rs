use std::io::BufRead;

use regex::Regex;

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let pattern = Regex::new(r"do\(\)|don't\(\)|mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    let mut enabled = true;
    let mut acc: i64 = 0;
    for line in reader.lines().map(|x| x.unwrap()) {
        for cap in pattern.captures_iter(line.as_ref()) {
            if cap[0].starts_with("do") {
                if part == 2 {
                    // toggle the enabled
                    if &cap[0] == "don't()" {
                        enabled = false;
                    } else {
                        enabled = true;
                    }
                }
            } else if enabled {
                let x = &cap[1].parse::<i64>().unwrap();
                let y = &cap[2].parse::<i64>().unwrap();
                acc += x * y;
            }
        }
    }
    acc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn test_2024d2p1() {
        let input = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
        assert_eq!(main(&mut BufReader::new(input.as_bytes()), 1), "161");
    }

    #[test]
    fn test_2024d2p2() {
        let input = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
        assert_eq!(main(&mut BufReader::new(input.as_bytes()), 2), "48");
    }
}
