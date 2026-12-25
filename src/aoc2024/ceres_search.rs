use std::io::BufRead;

fn explore(maze: &Vec<Vec<char>>, i: usize, j: usize) -> i64 {
    let rows = maze.len();
    let cols = maze[0].len();
    let title = "XMAS";
    let mut acc = 0;

    let east = cols - j >= 4;
    let west = j >= 3;
    let north = i >= 3;
    let south = rows - i >= 4;
    let northwest = north && west;
    let northeast = north && east;
    let southwest = south && west;
    let southeast = south && east;

    if east {
        acc += if maze[i][j..].iter().zip(title.chars()).all(|(&a, b)| a == b) {
            1
        } else {
            0
        };
    }
    if west {
        acc += if maze[i][..=j]
            .iter()
            .rev()
            .zip(title.chars())
            .all(|(&a, b)| a == b)
        {
            1
        } else {
            0
        };
    }

    if north {
        acc += if maze[..=i]
            .iter()
            .rev()
            .zip(title.chars())
            .all(|(row, b)| row[j] == b)
        {
            1
        } else {
            0
        };
    }

    if south {
        acc += if maze[i..]
            .iter()
            .zip(title.chars())
            .all(|(row, b)| row[j] == b)
        {
            1
        } else {
            0
        };
    }

    if northwest {
        acc += if maze[..=i]
            .iter()
            .rev()
            .zip(title.chars().enumerate())
            .all(|(row, (index, b))| row[j - index] == b)
        {
            1
        } else {
            0
        };
    }

    if northeast {
        acc += if maze[..=i]
            .iter()
            .rev()
            .zip(title.chars().enumerate())
            .all(|(row, (index, b))| row[j + index] == b)
        {
            1
        } else {
            0
        };
    }

    if southwest {
        acc += if maze[i..]
            .iter()
            .zip(title.chars().enumerate())
            .all(|(row, (index, b))| row[j - index] == b)
        {
            1
        } else {
            0
        };
    }

    if southeast {
        acc += if maze[i..]
            .iter()
            .zip(title.chars().enumerate())
            .all(|(row, (index, b))| row[j + index] == b)
        {
            1
        } else {
            0
        };
    }

    acc
}

fn xmas(maze: &Vec<Vec<char>>, i: usize, j: usize) -> i64 {
    let rows = maze.len();
    let cols = maze[0].len();
    let mut acc = 0;

    if i >= 1 && rows - i >= 2 && j >= 1 && cols - j >= 2 {
        if ((maze[i - 1][j - 1] == 'M' && maze[i + 1][j + 1] == 'S')
            || (maze[i - 1][j - 1] == 'S' && maze[i + 1][j + 1] == 'M'))
            && ((maze[i - 1][j + 1] == 'M' && maze[i + 1][j - 1] == 'S')
                || (maze[i - 1][j + 1] == 'S' && maze[i + 1][j - 1] == 'M'))
        {
            acc += 1;
        }
    }
    acc
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let maze: Vec<Vec<_>> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| x.chars().collect())
        .collect();

    let rows = maze.len();
    let cols = maze[0].len();
    let mut acc = 0;

    if part == 1 {
        for i in 0..rows {
            for j in 0..cols {
                let c = maze[i][j];
                if c == 'X' {
                    acc += explore(&maze, i, j);
                }
            }
        }
    } else {
        for i in 0..rows {
            for j in 0..cols {
                let c = maze[i][j];
                if c == 'A' {
                    acc += xmas(&maze, i, j);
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
    fn test_2024d4p1() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day4.txt");
        assert_eq!(main(&mut reader, 1), "18");
    }

    #[test]
    fn test_2024d4p2() {
        let mut reader = common::load_fixture("tests/fixtures/2024/day4.txt");
        assert_eq!(main(&mut reader, 2), "9");
    }
}
