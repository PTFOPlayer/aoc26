use std::{error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let password_file = read_to_string("day8/src/in.txt")?;

    let mut lines = password_file.lines();

    let seed = lines.next().unwrap().split_whitespace().last().unwrap();
    let position_str = lines.next().unwrap().split_whitespace().last().unwrap();
    let length_str = lines.next().unwrap().split_whitespace().last().unwrap();

    let position = position_str.parse::<usize>()?;
    let length = length_str.parse::<usize>()?;

    let target_len = position + length;

    let part1_str = generate_str(seed, 0, 1, target_len);

    println!("{}", &part1_str[position - 1..position + length - 1]);

    let position = position + 100000000000000;
    let target_len = position + length;

    let part2_str = generate_str(seed, 0, 1, target_len);
    println!("{}", &part2_str[position - 1..position + length - 1]);

    Ok(())
}
fn generate_str(seed: &str, current_pos: usize, current_len: usize, target_len: usize) -> String {
    let mut result = seed.to_owned();
    let mut pos = current_pos;
    let mut len = current_len;

    loop {
        let chunk = result[pos..pos + len].chars().rev().collect::<String>();

        result.push_str(&chunk);

        if result.len() >= target_len {
            return result;
        }

        pos += 1;
        len += 1;
    }
}
