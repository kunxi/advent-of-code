use regex::Regex;

pub fn main<I>(lines: I, part: usize) -> Option<i64>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let pattern = Regex::new(r"do\(\)|don't\(\)|mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    let mut enabled = true;
    let mut acc: i64 = 0;
    for line in lines {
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
    Some(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day2() {
        let lines = vec!["xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))"];
        assert_eq!(main(lines.iter(), 1), Some(161));
    }

    #[test]
    fn test_day2_part2() {
        let lines =
            vec!["xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))"];
        assert_eq!(main(lines.iter(), 2), Some(48));
    }
}
