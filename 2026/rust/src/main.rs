use std::env;

mod days;


fn main() {
    let days = [
        days::day01::solve,
        days::day02::solve
    ];
    if let Some(arg) = env::args().nth(1) {
        println!("Day {}:", arg);
        days[arg.parse::<usize>().unwrap() - 1]();
    } else {
        days.iter().enumerate().for_each(|(day, solution)| {
            println!("Day {}:", day + 1);
            solution();
            println!();
        });
    }
}
