use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::io::BufRead;
use std::iter;

pub fn k_common_product<R: BufRead>(reader: &mut R, part: usize) -> String {
    // Use the HashMap with default value, alternatively, use
    let mut counter: HashMap<i64, usize> = HashMap::new();
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| x.parse::<i64>().expect("Failed to parse integer"))
        .for_each(|x| {
            counter.entry(x).and_modify(|c| *c += 1).or_insert(1);
        });

    // Use BinaryHash, a max-heap to counter the most-common
    if part == 1 {
        let mut max_heap = BinaryHeap::new();
        for (k, v) in &counter {
            max_heap.push((v, k))
        }
        return format!(
            "{}",
            iter::from_fn(|| max_heap.pop())
                .take(3)
                .map(|(_, &k)| k)
                .product::<i64>(),
        );
    } else {
        // min-heap
        let mut min_heap = BinaryHeap::new();
        for (k, v) in &counter {
            min_heap.push(Reverse((v, k)))
        }
        return format!(
            "{}",
            iter::from_fn(|| min_heap.pop())
                .take(3)
                .map(|rev| *rev.0.1)
                .product::<i64>(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common;

    #[test]
    fn test_2026d1p1() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day1.txt");
        assert_eq!(k_common_product(&mut reader, 1), "186276");
    }

    #[test]
    fn test_2026d1p2() {
        let mut reader = common::load_fixture("tests/fixtures/2026/day1.txt");
        assert_eq!(k_common_product(&mut reader, 2), "193050");
    }
}
