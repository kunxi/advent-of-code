use std::cmp::max;
use std::cmp::min;
use std::collections::HashSet;
use std::io::BufRead;

fn can_build(pattern: &str, parts: &HashSet<&str>, max_len: usize) -> u64 {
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

fn count_builds(pattern: &str, parts: &HashSet<&str>, max_len: usize) -> u64 {
    // Recursion does not work, we can use DP
    let mut scores: Vec<u64> = vec![0; pattern.len()];
    for cursor in 0..pattern.len() {
        // backward looking for the pattern ends with current cursor.
        let mut acc: u64 = 0;
        let length = min(cursor, max_len - 1);
        for len in 0..=length {
            let seg = &pattern[cursor - len..=cursor];
            if parts.contains(seg) {
                // the count with this pattern is the same as scores[cursor - len - 1]
                acc += if cursor - len > 0 {
                    scores[cursor - len - 1]
                } else {
                    1
                };
            }
        }
        scores[cursor] = acc;
    }
    *scores.last().unwrap()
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
                count_builds(&line, &parts, max_len)
            }
        })
        .sum::<u64>()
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
    fn test_2024d19p1_can_build(input: &str, expected: u64) {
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
    fn test_2024d19p2_count_builds(input: &str, expected: u64) {
        let parts: HashSet<_> = "r, wr, b, g, bwu, rb, gb, br".split(", ").collect();
        let max_len = parts.iter().map(|x| x.len()).max().unwrap();
        assert_eq!(count_builds(input, &parts, max_len), expected);
    }
}
