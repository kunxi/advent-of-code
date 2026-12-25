use std::{collections::HashMap, io::BufRead};

enum Direction {
    North,
    East,
    South,
    West,
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut maze: Vec<Vec<char>> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| x.chars().collect())
        .collect();

    let rows = maze.len();
    let cols = maze[0].len();

    let mut y: usize = 0;
    let mut x: usize = 0;
    let mut dir: Direction = Direction::North;
    'outer: for i in 0..maze.len() {
        for j in 0..maze[0].len() {
            let c = maze[i][j];
            if c == '^' {
                y = i;
                x = j;
                break 'outer;
            }
        }
    }

    loop {
        maze[y][x] = 'X';

        match dir {
            Direction::North => {
                if y == 0 {
                    break;
                } else {
                    y -= 1;
                }
            }
            Direction::East => {
                if x == cols - 1 {
                    break;
                } else {
                    x += 1;
                }
            }
            Direction::South => {
                if y == rows - 1 {
                    break;
                } else {
                    y += 1;
                }
            }
            Direction::West => {
                if x == 0 {
                    break;
                } else {
                    x -= 1;
                }
            }
        }

        // Next step, turn if hit on the wall
        if maze[y][x] == '#' {
            match dir {
                Direction::North => {
                    y += 1;
                    dir = Direction::East;
                }
                Direction::East => {
                    x -= 1;
                    dir = Direction::South;
                }
                Direction::South => {
                    y -= 1;
                    dir = Direction::West
                }
                Direction::West => {
                    x += 1;
                    dir = Direction::North;
                }
            }
        }
    }
    // Count the number of X
    maze.iter()
        .map(|row| row.iter().filter(|&c| *c == 'X').count())
        .sum::<usize>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2024d6p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day6.txt");
        assert_eq!(main(&mut reader, 1), "41");
    }
}
