use std::cmp::Ordering;
use std::cmp::max;
use std::io::BufRead;

pub fn cmp(a: usize, b: &usize) -> i32 {
    match a.cmp(b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

pub fn get_largest_rect<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    let mut top_left: Vec<(usize, usize)> = vec![];
    let mut top_right: Vec<(usize, usize)> = vec![];
    let mut bottom_left: Vec<(usize, usize)> = vec![];
    let mut bottom_right: Vec<(usize, usize)> = vec![];

    let line_iter = reader.lines().map(|x| x.unwrap());
    for line in line_iter {
        let tile = line.split_once(",").unwrap();
        let x = tile.0.parse::<usize>().expect("x");
        let y = tile.1.parse::<usize>().expect("y");

        // Pick a tile with smaller x, or smaller y
        top_left.retain(|(a, b)| cmp(*a, &x) + cmp(*b, &y) <= 0);
        if top_left.iter().all(|(a, b)| cmp(*a, &x) + cmp(*b, &y) >= 0) {
            top_left.push((x, y));
        }

        // Pick a tile with smaller x, or larger y
        bottom_left.retain(|(a, b)| cmp(x, a) + cmp(*b, &y) >= 0);
        if bottom_left
            .iter()
            .all(|(a, b)| cmp(x, a) + cmp(*b, &y) <= 0)
        {
            bottom_left.push((x, y));
        }

        // Pick the tile with larger x, or smaller y
        top_right.retain(|(a, b)| cmp(*a, &x) + cmp(y, b) >= 0);
        if top_right.iter().all(|(a, b)| cmp(*a, &x) + cmp(y, b) <= 0) {
            top_right.push((x, y));
        }

        // bottom_right only keep elements with larger x, or larger y
        bottom_right.retain(|(a, b)| cmp(*a, &x) + cmp(*b, &y) >= 0);
        if bottom_right
            .iter()
            .all(|(a, b)| cmp(*a, &x) + cmp(*b, &y) <= 0)
        {
            bottom_right.push((x, y));
        }
    }

    // Dump everything
    println!("top_left={:#?}", top_left);
    println!("bottom_left={:#?}", bottom_left);
    println!("top_right={:#?}", top_right);
    println!("bottom_right={:#?}", bottom_right);

    // Build the rect (top-left, bottom_right) and (top_right, bottom_left)
    let mut largest_rect: i64 = 0;

    for (x, y) in top_left.iter() {
        for (a, b) in bottom_right.iter() {
            if (a > x && b > y) {
                let rect = (a - x + 1) * (b - y + 1);
                largest_rect = max(rect.try_into().unwrap(), largest_rect);
            }
        }
    }

    for (x, y) in top_right.iter() {
        for (a, b) in bottom_left.iter() {
            if (x > a && b > y) {
                let rect = (x - a + 1) * (b - y + 1);
                largest_rect = max(rect.try_into().unwrap(), largest_rect);
            }
        }
    }

    Some(largest_rect)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::BufReader;
    use std::path::PathBuf;

    #[test]
    fn test_largest_rect() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day9.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(get_largest_rect(&mut reader, 1), Some(50));
    }
}
