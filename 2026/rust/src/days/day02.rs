use std::collections::HashMap;

fn read_input() -> Vec<char> {
    std::fs::read_to_string("input/day02")
        .unwrap()
        .trim()
        .chars()
        .collect()
}

fn order_colors(mut colors: Vec<char>) -> Vec<char> {
    let order = HashMap::from([('r', 0), ('v', 1), ('b', 2), ('g', 3), ('o', 4), ('y', 5)]);
    colors.sort_by_key(|&c| order[&c]);
    colors
}

fn steps_to_next(next_position: i32, current: i32) -> i32 {
    (next_position - current + 5) % 6 + 1
}

fn total_steps(colors: Vec<char>) -> i32 {
    let waypoints = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut current = 0;
    colors
        .iter()
        .map(|next| {
            let moved = steps_to_next(waypoints[next], current);
            current = waypoints[next];
            moved
        })
        .sum()
}

pub fn solve() {
    println!("Part 1: {}", total_steps(read_input()));
    println!("Part 2: {}", total_steps(order_colors(read_input())));
}
