use std::cmp::Ordering;
use std::collections::VecDeque;
use std::io::BufRead;
use std::iter::repeat_n;

fn _dump(segs: &VecDeque<(usize, Option<usize>, usize)>) -> String {
    segs.iter()
        .map(|seg| {
            let (_, id_opt, rle) = seg;
            match id_opt {
                None => repeat_n('.', *rle).collect(),
                Some(id) => id.to_string().repeat(*rle),
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

fn checksum(segs: &VecDeque<(usize, Option<usize>, usize)>) -> usize {
    segs.iter()
        .map(|seg| {
            let (index, id_opt, rle) = seg;
            match id_opt {
                Some(id) => (*index..(*index + rle)).sum::<usize>() * id,
                None => 0,
            }
        })
        .sum::<usize>()
}

fn move_sectors(segs: &mut VecDeque<(usize, Option<usize>, usize)>) {
    // move the sectors to free spaces
    let mut free_cursor = 0;
    let mut file_cursor = segs.len() - 1;
    let mut moved = 0; // the data already moved in the file block.

    while file_cursor > free_cursor {
        if segs[free_cursor].1.is_some() {
            free_cursor += 1;
            continue;
        }
        if segs[file_cursor].1.is_none() {
            file_cursor -= 1;
            continue;
        }

        let (free_index, _, space) = segs[free_cursor];
        let (_, id_opt, rle) = segs[file_cursor];
        let todo = rle - moved;
        match todo.cmp(&space) {
            Ordering::Equal => {
                segs[free_cursor] = (free_index, id_opt, todo);
                // Clean up the file block
                segs.remove(file_cursor);
                file_cursor -= 1;
                moved = 0;

                free_cursor += 1;
            }
            Ordering::Greater => {
                // file blocks > free space
                segs[free_cursor] = (free_index, id_opt, space);
                moved += space;
                free_cursor += 1;
            }
            Ordering::Less => {
                // file block < free space
                let remaining = space - todo;
                segs[free_cursor] = (free_index, id_opt, todo);
                free_cursor += 1;
                segs.insert(free_cursor, (free_index + todo, None, remaining));
                file_cursor += 1; // compensate the added free block.

                // Clean up the file block
                segs.remove(file_cursor);
                file_cursor -= 1;
                moved = 0;
            }
        }
    }
    if moved > 0 {
        let (idx, id_opt, rle) = segs[file_cursor];
        segs[file_cursor] = (idx, id_opt, rle - moved);
    }
}

fn move_files(segs: &mut VecDeque<(usize, Option<usize>, usize)>) {
    // Move file in one shot
    let mut file_cursor = segs.len() - 1;

    while file_cursor > 0 {
        if segs[file_cursor].1.is_none() {
            file_cursor -= 1;
            continue;
        }

        let (_, id_opt, rle) = segs[file_cursor];
        // Search the free block
        for free_cursor in 0..file_cursor {
            match segs[free_cursor] {
                (index, None, space) => {
                    match rle.cmp(&space) {
                        Ordering::Equal => {
                            segs[free_cursor] = (index, id_opt, rle);
                            segs.remove(file_cursor);
                            break;
                        }
                        Ordering::Less => {
                            segs[free_cursor] = (index, id_opt, rle);

                            let remaining = space - rle;
                            segs[free_cursor] = (index, id_opt, rle);
                            segs.insert(free_cursor + 1, (index + rle, None, remaining));
                            file_cursor += 1; // compensate the added free block.

                            // Clean up the file block
                            segs.remove(file_cursor);
                            break;
                        }
                        Ordering::Greater => {}
                    }
                }
                _ => {}
            }
        }
        file_cursor -= 1
    }
}

fn solve(input: &str, part: usize) -> usize {
    // Use the segment list to manage: (index, Some(ID), run-length)
    let mut segs: VecDeque<(usize, Option<usize>, usize)> = VecDeque::new();
    let mut index: usize = 0;

    for (i, c) in input.char_indices() {
        let id = if i % 2 == 0 { Some(i / 2) } else { None };
        let rle = c.to_digit(10).unwrap() as usize;
        if rle > 0 {
            segs.push_back((index, id, rle));
        }
        index += rle;
    }

    if part == 1 {
        move_sectors(&mut segs);
    } else {
        move_files(&mut segs);
    }
    // Compute the checksum
    checksum(&segs)
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| solve(&x, part))
        .sum::<usize>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2024d9p1() {
        assert_eq!(solve("2333133121414131402", 1), 1928);
    }

    #[test]
    fn test_2024d9p2() {
        assert_eq!(solve("2333133121414131402", 2), 2858);
    }
}
