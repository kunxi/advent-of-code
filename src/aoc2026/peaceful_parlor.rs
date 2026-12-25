use log::debug;
use std::{collections::HashSet, io::BufRead};

fn draw(board: &mut Vec<Vec<char>>) {
    let rows = board.len();
    let cols = board[0].len();

    // Compute the degree of freedom, DoF.
    loop {
        let mut acc: i32 = 0;
        for y in 0..rows {
            for x in 0..cols {
                let it = board[y][x];
                if it != '.' {
                    continue;
                }
                let mut dof: Vec<char> = Vec::new();
                // Left, specify the hard constraint, L vs soft constraint, l
                if x > 0 && ".FL-".contains(board[y][x - 1]) {
                    dof.push(if board[y][x - 1] == '.' { 'l' } else { 'L' });
                }
                // Right
                if x + 1 < cols && ".7J-".contains(board[y][x + 1]) {
                    dof.push(if board[y][x + 1] == '.' { 'r' } else { 'R' });
                }
                // Up
                if y > 0 && ".F7|".contains(board[y - 1][x]) {
                    dof.push(if board[y - 1][x] == '.' { 'u' } else { 'U' });
                }
                // Down
                if y + 1 < rows && ".LJ|".contains(board[y + 1][x]) {
                    dof.push(if board[y + 1][x] == '.' { 'd' } else { 'D' });
                }

                if dof.len() == 2 {
                    // Convert to uppercase
                    let dof2: Vec<char> = dof.iter().map(|x| x.to_ascii_uppercase()).collect();
                    match dof2.as_slice() {
                        ['L', 'R'] => board[y][x] = '-',
                        ['L', 'U'] => board[y][x] = 'J',
                        ['L', 'D'] => board[y][x] = '7',
                        ['R', 'U'] => board[y][x] = 'L',
                        ['R', 'D'] => board[y][x] = 'F',
                        ['U', 'D'] => board[y][x] = '|',
                        _ => {}
                    }
                    acc += 1;
                } else {
                    let dof3: HashSet<char> = dof.into_iter().collect();
                    acc += 1;
                    match &dof3 {
                        // hard constraint
                        s if s.is_superset(&HashSet::from(['L', 'R'])) => board[y][x] = '-',
                        s if s.is_superset(&HashSet::from(['L', 'U'])) => board[y][x] = 'J',
                        s if s.is_superset(&HashSet::from(['L', 'D'])) => board[y][x] = '7',
                        s if s.is_superset(&HashSet::from(['R', 'U'])) => board[y][x] = 'L',
                        s if s.is_superset(&HashSet::from(['R', 'D'])) => board[y][x] = 'F',
                        s if s.is_superset(&HashSet::from(['U', 'D'])) => board[y][x] = '|',
                        _ => {
                            acc -= 1 /* nothing found */
                        }
                    }
                }
            }
        }
        if acc == 0 {
            break;
        }
    }
}

fn calc(board: &Vec<Vec<char>>) -> usize {
    let mut acc: usize = 0;
    for (y, row) in board.iter().enumerate() {
        for (x, &it) in row.iter().enumerate() {
            let factor = 1 + y + x * 1000;
            let base = match it {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            acc += factor * base;
        }
    }
    acc
}

pub fn print<R: BufRead>(reader: &mut R, _part: usize) -> String {
    let mut board: Vec<Vec<char>> = reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| x.chars().collect())
        .collect();
    draw(&mut board);
    debug!("board={:?}", board);
    "hello".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    use std::assert_eq;

    #[parameterized(input = {
"F.7#..
......
F...F.
L..7..
......
...#..",

"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    }, expected = {
"F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",

"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
    })]
    fn test_2026d9p1_draw(input: &str, expected: &str) {
        let mut board = input.lines().map(|x| x.chars().collect()).collect();
        draw(&mut board);
        let new_board = board
            .iter()
            .map(|r| r.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(new_board, expected);
    }

    #[parameterized(input = {
"F-7
|#|
L-J",

"F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J",
    }, expected = { 50104, 1853455 }
    )]
    fn test_2026d9p1_calc(input: &str, expected: usize) {
        let board = input.lines().map(|x| x.chars().collect()).collect();
        assert_eq!(calc(&board), expected);
    }
}
