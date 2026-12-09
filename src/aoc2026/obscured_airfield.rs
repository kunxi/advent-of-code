use std::assert_eq;
use std::collections::{HashMap, HashSet};
use std::io::BufRead;

fn parse(input: &str) -> (i64, Vec<i64>) {
    match input.split_once('-') {
        Some((s, r)) => {
            let source: i64 = s.parse().expect("Failed to parse integer");
            let sink: Vec<i64> = r
                .split(',')
                .map(|x| x.parse().expect("Failed to parse integer"))
                .collect();
            return (source, sink);
        }
        None => panic!("Invalid format"),
    }
}

pub fn center<R: BufRead>(reader: &mut R, _part: usize) -> Option<i64> {
    // Start from the corner with degree == 2, the vertex is in the edge has degree = 3.
    // Prepare the graph.
    let mut graph: HashMap<i64, Vec<i64>> = HashMap::new();
    reader.lines().map(|x| x.unwrap()).for_each(|x| {
        let (source, sink) = parse(&x);
        let el: &mut Vec<i64> = graph.entry(source).or_insert(Vec::new());
        el.extend(sink.iter().copied());

        for &x in &sink {
            let el: &mut Vec<i64> = graph.entry(x).or_insert(Vec::new());
            el.push(source);
        }
    });

    // Find the top-left corner with degree = 2, then scan from top-left to bottom-right.
    let mut queue: Vec<i64> = Vec::new();
    let mut visited: HashSet<i64> = HashSet::new();
    let (&source, sink) = graph.iter().find(|(_, v)| v.len() == 2).unwrap();
    visited.insert(source);
    queue.extend(sink.iter().copied());

    for qsize in 2.. {
        // Add the queue to the visited.
        visited.extend(queue.iter().copied());
        // Prepare the next diag.
        let mut next_q: Vec<i64> = Vec::new();
        println!("queue={:?}", queue);
        for (i, w) in queue.windows(2).enumerate() {
            let candidates: Vec<Vec<i64>> = w
                .iter()
                .map(|v| {
                    graph[v]
                        .iter()
                        .copied()
                        .filter(|&x| !visited.contains(&x))
                        .collect()
                })
                .collect();

            // We should expect the ((a, b), (c, d)) in the candidates.
            assert_eq!(candidates.len(), 2);
            let (m, n) = (&candidates[0], &candidates[1]);
            println!("m={:?}, n={:?}", m, n);
            if m.len() == 1 {
                // Reach the diag, return the center
                return Some(queue[queue.len() / 2]);
            }
            let (a, b) = (m[0], m[1]);
            let (c, d) = (n[0], n[1]);

            if i == 0 {
                // Left edge: push a, b
                if b == c || b == d {
                    next_q.push(a);
                    next_q.push(b);
                } else {
                    next_q.push(b);
                    next_q.push(a);
                }
            } else {
                // Middle + Right: push b
                if b == c || b == d {
                    next_q.push(b);
                } else {
                    next_q.push(a);
                }
            }
            if i == qsize - 2 {
                if c == a || c == b {
                    next_q.push(d);
                } else {
                    next_q.push(c);
                }
            }
        }
        queue = next_q;
    }
    return Some(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2026d6p1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(center(&mut input.as_bytes(), 1), Some(6));
    }
}
