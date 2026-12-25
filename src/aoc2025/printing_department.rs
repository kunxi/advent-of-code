use std::io::BufRead;

fn count_paper_rolls(maze: &mut Vec<Vec<char>>, mark: bool) -> i64 {
    let height = maze.len() as i32;
    let width = maze[0].len() as i32;
    let mut acc = 0;
    for i in 0i32..height {
        for j in 0i32..width {
            let c = maze[i as usize][j as usize];
            if c == '@' {
                // check the surrounding
                let positions: Vec<(i32, i32)> = vec![
                    (i - 1, j - 1),
                    (i - 1, j),
                    (i - 1, j + 1),
                    (i, j - 1),
                    (i, j + 1),
                    (i + 1, j - 1),
                    (i + 1, j),
                    (i + 1, j + 1),
                ];
                let count: i32 = positions
                    .iter()
                    .map(|(y, x)| {
                        maze.get(*y as usize)
                            .and_then(|it| it.get(*x as usize))
                            .and_then(|&it| Some((it == '@') as i32))
                            .or(Some(0))
                            .unwrap()
                    })
                    .sum();
                if count < 4 {
                    acc += 1;
                    if mark {
                        maze[i as usize][j as usize] = 'X';
                    }
                }
            }
        }
    }
    return acc;
}

fn count_paper_rolls_repeatedly(maze: &mut Vec<Vec<char>>) -> i64 {
    let mut acc = 0;
    loop {
        let count = count_paper_rolls(maze, true);
        acc += count;
        if count == 0 {
            break;
        }
    }
    return acc;
}

pub fn count_rolls<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut contents = String::new();
    let _ = reader.read_to_string(&mut contents);
    let mut maze: Vec<Vec<char>> = contents
        .split("\n")
        .filter(|&x| !x.is_empty())
        .map(|x| x.to_string().chars().collect())
        .collect();
    if part == 1 {
        return count_paper_rolls(&mut maze, false).to_string();
    } else {
        return count_paper_rolls_repeatedly(&mut maze).to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2025d4_count_paper_rolls() {
        let mut maze: Vec<Vec<char>> = "
            ..@@.@@@@.
            @@@.@.@.@@
            @@@@@.@.@@
            @.@@@@..@.
            @@.@@@@.@@
            .@@@@@@@.@
            .@.@.@.@@@
            @.@@@.@@@@
            .@@@@@@@@.
            @.@.@@@.@."
            .split("\n")
            .filter(|&x| !x.is_empty())
            .map(|x| x.to_string().chars().collect())
            .collect();
        assert_eq!(count_paper_rolls(&mut maze, false), 13);
    }

    #[test]
    fn test_2025d4_count_paper_rolls_repeatedly() {
        let mut maze: Vec<Vec<char>> = "
            ..@@.@@@@.
            @@@.@.@.@@
            @@@@@.@.@@
            @.@@@@..@.
            @@.@@@@.@@
            .@@@@@@@.@
            .@.@.@.@@@
            @.@@@.@@@@
            .@@@@@@@@.
            @.@.@@@.@."
            .split("\n")
            .filter(|&x| !x.is_empty())
            .map(|x| x.to_string().chars().collect())
            .collect();
        assert_eq!(count_paper_rolls_repeatedly(&mut maze), 43);
    }
}
