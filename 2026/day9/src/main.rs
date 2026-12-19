use std::collections::HashSet;

use crate::Direction::*;
use crate::Tile::*;

#[derive(PartialEq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Tile {
    fn where_can_go(&self) -> HashSet<Direction> {
        match self {
            Obstruction => HashSet::new(),
            Damaged => HashSet::from([Above, Below, Left, Right]),
            Vertical => HashSet::from([Above, Below]),
            Horizontal => HashSet::from([Left, Right]),
            BelowRight => HashSet::from([Below, Right]),
            BelowLeft => HashSet::from([Below, Left]),
            AboveRight => HashSet::from([Above, Right]),
            AboveLeft => HashSet::from([Above, Left]),
        }
    }

    fn where_must_go(&self) -> HashSet<Direction> {
        match self {
            Damaged => HashSet::new(),
            _ => self.where_can_go(),
        }
    }

    fn can_go(&self, direrction: Direction) -> bool {
        self.where_can_go().contains(&direrction)
    }

    fn must_go(&self, direrction: Direction) -> bool {
        self.where_must_go().contains(&direrction)
    }

    fn to_byte(&self) -> u8 {
        match self {
            Obstruction => b'#',
            Damaged => b'.',
            Vertical => b'|',
            Horizontal => b'-',
            BelowRight => b'F',
            BelowLeft => b'7',
            AboveRight => b'L',
            AboveLeft => b'J',
        }
    }

    fn print_time(&self) -> Option<usize> {
        match self {
            Obstruction => None,
            Damaged => None,
            Vertical => Some(2),
            Horizontal => Some(3),
            BelowRight => Some(5),
            BelowLeft => Some(7),
            AboveRight => Some(11),
            AboveLeft => Some(13),
        }
    }

    fn parse(input: u8) -> Tile {
        match input {
            b'#' => Obstruction,
            b'.' => Damaged,
            b'|' => Vertical,
            b'-' => Horizontal,
            b'F' => BelowRight,
            b'7' => BelowLeft,
            b'L' => AboveRight,
            b'J' => AboveLeft,
            _ => panic!("not a tile"),
        }
    }
}

#[derive(PartialEq, Eq, Hash)]
enum Direction {
    Above,
    Below,
    Right,
    Left,
}

struct Mainboard {
    grid: Vec<Vec<Tile>>,
    height: usize,
    width: usize,
}

impl Mainboard {
    fn calculate_print_time(&self) -> usize {
        let mut total_time = 0;

        for i in 0..self.height {
            for j in 0..self.width {
                if let Some(base_time) = self.grid[i][j].print_time() {
                    total_time += base_time * (1 + i + j * 1000);
                }
            }
        }

        total_time
    }

    fn fix(&mut self) -> u32 {
        let mut fixed_count = 0;

        for i in 0..self.height {
            for j in 0..self.width {
                if self.grid[i][j] != Damaged {
                    continue;
                }

                let (possible_directions, must_directions) = self.get_directions(i, j);
                let fixing_directions = if must_directions.len() == 2 {
                    must_directions
                } else {
                    possible_directions
                };

                fixed_count += 1;

                match fixing_directions[..] {
                    [Above, Left] => self.grid[i][j] = AboveLeft,
                    [Above, Right] => self.grid[i][j] = AboveRight,
                    [Below, Left] => self.grid[i][j] = BelowLeft,
                    [Below, Right] => self.grid[i][j] = BelowRight,
                    [Left, Right] => self.grid[i][j] = Horizontal,
                    [Above, Below] => self.grid[i][j] = Vertical,
                    _ => fixed_count -= 1,
                }
            }
        }

        fixed_count
    }

    fn get_directions(&self, i: usize, j: usize) -> (Vec<Direction>, Vec<Direction>) {
        let mut possible_directions = vec![];
        let mut must_directions = vec![];

        if i > 0 && self.grid[i - 1][j].can_go(Below) {
            possible_directions.push(Above);

            if self.grid[i - 1][j].must_go(Below) {
                must_directions.push(Above);
            }
        }

        if i < self.height - 1 && self.grid[i + 1][j].can_go(Above) {
            possible_directions.push(Below);

            if self.grid[i + 1][j].must_go(Above) {
                must_directions.push(Below);
            }
        }

        if j > 0 && self.grid[i][j - 1].can_go(Right) {
            possible_directions.push(Left);

            if self.grid[i][j - 1].must_go(Right) {
                must_directions.push(Left);
            }
        }

        if j < self.width - 1 && self.grid[i][j + 1].can_go(Left) {
            possible_directions.push(Right);

            if self.grid[i][j + 1].must_go(Left) {
                must_directions.push(Right);
            }
        }

        (possible_directions, must_directions)
    }

    fn print(&self) {
        for line in &self.grid {
            let bytes: Vec<u8> = line.iter().map(|l| l.to_byte()).collect();
            let line = std::str::from_utf8(&bytes).unwrap();
            println!("{line}");
        }
    }

    fn new(input: &str) -> Mainboard {
        let grid: Vec<Vec<Tile>> = input
            .trim()
            .lines()
            .map(|l| l.bytes().map(Tile::parse).collect())
            .collect();

        let height = grid.len();
        let width = grid[0].len();

        Mainboard {
            grid,
            height,
            width,
        }
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut mainboard = Mainboard::new(&input);
    while mainboard.fix() != 0 {}

    // mainboard.print();

    println!("{}", mainboard.calculate_print_time());
}
