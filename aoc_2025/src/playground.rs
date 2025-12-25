use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::io::BufRead;

fn compute_distance(a: &Vec<i64>, b: &Vec<i64>) -> i64 {
    a.iter().zip(b.iter()).map(|(x, y)| (x - y).pow(2)).sum()
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let line_iter = reader.lines().map(|x| x.unwrap());
    let positions: Vec<Vec<i64>> = line_iter
        .map(|l| {
            l.split(",")
                .map(|x| x.parse::<i64>().expect("foo"))
                .collect()
        })
        .collect();

    let mut distances = BinaryHeap::new();

    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let a = &positions[i];
            let b = &positions[j];
            distances.push((Reverse(compute_distance(&a, &b)), i, j));
        }
    }

    let mut circuits: Vec<HashSet<usize>> = vec![];
    let mut iter = 0;
    let mut count = 0;
    let mut last_pair: (usize, usize);
    loop {
        match distances.pop() {
            Some((_, i, j)) => {
                // Rust disallow two mutable operation as the find return the same element.
                let pi = circuits.iter().position(|c| c.contains(&i));
                let pj = circuits.iter().position(|c| c.contains(&j));
                last_pair = (i, j);

                match (pi, pj) {
                    (Some(pi), None) => {
                        circuits[pi].insert(j);
                        count += 1;
                    }
                    (None, Some(pj)) => {
                        circuits[pj].insert(i);
                        count += 1;
                    }
                    (None, None) => {
                        let mut s = HashSet::new();
                        s.insert(i);
                        s.insert(j);
                        circuits.push(s);
                        count += 2;
                    }
                    (Some(pi), Some(pj)) => {
                        if pi != pj {
                            // Merge pj to pi
                            let nodes: Vec<usize> = circuits[pj].drain().collect();
                            circuits[pi].extend(nodes);
                        }
                    }
                }
            }
            None => {
                break;
            }
        }
        iter += 1;

        // The predict behavior is determined by the part:
        // 0 => iter < 10
        // 1 => iter < 1000
        // 2 => count <= position.length
        // We might use Box in the future.
        match part {
            0 => {
                if iter >= 10 {
                    break;
                }
            }
            1 => {
                if iter >= 1000 {
                    break;
                }
            }
            2 => {
                if count >= positions.len() {
                    let (i, j) = last_pair;
                    return Some(positions[i][0] * positions[j][0]);
                }
            }
            _ => {
                break;
            }
        }
    }

    // pick top-n largest circuit, multiple the sizes
    let mut max_heap = BinaryHeap::new();
    circuits
        .iter()
        .map(|c| c.len())
        .filter(|&x| x > 0)
        .for_each(|x| max_heap.push(x));

    if part < 2 {
        let result = (0..3)
            .map(|_| max_heap.pop().expect("max_heap"))
            .fold(1, |acc, item| acc * item as i64);
        return Some(result);
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};

    #[test]
    fn test_day8_distance() {
        let a: Vec<i64> = vec![162, 817, 812];
        let b: Vec<i64> = vec![57, 618, 57];
        assert_eq!(compute_distance(&a, &b), 620651);
    }

    #[test]
    fn test_day8() {
        let data = include_str!("tests/fixtures/day8.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(main(&mut reader, 0).unwrap(), 40);
    }

    #[test]
    fn test_day8_p2() {
        let data = include_str!("tests/fixtures/day8.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(main(&mut reader, 2).unwrap(), 25272);
    }
}
