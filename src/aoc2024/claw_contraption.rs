use regex::Regex;
use std::io::BufRead;

struct Pos {
    x: i64,
    y: i64,
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut current_block: Vec<String> = Vec::new();
    let mut acc: i64 = 0;

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        if line.trim().is_empty() {
            if !current_block.is_empty() {
                // Process the maze
                acc += process(&current_block, part);
                current_block.clear();
            }
        } else {
            current_block.push(line);
        }
    }
    if !current_block.is_empty() {
        acc += process(&current_block, part);
    }
    acc.to_string()
}

fn process(block: &Vec<String>, part: usize) -> i64 {
    let a = parse_button(&block[0]);
    let b = parse_button(&block[1]);
    let mut target = parse_target(&block[2]);

    if part == 2 {
        target = Pos {
            x: target.x + 10000000000000,
            y: target.y + 10000000000000,
        };
    }

    match solve(a, b, target) {
        Some((na, nb)) => 3 * na + nb,
        _ => 0,
    }
}

fn parse_button(input: &str) -> Pos {
    // Button A: X+94, Y+34
    let pattern = Regex::new(r"X\+(?<x>\d+), Y\+(?<y>\d+)").unwrap();
    let caps = pattern.captures(input).unwrap();
    Pos {
        x: caps["x"].parse::<i64>().unwrap(),
        y: caps["y"].parse::<i64>().unwrap(),
    }
}

fn parse_target(input: &str) -> Pos {
    // Prize: X=8400, Y=5400
    let pattern = Regex::new(r"X=(?<x>\d+), Y=(?<y>\d+)").unwrap();
    let caps = pattern.captures(input).unwrap();
    Pos {
        x: caps["x"].parse::<i64>().unwrap(),
        y: caps["y"].parse::<i64>().unwrap(),
    }
}

fn solve(a: Pos, b: Pos, target: Pos) -> Option<(i64, i64)> {
    let nx = b.y * target.x - b.x * target.y;
    let dx = b.y * a.x - b.x * a.y;
    let ny = a.y * target.x - a.x * target.y;
    let dy = a.y * b.x - a.x * b.y;

    if nx % dx == 0 && ny % dy == 0 {
        Some((nx / dx, ny / dy))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input={
        (
            Pos { x: 94, y: 34 },
            Pos { x: 22, y: 67 },
            Pos { x: 8400, y: 5400 },
        ),
        (
            Pos { x: 26, y: 66 },
            Pos { x: 67, y: 21},
            Pos { x: 12748, y: 12176},
        ),
        (
            Pos { x: 17, y: 86},
            Pos { x: 84, y: 37},
            Pos { x: 7870, y:6450},
        ),
        (
            Pos { x: 26, y: 66 },
            Pos { x: 67, y: 21},
            Pos { x: 10000000012748, y: 10000000012176},
        ),
    }, expected = {
        Some((80, 40)),
        None,
        Some((38, 86)),
        Some((118679050709, 103199174542))
    })]
    fn test_2024d13_solve(input: (Pos, Pos, Pos), expected: Option<(i64, i64)>) {
        let solution = solve(input.0, input.1, input.2);
        assert_eq!(solution, expected);
    }
}
