use std::{collections::HashMap, error::Error, fs::read_to_string};

fn main() -> Result<(), Box<dyn Error>> {
    let str = read_to_string("day1/src/in.txt")?;

    let mut map = HashMap::new();

    str.split_whitespace()
        .map(str::parse::<i32>)
        .map(Result::unwrap)
        .for_each(|number| {
            if let Some(val) = map.get_mut(&number) {
                *val += 1;
            } else {
                map.insert(number, 1);
            }
        });

    let mut sorted = map.drain().collect::<Vec<_>>();

    sorted.sort_by(|lhs, rhs| lhs.1.cmp(&rhs.1));

    let last_3 = sorted.last_chunk::<3>().unwrap();
    let last_mul = last_3.iter().map(|v| v.0).fold(1, |f, v| f * v);

    println!("Last {}", last_mul);

    let first_3 = sorted.first_chunk::<3>().unwrap();
    let first_mul = first_3.iter().map(|v| v.0).fold(1, |f, v| f * v);

    println!("First {}", first_mul);

    Ok(())
}
