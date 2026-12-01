use std::collections::HashMap;

fn solve_part_one() -> i32 {
    let mut occurences: HashMap<&str, i32> = HashMap::new();
    let input = std::fs::read_to_string("input/day01").unwrap();
    input
        .split("\n")
        .filter(|line| !line.is_empty())
        .for_each(|line| {
            *occurences.entry(line).or_default() += 1;
        });
    let mut occurences_list: Vec<(&str, i32)> = occurences.into_iter().collect();
    occurences_list.sort_unstable_by(|a,b| b.1.cmp(&a.1));
    occurences_list[0].0.parse::<i32>().unwrap() * occurences_list[1].0.parse::<i32>().unwrap() * occurences_list[2].0.parse::<i32>().unwrap()
}

fn solve_part_two() -> i32 {
    let mut occurences: HashMap<&str, i32> = HashMap::new();
    let input = std::fs::read_to_string("input/day01").unwrap();
    input
        .split("\n")
        .filter(|line| !line.is_empty())
        .for_each(|line| {
            *occurences.entry(line).or_default() += 1;
        });
    let mut occurences_list: Vec<(&str, i32)> = occurences.into_iter().collect();
    occurences_list.sort_unstable_by(|a,b| a.1.cmp(&b.1));
    occurences_list[0].0.parse::<i32>().unwrap() * occurences_list[1].0.parse::<i32>().unwrap() * occurences_list[2].0.parse::<i32>().unwrap()
}

pub fn solve() {
    println!("Part 1: {}", solve_part_one());
    println!("Part 2: {}", solve_part_two());
}
