use std::io::BufRead;

pub fn find_invalid_ids<R: BufRead>(reader: &mut R) -> Option<i32> {
    for line_result in reader.lines() {
        let line = line_result.unwrap();
        for range in line.split(',') {
            println!(range);
        }
        return Some(0);
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};
    use test_log::test;

    use crate::gift_shop::find_invalid_ids;

    #[test]
    fn test_day2() {
        let data = include_str!("tests/fixtures/day2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(find_invalid_ids(&mut reader).unwrap(), 3);
    }
}
