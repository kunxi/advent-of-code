use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::io::BufRead;

#[derive(PartialEq, Eq, Debug)]
struct Agent {
    x: i64,
    y: i64,
    vx: i64,
    vy: i64,
}

fn parse(input: &str) -> Agent {
    // p=0,4 v=3,-3
    let (pos, velocity) = input.split_once(' ').unwrap();
    let (x, y) = pos[2..].split_once(',').unwrap();
    let (vx, vy) = velocity[2..].split_once(',').unwrap();
    Agent {
        x: x.parse::<i64>().unwrap(),
        y: y.parse::<i64>().unwrap(),
        vx: vx.parse::<i64>().unwrap(),
        vy: vy.parse::<i64>().unwrap(),
    }
}

fn walk(agents: &Vec<Agent>, width: i64, height: i64, loops: i64) -> Vec<(i64, i64)> {
    agents
        .iter()
        .map(|agent| {
            let x = agent.x + agent.vx * loops;
            let y = agent.y + agent.vy * loops;
            (x.rem_euclid(width), y.rem_euclid(height))
        })
        .collect()
}

fn resolve(agents: &Vec<Agent>, width: i64, height: i64) -> i64 {
    let acc: Vec<i64> =
        walk(&agents, width, height, 100)
            .iter()
            .fold(vec![0, 0, 0, 0], |mut acc, &(x, y)| {
                if x < width / 2 && y < height / 2 {
                    acc[1] += 1;
                }
                if x > width / 2 && y < height / 2 {
                    acc[0] += 1;
                }
                if x < width / 2 && y > height / 2 {
                    acc[2] += 1;
                }
                if x > width / 2 && y > height / 2 {
                    acc[3] += 1;
                }
                acc
            });
    acc.iter().product()
}

fn render(agents: &Vec<Agent>, width: i64, height: i64, loops: i64) {
    let set: HashSet<_> = walk(&agents, width, height, loops).into_iter().collect();

    let mut heap: BinaryHeap<_> = set
        .into_iter()
        .map(|(x, y)| (Reverse(y), Reverse(x)))
        .collect();

    for i in 0..height {
        for j in 0..width {
            match heap.peek() {
                Some(&(Reverse(y), Reverse(x))) => {
                    if y == i && x == j {
                        print!("*");
                        heap.pop();
                    } else {
                        print!(".");
                    }
                }
                _ => print!("."),
            }
        }
        println!();
    }
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let agents: Vec<Agent> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| parse(&x))
        .collect();
    if part == 1 {
        resolve(&agents, 101, 103).to_string()
    } else {
        render(&agents, 101, 103, 400);
        "part 2".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2024d14_parse() {
        let input = "p=10,3 v=-1,2";
        let agent = parse(&input);
        assert_eq!(
            agent,
            Agent {
                x: 10,
                y: 3,
                vx: -1,
                vy: 2
            }
        )
    }

    #[test]
    fn test_2024d14p1() {
        let reader = common::load_fixture("tests/fixtures/2024/day14.txt");
        let agents: Vec<Agent> = reader
            .lines()
            .map(|x| x.unwrap())
            .map(|x| parse(&x))
            .collect();
        assert_eq!(resolve(&agents, 11, 7), 12);
    }
}
