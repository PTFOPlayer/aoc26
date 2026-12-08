use std::{
    collections::HashMap,
    error::Error,
    fs::read_to_string,
};

use itertools::Itertools;

use crate::Location::{At, Between, From};

fn main() -> Result<(), Box<dyn Error>> {
    let locations = read_to_string("day7/src/in.txt")?;

    let map = locations.lines().map(Location::parse).collect_vec();

    let mut located = HashMap::<String, (i64, i64)>::new();

    let part1 = find(&map, "SHOVEL", &mut located);

    println!("{:?}", part1);

    Ok(())
}

fn find(
    map: &[(String, Location)],
    target: &str,
    located: &mut HashMap<String, (i64, i64)>,
) -> Result<(i64, i64), String> {
    let Some((_, target_loc)) = map.iter().find(|(t, _)| t == target) else {
        return Err(target.to_string());
    };

    if let Some(location) = located.get(target) {
        return Ok(*location);
    }

    let pos = match target_loc {
        At(x, y) => (*x, *y),
        Between(a, b) => {
            let (x_a, y_a) = find(map, a, located)?;
            let (x_b, y_b) = find(map, b, located)?;

            ((x_a + x_b) / 2, (y_a + y_b) / 2)
        }
        From(a, t_x, t_y) => {
            let (x_a, y_a) = find(map, a, located)?;

            (x_a + t_x, y_a + t_y)
        }
    };

    located.insert(target.to_string(), pos);

    return Ok(pos);
}

#[derive(Debug, Clone)]
enum Location {
    At(i64, i64),
    Between(String, String),
    From(String, i64, i64),
}

impl Location {
    fn parse(str: &str) -> (String, Location) {
        let mut spearated = str.split_whitespace();

        let target = spearated.next().unwrap().to_string();
        let mut s_vec = spearated.collect_vec();

        let location = if s_vec.contains(&"at") {
            let (x, y) = parse_xy(s_vec.pop().unwrap());
            At(x, y)
        } else if s_vec.contains(&"between") {
            let a = s_vec.pop().unwrap().to_string();
            let _ = s_vec.pop(); // and
            let b = s_vec.pop().unwrap().to_string();

            Between(a, b)
        } else if s_vec.contains(&"from") {
            let a = s_vec.pop().unwrap().to_string();
            let _ = s_vec.pop(); // from
            let (x, y) = parse_xy(s_vec.pop().unwrap());

            From(a, x, y)
        } else {
            panic!("Not parsable")
        };

        (target, location)
    }
}

fn parse_xy(str: &str) -> (i64, i64) {
    str.split(",")
        .map(|i| i.parse::<i64>().unwrap())
        .collect_tuple()
        .unwrap()
}
