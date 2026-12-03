use std::env;
use std::fs;

mod day1;
mod day2;

fn main() {
    let args: Vec<String> = env::args().collect();


    let day: usize = match args[1].parse() {
        Ok(num) => num,
        Err(_) => panic!("Please enter a valid day.")
    };
    let is_test: bool = match args[2].as_str() {
        "test" => true,
        "solve" => false,
        _ => panic!("Please indicate whether to /test/ or /solve/!"),
    };

    // solvers are functions that take input and return pair of outputs
    type Solver = fn(&str) -> [String; 2];
    let solvers: Vec<Solver>
        = vec![day1::solve,
               day2::solve];

    // grab relevant puzzle input
    let input_path = format!("input/day{day}_{}.txt", if is_test {"example"} else {"input"});
    let contents = fs::read_to_string(input_path)
        .expect("Something went wrong with reading the input!");

    // run relevant solver
    let solutions: [String; 2] = solvers[day-1](&contents);

    // and output
    println!("Printing the solutions for Day {day}...");
    println!("Part 1: {}", solutions[0]);
    println!("Part 2: {}", solutions[1]);
}