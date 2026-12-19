fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let mut values = input.lines().map(|l| l.split_once(": ").unwrap().1);

    let seed = values.next().unwrap();
    let start = values.next().unwrap().parse::<usize>().unwrap();
    let length = values.next().unwrap().parse::<usize>().unwrap();

    let mut extended: Vec<u8> = seed.bytes().collect();
    let mut n = 1;

    while extended.len() < start + length - 1 {
        let start = n - 1;
        let end = n + n - 1;

        for i in (start..end).rev() {
            extended.push(extended[i]);
        }

        n += 1;
    }

    let password = &extended[(start - 1)..(start + length - 1)];
    let password = std::str::from_utf8(password).unwrap();
    println!("{password}");
}
