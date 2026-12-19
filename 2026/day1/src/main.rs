use itertools::Itertools;

#[derive(Copy, Clone)]
struct Item {
    value: usize,
    key: i32,
}

impl Item {
    fn with_min(key: i32) -> Self {
        Item {
            value: usize::MIN,
            key,
        }
    }

    fn with_max(key: i32) -> Self {
        Item {
            value: usize::MAX,
            key,
        }
    }
}

fn main() -> std::io::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let counts = input.lines().flat_map(|s| s.parse::<i32>()).counts();

    let mut max_top = [Item::with_min(0); 3];
    let mut min_top = [Item::with_max(0); 3];

    for (key, value) in counts {
        if value > max_top[0].value {
            max_top[2] = max_top[1];
            max_top[1] = max_top[0];
            max_top[0] = Item { value, key };
        } else if value > max_top[1].value {
            max_top[2] = max_top[1];
            max_top[1] = Item { value, key };
        } else if value > max_top[2].value {
            max_top[2] = Item { value, key };
        }

        if value < min_top[0].value {
            min_top[2] = min_top[1];
            min_top[1] = min_top[0];
            min_top[0] = Item { value, key };
        } else if value < min_top[1].value {
            min_top[2] = min_top[1];
            min_top[1] = Item { value, key };
        } else if value < min_top[2].value {
            min_top[2] = Item { value, key };
        }
    }

    let max_result = max_top[0].key * max_top[1].key * max_top[2].key;
    println!("max result: {}", max_result);

    let min_result = min_top[0].key * min_top[1].key * min_top[2].key;
    println!("min result: {}", min_result);

    Ok(())
}
