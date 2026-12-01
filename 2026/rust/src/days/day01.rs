use std::collections::HashMap;

fn read_input() -> Vec<i32> {
    std::fs::read_to_string("input/day01")
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}

fn sort_by_occurence(input: Vec<i32>) -> Vec<i32> {
    let mut occurences: HashMap<i32, i32> = HashMap::new();
    for n in input {
        *occurences.entry(n).or_default() += 1;
    }
    let mut occurence_list: Vec<(i32, i32)> = occurences.into_iter().collect();
    occurence_list.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    occurence_list.into_iter().map(|(n, _)| n).collect()
}

fn solve_part_one(ids: &[i32]) -> i32 {
    ids.iter().take(3).product()
}

fn solve_part_two(ids: &[i32]) -> i32 {
    ids.iter().rev().take(3).product()
}

pub fn solve() {
    let ids = sort_by_occurence(read_input());
    println!("Part 1: {}", solve_part_one(&ids));
    println!("Part 2: {}", solve_part_two(&ids));
}
