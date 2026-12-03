use std::{collections::HashSet, error::Error, fs::read_to_string};
fn main() -> Result<(), Box<dyn Error>> {
    let map_str = read_to_string("./day3/src/in.txt")?;

    let map = map_str
        .lines()
        .map(|line| line.bytes().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let rows = map.len();
    let cols = map[0].len();

    let hashes = map
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter().enumerate().filter_map(move |(col_idx, byte)| {
                if *byte == b'#' {
                    Some((row_idx, col_idx))
                } else {
                    None
                }
            })
        })
        .collect::<HashSet<_>>();

    let mut total = 0;
    for hash in &hashes {
        total += check_candidates(*hash, (rows, cols), &hashes);
    }

    println!("Part 1 {}", total);

    println!("Part 2 {}", count_squares(hashes));

    Ok(())
}

fn check_candidates(
    start: (usize, usize),
    dims: (usize, usize),
    hashes: &HashSet<(usize, usize)>,
) -> usize {
    let (row, col) = start;
    let (cols, rows) = dims;

    let max_square_size = usize::min(rows - row, cols - col);

    let mut count = 0;

    (1..max_square_size)
        .map(|size| (row + size, col + size))
        .filter(|candidate| hashes.contains(candidate))
        .for_each(|candidate| {
            let (opposite_row, opposite_col) = candidate;
            let bottom_left = (opposite_row, col);
            let top_right = (row, opposite_col);

            if hashes.contains(&bottom_left) && hashes.contains(&top_right) {
                count += 1;
            }
        });

    count
}

fn count_squares(hashes: HashSet<(usize, usize)>) -> usize {
    let points = hashes
        .into_iter()
        .map(|(x, y)| (x as i64, y as i64))
        .collect::<HashSet<_>>();

    let pts: Vec<(i64, i64)> = points.iter().copied().collect();
    let mut count = 0;

    for (i, &(x1, y1)) in pts.iter().enumerate() {
        for &(x2, y2) in &pts[i + 1..] {
            let (p, q) = if (x1, y1) < (x2, y2) {
                ((x1, y1), (x2, y2))
            } else {
                ((x2, y2), (x1, y1))
            };

            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let (rx, ry) = (-dy, dx);

            let p3 = (q.0 + rx, q.1 + ry);
            let p4 = (p.0 + rx, p.1 + ry);

            if points.contains(&p3) && points.contains(&p4) && p < p3 && p < p4 {
                count += 1;
            }
        }
    }
    count
}
