use std::{error::Error, fs::read_to_string};

use pathfinding::directed::dijkstra::dijkstra;

const LEFT: usize = 0;
const RIGHT: usize = 1;
const TOP: usize = 2;
const BOTTOM: usize = 3;
const LEVELS: usize = 10;
const INF: u64 = u64::MAX;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "day12/src/in.txt".to_string());
    let rooms = parse_rooms(&read_to_string(&path)?);

    let top = rooms
        .iter()
        .position(|room| room.symbol == b'T')
        .expect("starting room T not found");

    let mut costs = vec![rooms.iter().map(diagram_costs).collect::<Vec<_>>()];

    for depth in 1..LEVELS {
        let level: Vec<_> = rooms
            .iter()
            .map(|room| expanded_costs(&rooms, room, &costs[depth - 1]))
            .collect();
        costs.push(level);
    }

    match costs[LEVELS - 1][top][LEFT][RIGHT] {
        INF => println!("No path from left to right"),
        cost => println!("Shortest cost: {cost}"),
    }

    Ok(())
}

fn port_costs(
    port: impl Fn(usize) -> (usize, usize),
    successors: impl Fn(&(usize, usize)) -> Vec<((usize, usize), u64)>,
) -> [[u64; 4]; 4] {
    let mut costs = [[INF; 4]; 4];

    for from in 0..4 {
        for to in 0..4 {
            if from == to {
                costs[from][to] = 0;
            } else if let Some((_, cost)) = dijkstra(&port(from), &successors, |&p| p == port(to)) {
                costs[from][to] = cost;
            }
        }
    }

    costs
}

fn diagram_costs(room: &Room) -> [[u64; 4]; 4] {
    let size = room.diagram.len();
    let mid = (size - 1) / 2;

    let port = |side| match side {
        LEFT => (0, mid),
        RIGHT => (size - 1, mid),
        TOP => (mid, 0),
        _ => (mid, size - 1),
    };

    let successors = |&(x, y): &(usize, usize)| {
        let mut next = Vec::with_capacity(4);

        if x > 0 && room.diagram[y][x - 1] == b'.' {
            next.push(((x - 1, y), 1));
        }
        if x + 1 < size && room.diagram[y][x + 1] == b'.' {
            next.push(((x + 1, y), 1));
        }
        if y > 0 && room.diagram[y - 1][x] == b'.' {
            next.push(((x, y - 1), 1));
        }
        if y + 1 < size && room.diagram[y + 1][x] == b'.' {
            next.push(((x, y + 1), 1));
        }

        next
    };

    port_costs(port, successors)
}

fn expanded_costs(rooms: &[Room], room: &Room, prev: &[[[u64; 4]; 4]]) -> [[u64; 4]; 4] {
    let size = room.pattern.len();
    let mid = (size - 1) / 2;
    let cell = |x: usize, y: usize| y * size + x;

    let port = |side| match side {
        LEFT => (cell(0, mid), LEFT),
        RIGHT => (cell(size - 1, mid), RIGHT),
        TOP => (cell(mid, 0), TOP),
        _ => (cell(mid, size - 1), BOTTOM),
    };

    let successors = |&(c, side): &(usize, usize)| {
        let (x, y) = (c % size, c / size);
        let symbol = room.pattern[y][x];
        let sub = rooms
            .iter()
            .position(|candidate| candidate.symbol == symbol)
            .expect("room symbol not found");

        let mut next = Vec::with_capacity(8);

        for to in 0..4 {
            let cost = prev[sub][side][to];
            if to != side && cost != INF {
                next.push(((c, to), cost));
            }
        }

        match side {
            LEFT if x > 0 => next.push(((cell(x - 1, y), RIGHT), 1)),
            RIGHT if x + 1 < size => next.push(((cell(x + 1, y), LEFT), 1)),
            TOP if y > 0 => next.push(((cell(x, y - 1), BOTTOM), 1)),
            BOTTOM if y + 1 < size => next.push(((cell(x, y + 1), TOP), 1)),
            _ => {}
        }

        next
    };

    port_costs(port, successors)
}

#[derive(Debug, Clone)]
struct Room {
    symbol: u8,
    pattern: Vec<Vec<u8>>,
    diagram: Vec<Vec<u8>>,
}

fn parse_rooms(input: &str) -> Vec<Room> {
    let mut lines = input.lines().peekable();
    let mut rooms = Vec::new();

    while let Some(header) = lines.next() {
        if header.trim().is_empty() {
            continue;
        }

        let symbol = header.as_bytes()[6];

        let mut read_grid = || {
            let mut grid = Vec::new();

            while let Some(line) = lines.next() {
                if line.trim().is_empty() {
                    if !grid.is_empty() {
                        break;
                    }
                } else {
                    grid.push(line.trim().as_bytes().to_vec());
                }
            }

            grid
        };

        rooms.push(Room {
            symbol,
            pattern: read_grid(),
            diagram: read_grid(),
        });
    }

    rooms
}
