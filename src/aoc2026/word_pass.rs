use std::io::BufRead;

pub fn main<R: BufRead>(_reader: &mut R, _part: usize) -> Option<i64> {
    println!("Password = {}", password("mrsnwqfb", 1631, 16));
    Some(1)
}

pub fn password(seed: &str, start: usize, length: usize) -> String {
    let mut password: Vec<char> = seed.chars().collect();
    for i in 1.. {
        let slice: Vec<char> = password[(i - 1)..(2 * i - 1)].iter().copied().collect();
        password.extend(slice.iter().rev());
        if (password.len() >= start + length) {
            break;
        }
    }
    return password[(start - 1)..(start - 1 + length)].iter().collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;

    #[test]
    fn test_2026d8() {
        assert_eq!(password("abcde", 60, 8), "dceacbed");
    }
}
