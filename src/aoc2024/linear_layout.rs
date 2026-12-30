use std::cmp::min;
use std::collections::HashSet;
use std::io::BufRead;

fn can_build(pattern: &str, parts: &HashSet<&str>, max_len: usize) -> u32 {
    if parts.contains(pattern) {
        1
    } else {
        let length = min(pattern.len(), max_len);
        for len in 1..=length {
            let seg = &pattern[0..len];
            if parts.contains(seg) {
                // Recursively can_build a subset
                let res = can_build(&pattern[len..], parts, max_len);
                if res == 1 {
                    return 1;
                }
            }
        }
        0
    }
}

fn count_builds(pattern: &str, parts: &HashSet<&str>, max_len: usize) -> u32 {
    if pattern == "" {
        return 1;
    }
    let mut acc = 0;
    let length = min(pattern.len(), max_len);
    for len in 1..=length {
        let seg = &pattern[0..len];
        if parts.contains(seg) {
            // Recursively can_build a subset
            acc += count_builds(&pattern[len..], parts, max_len);
        }
    }
    acc
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut lines = reader.lines().map(|x| x.unwrap());
    let input = lines.next().unwrap();
    let parts: HashSet<_> = input.split(", ").collect();
    let max_len = parts.iter().map(|x| x.len()).max().unwrap();
    lines.next(); // empty line

    lines
        .map(|line| {
            if part == 1 {
                can_build(&line, &parts, max_len)
            } else {
                println!("{line}");
                count_builds(&line, &parts, max_len)
            }
        })
        .sum::<u32>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input={
        "brwrr",
        "bggr",
        "gbbr",
        "rrbgbr",
        "ubwu",
        "bwurrg",
        "brgr",
        "bbrgwb",
    }, expected={
        1, 1, 1, 1, 0, 1, 1, 0
    })]
    fn test_2024d19p1_can_build(input: &str, expected: u32) {
        let parts: HashSet<_> = "r, wr, b, g, bwu, rb, gb, br".split(", ").collect();
        let max_len = parts.iter().map(|x| x.len()).max().unwrap();
        assert_eq!(can_build(input, &parts, max_len), expected);
    }

    #[parameterized(input={
        "brwrr",
        "bggr",
        "gbbr",
        "rrbgbr",
        "ubwu",
        "bwurrg",
        "brgr",
        "bbrgwb",
    }, expected={
        2, 1, 4, 6, 0, 1, 2, 0
    })]
    fn test_2024d19p2_count_builds(input: &str, expected: u32) {
        let parts: HashSet<_> = "r, wr, b, g, bwu, rb, gb, br".split(", ").collect();
        let max_len = parts.iter().map(|x| x.len()).max().unwrap();
        assert_eq!(count_builds(input, &parts, max_len), expected);
    }

    #[test]
    fn test_foo() {
        let parts: HashSet<_> = "r, wr, b, g, bwu, rb, gb, br".split(", ").collect();
        let max_len = parts.iter().map(|x| x.len()).max().unwrap();
        let input = "gbbr";
        assert_eq!(count_builds(input, &parts, max_len), 4);
    }
}
