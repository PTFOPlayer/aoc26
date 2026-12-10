use std::{error::Error, fs::read_to_string};

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

fn main() -> Result<(), Box<dyn Error>> {
    let mut board: Vec<Vec<u8>> = read_to_string("day9/src/in.txt")?
        .lines()
        .map(|l| l.as_bytes().to_vec())
        .collect();

    solve(&mut board);

    let total: u64 = board
        .iter()
        .enumerate()
        .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, &ch)| (r, c, ch)))
        .filter_map(|(r, c, ch)| {
            let base = match ch {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => return None,
            };
            Some(base * (1 + r as u64 + 1000 * c as u64))
        })
        .sum();

    println!("{total}");
    Ok(())
}

fn dirs(ch: u8) -> Option<u8> {
    match ch {
        b'|' => Some(UP | DOWN),
        b'-' => Some(LEFT | RIGHT),
        b'F' => Some(DOWN | RIGHT),
        b'7' => Some(DOWN | LEFT),
        b'L' => Some(UP | RIGHT),
        b'J' => Some(UP | LEFT),
        _ => None,
    }
}

fn shape(d: u8) -> Option<u8> {
    match d {
        x if x == UP | DOWN => Some(b'|'),
        x if x == LEFT | RIGHT => Some(b'-'),
        x if x == DOWN | RIGHT => Some(b'F'),
        x if x == DOWN | LEFT => Some(b'7'),
        x if x == UP | RIGHT => Some(b'L'),
        x if x == UP | LEFT => Some(b'J'),
        _ => None,
    }
}

fn solve(board: &mut [Vec<u8>]) {
    let h = board.len();
    let w = board[0].len();
    let neighbours = [
        (-1isize, 0isize, UP, DOWN),
        (0, 1, RIGHT, LEFT),
        (1, 0, DOWN, UP),
        (0, -1, LEFT, RIGHT),
    ];

    loop {
        let mut changed = false;

        for r in 0..h {
            for c in 0..w {
                if board[r][c] != b'.' {
                    continue;
                }

                let mut must = 0u8;
                let mut possible = 0u8;
                for &(dr, dc, dir, opp) in &neighbours {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                        continue;
                    }
                    let n = board[nr as usize][nc as usize];
                    match n {
                        b'#' => {}
                        b'.' => possible |= dir,
                        _ => {
                            if dirs(n).is_some_and(|d| d & opp != 0) {
                                must |= dir;
                                possible |= dir;
                            }
                        }
                    }
                }

                let target = if must.count_ones() == 2 {
                    must
                } else if possible.count_ones() == 2 {
                    possible
                } else {
                    continue;
                };

                if let Some(ch) = shape(target) {
                    board[r][c] = ch;
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }
}
