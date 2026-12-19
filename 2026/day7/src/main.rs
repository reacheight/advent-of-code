use std::collections::HashMap;

use itertools::Itertools;

use crate::Instruction::{At, Between, From};

type Location = String;
type Point = (i32, i32);

enum Instruction {
    At(Point),
    From(Location, Point),
    Between(Location, Location),
}

fn str_to_i32(s: &str) -> i32 {
    s.parse().unwrap()
}

fn calculate_location(
    location: &str,
    instructions: &HashMap<Location, Instruction>,
    calculated: &mut HashMap<Location, Point>,
) -> Point {
    if let Some(&point) = calculated.get(location) {
        return point;
    }

    let instruction = instructions.get(location).unwrap();

    let result = match instruction {
        At(point) => *point,
        From(from, delta) => {
            let from_result = calculate_location(from, instructions, calculated);
            (from_result.0 + delta.0, from_result.1 + delta.1)
        }
        Between(l1, l2) => {
            let l1_result = calculate_location(l1, instructions, calculated);
            let l2_result = calculate_location(l2, instructions, calculated);

            (
                (l1_result.0 + l2_result.0) / 2,
                (l1_result.1 + l2_result.1) / 2,
            )
        }
    };

    calculated.insert(location.to_owned(), result);

    result
}

fn parse_instruction(input: &str) -> (Location, Instruction) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    match parts[..] {
        [location, "is", "at", coord] => {
            let coord = coord.split(',').map(str_to_i32).next_tuple().unwrap();
            (location.to_owned(), At(coord))
        }
        [location, "is", delta, "from", from] => {
            let delta = delta.split(',').map(str_to_i32).next_tuple().unwrap();
            (location.to_owned(), From(from.to_owned(), delta))
        }
        [location, "is", "between", l1, "and", l2] => {
            (location.to_owned(), Between(l1.to_owned(), l2.to_owned()))
        }
        _ => panic!("not a valid location instruction"),
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let instructions: HashMap<Location, Instruction> =
        input.lines().map(parse_instruction).collect();

    let mut calculated: HashMap<Location, Point> = HashMap::new();

    let shovel_location = calculate_location("SHOVEL", &instructions, &mut calculated);
    println!("{:?}", shovel_location);
}
