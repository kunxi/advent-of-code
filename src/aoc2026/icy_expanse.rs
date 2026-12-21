use log::debug;
use std::collections::HashSet;
use std::io::BufRead;

fn explore(x: usize, y: usize, rows: usize, cols: usize) -> impl Iterator<Item = (usize, usize)> {
    [
        x.checked_sub(1).map(|nx| (nx, y)),
        x.checked_add(1).filter(|&nx| nx < cols).map(|nx| (nx, y)),
        y.checked_sub(1).map(|ny| (x, ny)),
        y.checked_add(1).filter(|&ny| ny < rows).map(|ny| (x, ny)),
    ]
    .into_iter()
    .flatten()
}

fn find_path(maze: &Vec<Vec<char>>, x: usize, y: usize) -> i64 {
    let rows = maze.len();
    let cols = maze[0].len();

    let mut dist: i64 = 0;
    let mut q: HashSet<(usize, usize)> = HashSet::new();
    q.insert((x, y));

    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    debug!("find_path: ({}, {})", x, y);
    'outer: while !q.is_empty() {
        debug!("q={:?}", q);
        let mut next_q: HashSet<(usize, usize)> = HashSet::new();
        for &(x, y) in &q {
            let next_steps: Vec<(usize, usize)> = explore(x, y, rows, cols)
                .filter(|it| !visited.contains(it))
                .filter(|&(dx, dy)| maze[dy][dx] == '.' || maze[dy][dx] == 'S')
                .collect();
            // S found?
            if next_steps.iter().any(|&(nx, ny)| maze[ny][nx] == 'S') {
                dist += 1; // immediately exit, bypass the dist update at the end of the loop.
                break 'outer;
            }
            visited.extend(&next_steps);
            next_q.extend(next_steps);
        }
        q = next_q;
        dist += 1;
    }
    debug!("dist={}", dist);
    dist
}

fn process(block: &Vec<String>) -> i64 {
    let mut acc: i64 = 0;
    let maze: Vec<Vec<char>> = block.iter().map(|x| x.chars().collect()).collect();
    for (y, row) in maze.iter().enumerate() {
        for (x, it) in row.iter().enumerate() {
            if *it == '@' {
                acc += find_path(&maze, x, y);
            }
        }
    }
    acc
}

pub fn main<R: BufRead>(reader: &mut R, _part: usize) -> String {
    let mut current_block: Vec<String> = Vec::new();
    let mut mul: i64 = 1;

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        if line.trim().is_empty() {
            if !current_block.is_empty() {
                // Process the maze
                mul *= process(&current_block);
                current_block.clear();
            }
        } else {
            current_block.push(line);
        }
    }
    if !current_block.is_empty() {
        mul *= process(&current_block);
    }
    mul.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2026d10p1_find_path() {
        let maze = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"
            .lines()
            .map(|x| x.chars().collect())
            .collect();

        assert_eq!(find_path(&maze, 1, 1), 8);
        assert_eq!(find_path(&maze, 7, 1), 8);
        assert_eq!(find_path(&maze, 13, 1), 12);
    }
    #[test]
    fn test_2026d10p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day10.txt");
        assert_eq!(main(&mut reader, 1), "48384");
    }
}
