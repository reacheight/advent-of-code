use std::{collections::HashSet, fs::read_to_string};

const WILDCARD: u8 = b'?';

fn main() {
    let input = read_to_string("input.txt").expect("could not read input");

    let part1: usize = input
        .trim()
        .lines()
        .map(calculate_min_instructions_len)
        .sum();
    println!("{part1}");

    let whole_barcode: String = input.trim().lines().collect();
    let part2 = calculate_min_instructions_len(&whole_barcode);
    println!("{part2}");
}

fn calculate_min_instructions_len(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let mut unique_chars = HashSet::new();

    for &b in bytes {
        if b != WILDCARD {
            unique_chars.insert(b);
        }
    }

    if unique_chars.len() <= 1 {
        return 1;
    }

    for i in 2..(bytes.len()) {
        if is_correct_instructions(bytes, i) {
            return i;
        }
    }

    bytes.len()
}

fn is_correct_instructions(barcode: &[u8], border: usize) -> bool {
    for i in 0..border {
        let mut expected = barcode[i];

        for &barcode_char in barcode[i..].iter().step_by(border) {
            if barcode_char == WILDCARD {
                continue;
            }

            if expected == WILDCARD {
                expected = barcode_char;
            } else if expected != barcode_char {
                return false;
            }
        }
    }

    true
}
