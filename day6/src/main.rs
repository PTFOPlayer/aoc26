use std::{collections::HashMap, error::Error, fs::read_to_string};

use itertools::Itertools;
use pathfinding::directed::bfs::bfs;

fn main() -> Result<(), Box<dyn Error>> {
    let connections = read_to_string("day6/src/in.txt")?;

    let mut graph = Graph::new();

    for connection in connections.lines() {
        let [lhs, rhs] = connection.split("-").take(2).collect_array::<2>().unwrap();

        let source = lhs.parse::<i32>()?;

        let dest = rhs
            .split(",")
            .map(str::parse::<i32>)
            .map(Result::unwrap)
            .collect_vec();

        graph.insert(source, &dest);
    }

    let matrix = graph.to_matrix();

    let size = matrix.len();

    println!("Part 1 {}", matrix[size / 2][size / 2]);

    let mut pos = [(0i32, 0i32); 3];
    let mut pos_2026 = (0i32, 0i32);

    for (row, values) in matrix.iter().enumerate() {
        for (col, item) in values.iter().enumerate() {
            match *item {
                1..=3 => pos[(*item as usize) - 1] = (row as i32, col as i32),
                2026 => pos_2026 = (row as i32, col as i32),
                _ => {}
            }
        }
    }

    let targets = [(47i32, 30i32), (29, 59), (56, 35)];

    let n = size as i32;

    for _ in 0..3 {
        let mut square_dist = [0; 3];

        for i in 0..3 {
            let dr = pos[i].0 - targets[i].0;
            let dc = pos[i].1 - targets[i].1;
            square_dist[i] = dr * dr + dc * dc;
        }

        if square_dist[0] != square_dist[1] || square_dist[1] != square_dist[2] {
            pos = pos.map(|(r, c)| (c, n - 1 - r));
            pos_2026 = (pos_2026.1, n - 1 - pos_2026.0);
        }
    }

    let transform = (targets[0].0 - pos[0].0, targets[0].1 - pos[0].1);

    println!(
        "Part 2 {},{}",
        pos_2026.0 + transform.0,
        pos_2026.1 + transform.1
    );
    Ok(())
}

#[derive(Debug)]
struct Graph(HashMap<i32, Vec<i32>>);

impl Graph {
    fn new() -> Graph {
        Graph(HashMap::new())
    }

    fn insert(&mut self, src: i32, targets: &[i32]) {
        for &target in targets {
            self.0.entry(src).or_default().push(target);

            self.0.entry(target).or_default().push(src);
        }
    }

    fn bfs_dist(&self, start: i32) -> HashMap<i32, usize> {
        self.0
            .keys()
            .filter_map(|&target| {
                let path = bfs(&start, |&n| self.0[&n].clone(), |&n| n == target)?;
                Some((target, path.len() - 1))
            })
            .collect()
    }

    fn to_matrix(&self) -> Vec<Vec<i32>> {
        let corners: Vec<_> = self
            .0
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2)
            .map(|(&node, _)| node)
            .collect();

        let tl = corners[0];
        let d_tl = self.bfs_dist(tl);

        let tr = *corners[1..]
            .iter()
            .min_by_key(|&&node| d_tl[&node])
            .unwrap();

        let width = d_tl[&tr] + 1;
        let d_tr = self.bfs_dist(tr);
        let mut matrix = vec![vec![0; width]; width];

        for (&node, &a) in &d_tl {
            let b = d_tr[&node];
            let row = (a + b + 1 - width) / 2;
            let col = a - row;
            matrix[row][col] = node;
        }

        matrix
    }
}
