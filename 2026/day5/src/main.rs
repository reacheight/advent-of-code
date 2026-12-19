use std::collections::HashSet;

use crate::Button::{Append, Bksp, Divide, Map, Multiply, Oct};

enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Map(u8, u8),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &[u8]) -> Button {
        if let [b'[', content @ .., b']'] = input {
            return match content {
                [n] if n.is_ascii_digit() => Append(byte_to_number(*n)),
                [b'*', n] if n.is_ascii_digit() => Multiply(byte_to_number(*n)),
                [b'/', n] if n.is_ascii_digit() && *n != b'0' => Divide(byte_to_number(*n)),
                [a, b'-', b'>', b] if a.is_ascii_digit() && b.is_ascii_digit() => {
                    Map(byte_to_number(*a), byte_to_number(*b))
                }
                [b'o', b'c', b't'] => Oct,
                [b'b', b'k', b's', b'p'] => Bksp,
                _ => panic!("not a valid button pattern {:?}", input),
            };
        }

        panic!("not a valid button pattern {:?}", input)
    }

    fn apply(&self, target: u32) -> u32 {
        match self {
            Append(n) => target * 10 + (*n as u32),
            Multiply(n) => target * (*n as u32),
            Divide(n) => target / (*n as u32),
            Map(a, b) => {
                let new_bytes: Vec<u8> = target
                    .to_string()
                    .bytes()
                    .map(|d| {
                        if byte_to_number(d) == *a {
                            number_to_byte(*b)
                        } else {
                            d
                        }
                    })
                    .collect();

                std::str::from_utf8(&new_bytes).unwrap().parse().unwrap()
            }
            Bksp => target / 10,
            Oct => format!("{:o}", target).parse().unwrap(),
        }
    }
}

fn byte_to_number(byte: u8) -> u8 {
    byte - b'0'
}

fn number_to_byte(number: u8) -> u8 {
    b'0' + number
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("where's the input?");
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(|s| s.as_bytes())
        .map(Button::parse)
        .collect();

    let mut possible_results: HashSet<u32> = HashSet::new();
    dfs(0, 0, &Bksp, &buttons, &mut possible_results);

    println!("{}", possible_results.iter().sum::<u32>());

    let mut possible_results: HashSet<u32> = HashSet::new();
    dfs2(0, &Bksp, &buttons, &mut possible_results);

    println!("{}", possible_results.iter().sum::<u32>());
}

fn dfs(depth: u8, target: u32, button: &Button, buttons: &[Button], results: &mut HashSet<u32>) {
    let new_target = button.apply(target);
    results.insert(new_target);

    if depth < 3 {
        buttons
            .iter()
            .for_each(|b| dfs(depth + 1, new_target, b, buttons, results));
    }
}

fn dfs2(target: u32, button: &Button, buttons: &[Button], results: &mut HashSet<u32>) {
    let new_target = button.apply(target);

    if results.contains(&new_target) {
        return;
    }

    if new_target < 10000 {
        results.insert(new_target);
        buttons
            .iter()
            .for_each(|b| dfs2(new_target, b, buttons, results));
    }
}
