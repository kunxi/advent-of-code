use std::cmp::min;
use std::collections::HashSet;
use std::io::BufRead;
use std::vec::Vec;

pub fn count<R: BufRead>(reader: &mut R, _part: usize) -> Option<i64> {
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
    for (index, row) in positions.iter().enumerate() {
        for pos in row {
            // Look forward the square (1, min(columns - pos, rows - index))
            for dim in 1..min(columns - pos, rows - index) {
                let target = *pos + dim;
                if (row.contains(&target)
                    && positions[index + dim].contains(pos)
                    && positions[index + dim].contains(&target))
                {
                    acc += 1;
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
#####",

    }, expected = {
        1, 1, 2, 2, 2, 5, 30
    })]
    fn test_2026d3p1_one(input: &str, expected: i64) {
        assert_eq!(
            count(&mut BufReader::new(input.as_bytes()), 2).unwrap(),
            expected
        );
    }
}
