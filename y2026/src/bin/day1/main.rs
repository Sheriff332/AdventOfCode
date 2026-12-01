use std::{collections::HashMap, error::Error};
//don't judge the poor code quality plz ;-;
fn main() -> Result<(), Box<dyn Error>> {
    let input = include_str!("nums.txt").split_ascii_whitespace();
    let mut map = HashMap::new();
    for term in input {
        map.entry(term).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut v = map.keys().zip(map.values()).collect::<Vec<_>>();
    v.sort_by_key(|v| v.1);
    //v.reverse(); keep for part 1 of the puzzle
    dbg!(v[0].0.parse::<i64>()? * v[1].0.parse::<i64>()? * v[2].0.parse::<i64>()?);
    Ok(())
}
