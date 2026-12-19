enum Instruction {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Copy, Clone)]
enum Condition {
    Greater(i64),
    Less(i64),
}

struct Expression {
    instruction: Instruction,
    condition: Option<Condition>,
}

impl Expression {
    fn run(&self, acc: i64) -> i64 {
        if let Some(condition) = self.condition {
            let condition_checks = match condition {
                Condition::Greater(x) => acc > x,
                Condition::Less(x) => acc < x,
            };

            if !condition_checks {
                return acc;
            }
        }

        match self.instruction {
            Instruction::Add(x) => x + acc,
            Instruction::SubtractFrom(x) => x - acc,
        }
    }

    fn parse(input: &str) -> Expression {
        let tokens: Vec<&str> = input.split_whitespace().collect();

        let ["acc", "=", right_part @ ..] = tokens.as_slice() else {
            panic!("'{input}' is not a valid expression");
        };

        let (instruction, condition) = right_part.split_at(3);

        let instruction = match instruction {
            ["acc", "+", x] => Instruction::Add(str_to_i64(x)),
            [x, "-", "acc"] => Instruction::SubtractFrom(str_to_i64(x)),
            _ => panic!("'{input}' is not a valid expression"),
        };

        let condition = match condition {
            ["if", "acc", "<", x] => Some(Condition::Less(str_to_i64(x))),
            ["if", "acc", ">", x] => Some(Condition::Greater(str_to_i64(x))),
            _ => None,
        };

        Expression {
            instruction,
            condition,
        }
    }
}

fn str_to_i64(s: &str) -> i64 {
    s.parse().unwrap()
}

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let program = input.trim().lines().map(Expression::parse);

    let part1 = program.fold(2026, |acc, next_expr| next_expr.run(acc));
    println!("{part1}");
}
