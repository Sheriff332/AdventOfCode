use std::collections::HashMap;
//don't judge the poor code quality plz ;-;
fn main() {
    let input = include_str!("nums.txt").split_ascii_whitespace();
    let mut map = HashMap::new();
    for term in input {
        map.entry(term.parse::<i64>().unwrap())
            .and_modify(|x| *x += 1)
            .or_insert(1);
    }
    let mut v = map.keys().zip(map.values()).collect::<Vec<_>>();
    let a = v.select_nth_unstable_by_key(map.len() - 4, |a| *a.1).2;
    // let b = v.select_nth_unstable_by_key(3, |a| *a.1).0; for part 2, replace a with b
    dbg!(a.iter().map(|x| *x.0).product::<i64>());
}
