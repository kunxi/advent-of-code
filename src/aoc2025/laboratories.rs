use std::collections::{HashMap, HashSet};
use std::io::BufRead;

pub fn count_beams<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut line_iter = reader.lines().map(|l| l.unwrap());

    // Iterate the remaining lines
    let mut acc: i64 = 0;
    if part == 1 {
        // Read the first line to bootstrap the beam
        let mut beams = HashSet::new();
        line_iter
            .next()
            .unwrap()
            .char_indices()
            .for_each(|(index, c)| {
                if c == 'S' {
                    beams.insert(index);
                }
            });
        for line in line_iter {
            line.char_indices().for_each(|(index, c)| {
                if c == '^' && beams.contains(&index) {
                    if index - 1 > 0 {
                        beams.insert(index - 1);
                    }
                    if index + 1 < line.len() {
                        beams.insert(index + 1);
                    }

                    acc += 1;
                    beams.remove(&index);
                }
            });
        }
    } else {
        // part 2: use a dfs to count the possible path
        // Read the first line to bootstrap the beam
        let mut beams = HashMap::new();
        line_iter
            .next()
            .unwrap()
            .char_indices()
            .for_each(|(index, c)| {
                if c == 'S' {
                    beams.insert(index, 1);
                }
            });
        for line in line_iter {
            line.char_indices().for_each(|(index, c)| {
                if c == '^' {
                    match beams.remove(&index) {
                        Some(val) => {
                            if index >= 1 {
                                *beams.entry(index - 1).or_insert(0) += val;
                            }
                            if index + 1 < line.len() {
                                *beams.entry(index + 1).or_insert(0) += val;
                            }
                        }
                        None => {}
                    }
                }
            });
            println!("beams = {:#?}", beams);
        }
        acc = beams.values().into_iter().sum();
    }
    return format!("{}", acc);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_day7_count_beams_part1() {
        let mut reader = common::load_fixture("tests/fixtures/2025/day7.txt");
        assert_eq!(count_beams(&mut reader, 1), "21");
    }

    #[test]
    fn test_day7p2_count_beams() {
        let mut reader = common::load_fixture("tests/fixtures/2025/day7.txt");
        assert_eq!(count_beams(&mut reader, 2), "40");
    }
}
