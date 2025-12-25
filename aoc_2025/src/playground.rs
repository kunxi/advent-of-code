use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::io::BufRead;

fn compute_distance(a: &Vec<i64>, b: &Vec<i64>) -> i64 {
    a.iter().zip(b.iter()).map(|(x, y)| (x - y).pow(2)).sum()
}

fn pick_n_closest_paths(positions: Vec<Vec<i64>>, n: usize) -> i64 {
    let mut distances = BinaryHeap::new();

    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let a = &positions[i];
            let b = &positions[j];
            distances.push((Reverse(compute_distance(&a, &b)), i, j));
        }
    }

    let mut circuits: Vec<HashSet<usize>> = vec![];
    for _ in 0..n {
        match distances.pop() {
            Some((_, i, j)) => {
                // Rust disallow two mutable operation as the find return the same element.
                let pi = circuits.iter().position(|c| c.contains(&i));
                let pj = circuits.iter().position(|c| c.contains(&j));

                match (pi, pj) {
                    (Some(pi), None) => {
                        circuits[pi].insert(j);
                    }
                    (None, Some(pj)) => {
                        circuits[pj].insert(i);
                    }
                    (None, None) => {
                        let mut s = HashSet::new();
                        s.insert(i);
                        s.insert(j);
                        circuits.push(s);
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
            None => {}
        }
    }

    // pick top-n largest circuit, multiple the sizes
    let mut max_heap = BinaryHeap::new();
    circuits
        .iter()
        .map(|c| c.len())
        .filter(|&x| x > 0)
        .for_each(|x| max_heap.push(x));

    (0..3)
        .map(|_| max_heap.pop().expect("max_heap"))
        .fold(1, |acc, item| acc * item as i64)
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

    let num = match part {
        0 => 10, // special case for the ut
        1 => 1000,
        _ => 0,
    };

    Some(pick_n_closest_paths(positions, num))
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
}
