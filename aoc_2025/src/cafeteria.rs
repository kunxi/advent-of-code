use std::cmp::{Reverse, max};
use std::collections::BinaryHeap;

struct Segments {
    segments: Vec<(i32, i32)>,
}

impl Segments {
    pub fn new(ranges: Vec<(i32, i32)>) -> Self {
        // sort the ranges with min-heap
        let mut min_heap = BinaryHeap::new();
        for (x, y) in ranges {
            min_heap.push((Reverse(x), Reverse(y)));
        }
        let mut segments: Vec<(i32, i32)> = vec![];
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

    pub fn query(&self, needle: i32) -> bool {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query() {
        let ranges = vec![(3, 5), (10, 14), (16, 20), (12, 18)];
        let segments = Segments::new(ranges);

        for &needle in [1, 8].iter() {
            assert!(!segments.query(needle));
        }

        for &needle in [5, 11, 17].iter() {
            assert!(segments.query(needle));
        }
    }
}
