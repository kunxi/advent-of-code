use std::cmp::min;
use std::collections::HashSet;
use std::io::BufRead;
use std::vec::Vec;

pub fn count<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    // Read the map
    let lines = reader.lines().map(|x| x.unwrap());
    let mut columns: usize = 0;

    // Convert the map to the HashSet
    let mut positions: Vec<HashSet<usize>> = Vec::new();
    for line in lines {
        let mut set: HashSet<usize> = HashSet::new();
        for (index, c) in line.char_indices() {
            if c == '#' {
                set.insert(index);
            }
        }
        positions.push(set);
        columns = line.chars().count();
    }
    let rows = positions.len();

    // Probe the square
    let mut acc: i64 = 0;
    if part == 1 {
        for (y, row) in positions.iter().enumerate() {
            for &x in row {
                // Look forward the square (1, min(columns - pos, rows - index))
                for dim in 1..min(columns - x, rows - y) {
                    if row.contains(&(x + dim))
                        && positions[y + dim].contains(&x)
                        && positions[y + dim].contains(&(x + dim))
                    {
                        acc += 1;
                    }
                }
            }
        }
    } else {
        // Rotate the square, using manhattan-distance.
        // The top-left corner is (x, y), with width as dim, rotate the square:
        // - (x + t, y + dim - t)
        // - (x + 2t - dim, y + dim)
        // - (x - dim + t, y + t)
        // t = 1..=dim.
        for (y, row) in positions.iter().enumerate() {
            for &x in row {
                // Rotated squares reach only x+t at the right edge, so dim is
                // bounded by rows, not columns; contains() rejects off-grid x.
                for dim in 1..rows - y {
                    for t in 1..=dim {
                        if (x + 2 * t) as i32 - dim as i32 >= 0 && (x + t) as i32 - dim as i32 >= 0
                        {
                            if positions[y + dim - t].contains(&(x + t))
                                && positions[y + dim].contains(&(x + 2 * t - dim))
                                && positions[y + t].contains(&(x + t - dim))
                            {
                                acc += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    return Some(acc);
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    use std::io::BufReader;

    #[parameterized(input = {
"#...#
.....
.....
.....
#...#",
"#.###
.##.#
##.##
.#.#.
.##.#",

"#..#
.##.
.##.
#..#",

"#...#
.....
..#.#
.....
#.#.#",

".##..
.##.#
.....
#.##.
..##.",

"#.#.#
.....
#.#.#
.....
#.#.#",

"#####
#####
#####
#####
#####"
    }, expected = {
        1, 1, 2, 2, 2, 5, 30
    })]
    fn test_2026d3p1(input: &str, expected: i64) {
        assert_eq!(
            count(&mut BufReader::new(input.as_bytes()), 1).unwrap(),
            expected
        );
    }

    #[parameterized(input = {
"#...#
.....
.....
.....
#...#",

".#...
....#
.....
#....
...#.",

"....#..
.......
#......
.......
......#
.......
..#....",

"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",

"#######
#######
#######
#######
#######
#######
#######"
    }, expected = {
        1, 1, 1, 6, 196
    })]
    fn test_2026d3p2(input: &str, expected: i64) {
        assert_eq!(
            count(&mut BufReader::new(input.as_bytes()), 2).unwrap(),
            expected
        );
    }
}
