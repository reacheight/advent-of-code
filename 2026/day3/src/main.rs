fn main() -> std::io::Result<()> {
    let input = std::fs::read_to_string("input.txt")?;
    let grid: Vec<Vec<char>> = input.trim().lines().map(|l| l.chars().collect()).collect();

    let height = grid.len() as i32;
    let width = grid[0].len() as i32;

    let to_grid_coordnates = |h: i32, w: i32| -> Option<(usize, usize)> {
        if h >= height || w >= width {
            return None;
        }

        let h = usize::try_from(h).ok()?;
        let w = usize::try_from(w).ok()?;

        Some((h, w))
    };

    let is_in_grid_and_tree = |h: i32, w: i32| -> bool {
        match to_grid_coordnates(h, w) {
            None => false,
            Some((h, w)) => grid[h][w] == '#',
        }
    };

    let mut straight_square_count = 0;

    for i in 0..(height - 1) {
        for j in 0..(width - 1) {
            if is_in_grid_and_tree(i, j) {
                let shortest = (height - i).min(width - j) - 1;
                for k in (j + 1)..(j + shortest + 1) {
                    if is_in_grid_and_tree(i, k) {
                        let side = k - j;
                        if is_in_grid_and_tree(i + side, j)
                            && is_in_grid_and_tree(i + side, j + side)
                        {
                            straight_square_count += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{}", straight_square_count);

    let mut rotated_square_count = 0;

    for i in 0..(height - 1) {
        for j in 0..(width - 1) {
            if is_in_grid_and_tree(i, j) {
                for l in i..height {
                    for k in (j + 1)..width {
                        if is_in_grid_and_tree(l, k) {
                            let a = k - j;
                            let b = l - i;

                            if is_in_grid_and_tree(l + a, k - b)
                                && is_in_grid_and_tree(l + a - b, k - b - a)
                            {
                                rotated_square_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("{}", rotated_square_count);

    Ok(())
}
