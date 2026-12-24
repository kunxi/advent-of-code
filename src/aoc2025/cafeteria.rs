use std::cmp::{Reverse, max};
use std::collections::BinaryHeap;
use std::io::BufRead;

struct SegmentList {
    segments: Vec<(i64, i64)>,
}

impl SegmentList {
    pub fn new(ranges: Vec<(i64, i64)>) -> Self {
        // sort the ranges with min-heap
        let mut min_heap = BinaryHeap::new();
        for (x, y) in ranges {
            min_heap.push((Reverse(x), Reverse(y)));
        }
        let mut segments: Vec<(i64, i64)> = vec![];
        loop {
            // Compare the (c, d) to the last element (a, b) of segments if presented
            match min_heap.pop() {
                Some((c, d)) => {
                    match segments.pop() {
                        Some((a, b)) => {
                            if c.0 > b {
                                // NO overlapping
                                segments.push((a, b));
                                segments.push((c.0, d.0));
                            } else {
                                // Merge to (a, b) or (a, d)
                                let e = max(b, d.0);
                                segments.push((a, e));
                            }
                        }
                        None => segments.push((c.0, d.0)),
                    }
                }
                None => break,
            }
        }

        Self { segments: segments }
    }

    pub fn query(&self, needle: i64) -> bool {
        let mut low = 0;
        let mut high = self.segments.len(); // Use exclusive upper bound

        while low < high {
            let mid = low + (high - low) / 2;
            let pivot = self.segments[mid];

            if needle < pivot.0 {
                high = mid;
            } else if needle > pivot.1 {
                low = mid + 1;
            } else {
                return true;
            }
        }
        false
    }

    pub fn count(&self) -> i64 {
        self.segments.iter().map(|(x, y)| y - x + 1).sum()
    }
}

pub fn query_segments<R: BufRead>(reader: &mut R, part: usize) -> String {
    // Load the data
    let mut line_iter = reader.lines().map(|l| l.unwrap());
    let mut ranges: Vec<(i64, i64)> = vec![];
    loop {
        match line_iter.next() {
            Some(line) => {
                let parts: Option<(&str, &str)> = line.split_once('-');
                match parts {
                    Some((min, max)) => ranges.push((
                        min.parse::<i64>().expect("foo"),
                        max.parse::<i64>().expect("bar"),
                    )),
                    None => break,
                }
            }
            None => break,
        }
    }
    let segments = SegmentList::new(ranges);

    if part == 1 {
        // Now handle needles
        let mut acc = 0;
        loop {
            match line_iter.next() {
                Some(line) => {
                    let needle = line.parse::<i64>().expect("spam");
                    acc += segments.query(needle) as i64
                }
                None => break,
            }
        }
        return acc.to_string();
    } else {
        // part == 2
        return segments.count().to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2025d5_query() {
        let ranges = vec![(3, 5), (10, 14), (16, 20), (12, 18)];
        let segments = SegmentList::new(ranges);

        for &needle in [1, 8].iter() {
            assert!(!segments.query(needle));
        }

        for &needle in [5, 11, 17].iter() {
            assert!(segments.query(needle));
        }
    }

    #[test]
    fn test_2025d5_count() {
        let ranges = vec![(3, 5), (10, 14), (16, 20), (12, 18)];
        let segments = SegmentList::new(ranges);
        assert_eq!(segments.count(), 14);
    }
}
