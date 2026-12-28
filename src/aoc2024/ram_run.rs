use std::io::BufRead;

fn make_maze<R: BufRead>(reader: &mut R, n: usize, rows: usize, cols: usize) -> Vec<Vec<i32>> {
    let mut maze = vec![vec![i32::MAX; cols]; rows];
    reader.lines().map(|x| x.unwrap()).take(n).for_each(|x| {
        let (x, y) = x.split_once(',').unwrap();
        maze[y.parse::<usize>().unwrap()][x.parse::<usize>().unwrap()] = -1;
    });
    maze
}

fn update(
    maze: &mut Vec<Vec<i32>>,
    stack: &mut Vec<(usize, usize)>,
    x: usize,
    y: usize,
    prev_value: i32,
) {
    let val = maze[y][x];
    if val > prev_value + 1 {
        maze[y][x] = prev_value + 1;
        stack.push((x, y));
    }
}

fn solve(mut maze: &mut Vec<Vec<i32>>) -> i32 {
    let rows = maze.len();
    let cols = maze[0].len();

    let mut stack = vec![(0, 0)];
    maze[0][0] = 0;

    // A simplified Dijkstra algorithm.
    while !stack.is_empty() {
        let mut next_stack: Vec<(usize, usize)> = Vec::new();
        stack.iter().for_each(|(x, y)| {
            let val: i32 = maze[*y][*x];

            if x + 1 < cols && maze[*y][*x + 1] >= 0 {
                update(&mut maze, &mut next_stack, *x + 1, *y, val);
            }

            if *x > 0 && maze[*y][*x - 1] >= 0 {
                update(&mut maze, &mut next_stack, *x - 1, *y, val);
            }

            if y + 1 < rows && maze[*y + 1][*x] >= 0 {
                update(&mut maze, &mut next_stack, *x, *y + 1, val);
            }

            if *y > 0 && maze[*y - 1][*x] >= 0 {
                update(&mut maze, &mut next_stack, *x, *y - 1, val);
            }
        });
        stack = next_stack.clone();
    }
    maze[rows - 1][cols - 1]
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    // Find the shortest path with BFS.
    let mut maze: Vec<Vec<i32>> = make_maze(reader, 1024, 71, 71);
    solve(&mut maze).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2024d18p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day18.txt");
        let mut maze: Vec<Vec<i32>> = make_maze(&mut reader, 12, 7, 7);
        assert_eq!(solve(&mut maze), 22);
    }
}
