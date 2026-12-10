use std::assert_eq;
use std::collections::{HashMap, HashSet};
use std::io::BufRead;
use std::option::Option;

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

fn pos(d: usize, index: usize, diag: Option<usize>) -> (usize, usize) {
    // Given the diagonal length, and index, compute (x, y)
    // In the upper triangle, the diag is None.
    match diag {
        Some(diag) => (diag - d + index, diag - 1 - index),
        None => (index, d - 1 - index),
    }
}

fn register(ids: &Vec<i64>, cords: &mut HashMap<i64, (usize, usize)>, diag: Option<usize>) {
    let d = ids.len();
    let spotted = HashSet::from([1, 2, 3, 2026]);
    for (index, &val) in ids.iter().enumerate() {
        if spotted.contains(&val) {
            cords.insert(val, pos(d, index, diag));
        }
    }
}

pub fn center<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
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
    // We only care about the id = 1, 2, 3, 2026
    let mut cords: HashMap<i64, (usize, usize)> = HashMap::new();
    let (&source, sink) = graph.iter().find(|(_, v)| v.len() == 2).unwrap();
    visited.insert(source);
    register(&vec![source], &mut cords, None);
    queue.extend(sink.iter().copied());

    'main: for qsize in 2.. {
        // Add the queue to the visited, and register the targeted ids.
        visited.extend(queue.iter().copied());
        register(&queue, &mut cords, None);

        // Prepare the next diag.
        let mut next_q: Vec<i64> = Vec::new();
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
            // println!("m={:?}, n={:?}", m, n);
            if m.len() == 1 {
                // Reach the diag, return the center
                if part == 1 {
                    return Some(queue[queue.len() / 2]);
                } else {
                    break 'main;
                }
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

    // Second triangle for part 2
    let diag = queue.len();
    for _ in (1..=queue.len()).rev() {
        // the second half of the matrix

        // Add the queue to the visited, and register the targeted ids.
        visited.extend(queue.iter().copied());
        register(&queue, &mut cords, Some(diag));

        // Prepare the next diag.
        let mut next_q: Vec<i64> = Vec::new();
        for w in queue.windows(2) {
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
            // println!("m={:?}, n={:?}", m, n);
            // Find the common piece of m and n
            let sa: HashSet<_> = m.into_iter().collect();
            let sb: HashSet<_> = n.into_iter().collect();
            for &it in sa.intersection(&sb) {
                // They should only have one common element
                next_q.push(*it);
            }
        }
        queue = next_q
    }
    println!("cords={:?}", cords);
    // We have S
    // [27, 9, 36]
    // [36, 7 ,31]
    // [ 1, 1,  1]
    // and the cords provide D, the conversion matrix is D * S^-1
    // then the new coordinate is M x [x, y, 1]'.

    return Some(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input={
        (4, 2), (4, 1)
    }, expected = {
        (2, 1), (1, 2)
    })]
    fn test_2026d6_pos(input: (usize, usize), expected: (usize, usize)) {
        let (d, index) = input;
        assert_eq!(pos(d, index, None), expected);
    }

    #[parameterized(input={
        (4, 2, 4), (3, 1, 4)
    }, expected = {
        (2, 1), (2, 2)
    })]
    fn test_2026d6_lower_pos(input: (usize, usize, usize), expected: (usize, usize)) {
        let (d, index, diag) = input;
        assert_eq!(pos(d, index, Some(diag)), expected);
    }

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
