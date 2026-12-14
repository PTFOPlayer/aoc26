use std::{error::Error, fs::read_to_string};

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
    let lines = read_to_string("day11/src/in.txt")?;

    part_1(&lines);
    part_2(&lines);

    Ok(())
}

fn part_1(lines: &str) {
    let mut acc = 2026;

    lines.lines().for_each(|line| {
        let line = line
            .trim()
            .strip_prefix("acc = ")
            .unwrap()
            .split_whitespace()
            .collect_vec();

        let mut condition_checked = true;
        if let Some(cond) = line.get(5) {
            let num = line[6].parse::<i64>().unwrap();

            condition_checked = match cond {
                &"<" => acc < num,
                &">" => acc > num,
                _ => panic!(),
            };
        }

        let lhs = match line[0] {
            "acc" => acc,
            litelar => litelar.parse().unwrap(),
        };

        let op = line[1];

        let rhs = match line[2] {
            "acc" => acc,
            litelar => litelar.parse().unwrap(),
        };

        if condition_checked {
            match op {
                "+" => acc = lhs + rhs,
                "-" => acc = lhs - rhs,
                _ => panic!(),
            }
        }
    });

    println!("{}", acc);
}

fn normalize(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    v.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        if let Some(last) = out.last_mut() {
            if lo <= last.1 + 1 {
                last.1 = last.1.max(hi);
                continue;
            }
        }
        out.push((lo, hi));
    }
    out
}

fn part_2(lines: &str) {
    let mut state: Vec<(i64, i64)> = vec![(2026, 2026)];

    for line in lines.lines().rev() {
        let line = line.trim().strip_prefix("acc = ").unwrap();
        let line = line.split_whitespace().collect_vec();

        let acc_is_left = line[0] == "acc";
        let op_add = line[1] == "+";
        let constant: i64 = if acc_is_left {
            line[2].parse().unwrap()
        } else {
            line[0].parse().unwrap()
        };

        let (sign, offset): (i64, i64) = match (acc_is_left, op_add) {
            (_, true) => (1, -constant),
            (true, false) => (1, constant),
            (false, false) => (-1, constant),
        };

        let cond = line
            .get(5)
            .map(|&c| (c == "<", line[6].parse::<i64>().unwrap()));

        let image: Vec<(i64, i64)> = state
            .iter()
            .map(|&(lo, hi)| {
                if sign == 1 {
                    (lo + offset, hi + offset)
                } else {
                    (offset - hi, offset - lo)
                }
            })
            .collect();

        let next: Vec<(i64, i64)> = match cond {
            None => image,
            Some((lt, num)) => {
                let mut out: Vec<(i64, i64)> = Vec::with_capacity(state.len() * 2);
                for (&(lo, hi), &(ilo, ihi)) in state.iter().zip(&image) {
                    let (a, b) = if lt {
                        (ilo, ihi.min(num - 1))
                    } else {
                        (ilo.max(num + 1), ihi)
                    };
                    if a <= b {
                        out.push((a, b));
                    }

                    let (c, d) = if lt {
                        (lo.max(num), hi)
                    } else {
                        (lo, hi.min(num))
                    };
                    if c <= d {
                        out.push((c, d));
                    }
                }
                out
            }
        };

        state = normalize(next);
    }

    let total: i64 = state.iter().map(|&(lo, hi)| hi - lo + 1).sum();
    println!("{}", total);
}
