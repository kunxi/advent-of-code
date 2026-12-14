use itertools::Itertools;
use std::io::BufRead;

fn parse_lights(s: &str) -> u32 {
    s[1..s.len() - 1].char_indices().fold(0, |acc, (index, c)| {
        let val = match c {
            '.' => 0,
            '#' => 1,
            _ => panic!("unknown character"),
        };
        acc + 2_u32.pow(index.try_into().unwrap()) * val
    })
}

fn parse_button(s: &str) -> u32 {
    s[1..s.len() - 1]
        .split(",")
        .map(|x| x.parse::<u32>().unwrap())
        .fold(0, |acc, x| acc + 2_u32.pow(x))
}

fn parse(input: &str) -> (u32, Vec<u32>) {
    let (pattern, rem) = input.split_once(" ").unwrap();
    let (buttons, _) = rem.rsplit_once(" ").unwrap();
    (
        parse_lights(pattern),
        buttons.split(" ").map(parse_button).collect(),
    )
}

fn parse_voltage(s: &str) -> Vec<u32> {
    s[1..s.len() - 1]
        .split(",")
        .map(|x| x.parse::<u32>().unwrap())
        .collect()
}

fn parse_button2(s: &str, _size: usize) -> Vec<usize> {
    s[1..s.len() - 1]
        .split(",")
        .map(|x| x.parse::<usize>().unwrap())
        .collect()
}

fn parse2(input: &str) -> (Vec<Vec<usize>>, Vec<u32>) {
    let (_, rem) = input.split_once(" ").unwrap();
    let (buttons, voltages) = rem.rsplit_once(" ").unwrap();
    let volts = parse_voltage(voltages);
    let buts = buttons
        .split(" ")
        .map(|x| parse_button2(x, volts.len()))
        .collect();
    (buts, volts)
}

fn solve(light: u32, buttons: Vec<u32>) -> usize {
    // No need to press a button twice, the xor cancel the action.
    // thus, we just need the combinations.
    for k in 1..=buttons.len() {
        for v in buttons.iter().combinations(k) {
            if v.iter().fold(0u32, |acc, &x| acc ^ x) == light {
                return k;
            }
        }
    }
    panic!()
}

fn solve2(voltages: &mut Vec<u32>, buttons: &mut Vec<Vec<usize>>) -> usize {
    // The data is guaranteed to work, so maybe we can use greedy?
    // It starts from the longest, also lowest index button, rewind if it does not work.
    // This is a constraint problem.
    let mut stack: Vec<(usize, u32)> = vec![];
    buttons.sort_by(|b, a| a.len().cmp(&b.len()));
    println!("{:?}", buttons);

    let mut cursor = 0;

    loop {
        match buttons.get(cursor) {
            Some(switches) => {
                let min = switches.iter().map(|it| voltages[*it]).min().unwrap();
                if min > 0 {
                    switches.iter().for_each(|&it| voltages[it] -= min);
                    stack.push((cursor, min));
                } else {
                    cursor += 1;
                }
            }
            None => {
                // Rewind!
                loop {
                    let (cur, count) = stack.pop().unwrap();
                    let switches = &buttons[cur];
                    switches.iter().for_each(|&it| voltages[it] += 1);
                    if count > 1 {
                        stack.push((cur, count - 1));
                        cursor = cur;
                        break;
                    }
                }
            }
        }
        // println!("cursor={cursor}, stack={stack:?}");
        // dbg!(&voltages);
        if voltages.iter().all(|&it| it == 0) {
            break;
        }
    }
    stack.len()
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let line_iter = reader.lines().map(|x| x.unwrap());
    if part == 1 {
        return format!(
            "{}",
            line_iter
                .map(|line| {
                    let (light, buttons) = parse(&line);
                    solve(light, buttons) as i64
                })
                .sum::<i64>(),
        );
    } else {
        // part 2
        return format!(
            "{}",
            line_iter
                .map(|line| {
                    let (mut buttons, mut voltages) = parse2(&line);
                    solve2(&mut voltages, &mut buttons) as i64
                })
                .sum::<i64>(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(pattern = {
        "[.##.]",
        "[...#.]",
        "[.###.#]",
    }, expected = {
        0b0110,
        0b01000,
        0b101110,
    })]
    fn test_day10_parse_lights(pattern: &str, expected: u32) {
        assert_eq!(parse_lights(pattern), expected);
    }

    #[parameterized(input = {
        "(1,3)",
        "(3)",
    }, expected = {
        vec![1, 3],
        vec![3],
    })]
    fn test_day10_parse_button2(input: &str, expected: Vec<usize>) {
        assert_eq!(parse_button2(input, 4), expected);
    }

    #[parameterized(input = {
        "(1,3)",
        "(0,3,4)",
    }, expected = {
        0b1010,
        0b11001,
    })]
    fn test_day10_parse_button(input: &str, expected: u32) {
        assert_eq!(parse_button(input), expected);
    }

    #[parameterized(line = {
        "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}",
        "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}",
        "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}",
    }, expected = {
        (0b0110, vec![8, 10, 4, 12, 5, 3]),
        (0b1000, vec![29, 12, 17, 7, 30]),
        (0b101110, vec![31, 25, 55, 6]),
    })]
    fn test_day10_parse(line: &str, expected: (u32, Vec<u32>)) {
        assert_eq!(parse(line), expected);
    }

    #[parameterized(line = {
        "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}",
    }, expected = {
        (vec![
            vec![3],
            vec![1, 3],
            vec![2],
            vec![2, 3],
            vec![0, 2],
            vec![0, 1]],
        vec![3, 5, 4, 7]),
    })]
    fn test_day10_parse2(line: &str, expected: (Vec<Vec<usize>>, Vec<u32>)) {
        assert_eq!(parse2(line), expected);
    }

    #[parameterized(line = {
        "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}",
        "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}",
        "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}",
    }, expected = {
        2,
        3,
        2,
    })]
    fn test_day10_solve(line: &str, expected: usize) {
        let (light, buttons) = parse(line);
        assert_eq!(solve(light, buttons), expected);
    }

    #[parameterized(line = {
        "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}",
        "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}",
        "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}",
    }, expected = {
        10,
        12,
        11,
    })]
    fn test_day10_solve2(line: &str, expected: usize) {
        let (mut buttons, mut voltages) = parse2(line);
        assert_eq!(solve2(&mut voltages, &mut buttons), expected);
    }
}
