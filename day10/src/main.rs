use std::{error::Error, fs::read_to_string};

use pathfinding::directed::bfs::bfs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("day10/src/in.txt")?;
    let mut input = input.lines();

    let mut boards: Vec<Vec<Vec<u8>>> = Vec::new();

    let mut temp_board: Vec<Vec<u8>> = Vec::new();

    while let Some(line) = input.next() {
        let line = line.trim();

        if line.is_empty() {
            boards.push(temp_board);
            temp_board = Vec::new();
        } else {
            temp_board.push(line.as_bytes().to_vec());
        }
    }

    println!("Boards: {}", boards.len());

    let mut result = 1;
    for board in &boards {
        let total_len = path_find_board(board).iter().sum::<usize>();

        result *= total_len;
    }

    println!("{}", result);
    Ok(())
}

fn path_find_board(board: &Vec<Vec<u8>>) -> Vec<usize> {
    let mut robots = Vec::new();

    for (y, row) in board.iter().enumerate() {
        for (x, pos) in row.iter().enumerate() {
            if pos == &b'@' {
                robots.push((x, y));
            }
        }
    }

    let mut len = Vec::new();

    for robot in robots {
        let path = bfs(
            &robot,
            |&(x, y)| get_successors(board, x, y),
            |&(x, y)| board[y][x] == b'S',
        );
        if let Some(path) = path {
            len.push(path.len() - 1);
        }
    }

    return len;
}

fn get_successors(board: &[Vec<u8>], x: usize, y: usize) -> Vec<(usize, usize)> {
    [
        y.checked_sub(1).map(|ny| (x, ny)),
        x.checked_sub(1).map(|nx| (nx, y)),
        x.checked_add(1).map(|nx| (nx, y)),
        y.checked_add(1).map(|ny| (x, ny)),
    ]
    .into_iter()
    .flatten()
    .filter(|&(nx, ny)| board.get(ny).and_then(|row| row.get(nx)) != Some(&b'#'))
    .collect()
}
