use std::{error::Error, fs::read_to_string};

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
    let codes = read_to_string("day4/src/in.txt")?;

    let res = codes
        .lines()
        .map(str::trim)
        .map(|line| minimum_instructions(line))
        .fold(0, |lhs, rhs| lhs + rhs);

    println!("Part 1 {}", res);

    let one_code = String::from_utf8(
        codes
            .lines()
            .flat_map(|code| code.as_bytes().iter().map(|c| *c))
            .collect_vec(),
    )?;

    println!("Part 2 {}", minimum_instructions(&one_code));

    Ok(())
}

fn minimum_instructions(barcode: &str) -> usize {
    let colors: Vec<char> = barcode.chars().collect();
    let n = colors.len();

    for k in 1..=n {
        let mut pattern = vec![None; k];
        let mut valid = true;

        for (i, &color) in colors.iter().enumerate() {
            if color == '?' {
                continue;
            }

            let slot = &mut pattern[i % k];
            match slot {
                Some(existing) if *existing != color => {
                    valid = false;
                    break;
                }
                Some(_) => {}
                None => *slot = Some(color),
            }
        }

        if valid {
            return k;
        }
    }

    n
}
