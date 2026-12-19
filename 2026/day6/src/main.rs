use std::collections::{HashMap, HashSet};

const MAX_ELEMENT: usize = 2026;
const SIZE: usize = 1681;

enum ElemType {
    Angle,
    Border,
    Inside,
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("where's the input?");
    let manual = input.lines().map(parse_line);

    let mut graph = [[false; MAX_ELEMENT + 1]; MAX_ELEMENT + 1];
    let mut connections: HashMap<usize, HashSet<usize>> = HashMap::new();

    for (node, adjs) in manual {
        if !connections.contains_key(&node) {
            connections.insert(node, HashSet::new());
        }

        for adj in adjs {
            connections.get_mut(&node).unwrap().insert(adj);

            graph[node][adj] = true;
            graph[adj][node] = true;
        }
    }

    let mut grid = [[usize::MIN; SIZE]; SIZE];

    let angle = (1..MAX_ELEMENT + 1).find(|e| is_angle(*e, &graph)).unwrap();

    grid[0][0] = angle;

    let mut queue = vec![(0, 0)];
    let mut visited: HashSet<usize> = HashSet::new();

    while let Some((i, j)) = queue.pop() {
        let elem = grid[i][j];
        if visited.contains(&elem) {
            continue;
        }

        let adjs = connections.get(&elem).unwrap();

        if i == 0 && j == 0 {
            let mut adjs_iter = adjs.iter();
            grid[0][1] = *adjs_iter.next().unwrap();
            grid[1][0] = *adjs_iter.next().unwrap();
        } else if i == 0 {
            let diag_elem = grid[i + 1][j - 1];
            let diag_adj = connections.get(&diag_elem).unwrap();

            let common = adjs.intersection(diag_adj);
            let new_inside = common.filter(|e| !visited.contains(e)).next().unwrap();

            grid[i + 1][j] = *new_inside;

            let new_border = adjs
                .iter()
                .find(|&e| *e != *new_inside && *e != grid[i][j - 1])
                .unwrap();

            grid[i][j + 1] = *new_border;
        }

        visited.insert(grid[i][j]);
    }
}

fn is_angle(elem: usize, graph: &[[bool; 2027]; 2027]) -> bool {
    graph[elem].iter().filter(|&e| *e).count() == 2
}

fn is_border(elem: usize, graph: &[&[bool]]) -> bool {
    graph[elem].iter().filter(|&e| *e).count() == 3
}

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (left, right) = line.split_once('-').unwrap();
    (
        left.parse().unwrap(),
        right.split(',').map(|s| s.parse().unwrap()).collect(),
    )
}
