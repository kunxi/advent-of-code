use std::{collections::HashSet, io::BufRead};

fn explore(maze: &Vec<Vec<u32>>, i: usize, j: usize) -> usize {
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut q: Vec<(usize, usize)> = vec![(j, i)];
    let mut acc = 0;

    let rows = maze.len();
    let cols = maze[0].len();

    while !q.is_empty() {
        let (x, y) = q.pop().unwrap();
        if !visited.contains(&(x, y)) {
            visited.insert((x, y));
            // explore the neighborhood
            let mut num = maze[y][x];
            if num == 9 {
                acc += 1;
            } else {
                num += 1;
                if x + 1 < cols && maze[y][x + 1] == num {
                    q.push((x + 1, y));
                }

                if x > 0 && maze[y][x - 1] == num {
                    q.push((x - 1, y));
                }

                if y + 1 < rows && maze[y + 1][x] == num {
                    q.push((x, y + 1));
                }

                if y > 0 && maze[y - 1][x] == num {
                    q.push((x, y - 1));
                }
            }
        }
    }
    acc
}

fn dive(maze: &Vec<Vec<u32>>, y: usize, x: usize) -> usize {
    let mut acc = 0;

    let rows = maze.len();
    let cols = maze[0].len();

    // Use dfs to find all the paths.
    let mut num = maze[y][x];
    if num == 9 {
        return 1;
    }
    num += 1;
    if x + 1 < cols && maze[y][x + 1] == num {
        acc += dive(&maze, y, x + 1);
    }

    if x > 0 && maze[y][x - 1] == num {
        acc += dive(&maze, y, x - 1);
    }

    if y + 1 < rows && maze[y + 1][x] == num {
        acc += dive(&maze, y + 1, x);
    }

    if y > 0 && maze[y - 1][x] == num {
        acc += dive(&maze, y - 1, x);
    }
    acc
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let maze: Vec<Vec<u32>> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| x.chars().map(|x| x.to_digit(10).unwrap()).collect())
        .collect();

    let rows = maze.len();
    let cols = maze[0].len();
    let mut acc = 0;

    for i in 0..rows {
        for j in 0..cols {
            if maze[i][j] == 0 {
                acc += if part == 1 {
                    explore(&maze, i, j)
                } else {
                    dive(&maze, i, j)
                }
            }
        }
    }
    acc.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2024d10p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day10.txt");
        assert_eq!(main(&mut reader, 1), "36");
    }

    #[test]
    fn test_2024d10p2() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day10.txt");
        assert_eq!(main(&mut reader, 2), "81");
    }
}
