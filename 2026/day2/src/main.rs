use std::collections::HashMap;

use itertools::Itertools;

fn main() -> std::io::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let program = format!("r{}", input.trim_end());

    let positions: HashMap<char, i32> = "roygbv".chars().zip(0..).collect();

    println!("{}", calculate_distance(&program, &positions));

    let rearranged_program: String = program
        .chars()
        .counts()
        .into_iter()
        .sorted_by_key(|&(c, _)| "rvbgyo".find(c).unwrap())
        .flat_map(|(c, n)| std::iter::repeat_n(c, n))
        .collect();

    println!("{}", calculate_distance(&rearranged_program, &positions));

    Ok(())
}

fn calculate_distance(program: &str, positions: &HashMap<char, i32>) -> i32 {
    program
        .chars()
        .tuple_windows()
        .map(|(prev, cur)| {
            let delta = (positions[&cur] - positions[&prev] + 6) % 6;
            if delta == 0 { 6 } else { delta }
        })
        .sum()
}
