use std::env;
use std::fs;
use std::collections::HashMap;

fn main() {
    let args: Vec<String> = env::args().collect();

    let file_path = &args[1];

    println!("Attempting to read {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Something went wrong with reading");

    // we count occurrences of each ID with a hashmap. hashmaps are so cool.
    let id_list: Vec<i32> = parse_ids(&contents);
    let mut id_count: HashMap<i32,i32> = HashMap::new(); 

    // create entry if none exists, else increment
    for id in id_list {
        let count = id_count.entry(id).or_insert(0);
        *count += 1;
    }
    // i understand what the entry [api for dealing with stuff shaped like this] does
    // and the or_insert 
    // i believe that or_insert returns a mutable reference
    // and the * is de?referencing to get at "the thing it points at"
    // and then we modify /that/ with the += 1
    for(id, count) in id_count.iter() {
        println!("ID {id} has count {count}!");
    }

    // idea: grab the counts and get the top 3 (somehow)
    // filter id_count to "ids with counts above minimum of top 3"
    // then grab the ids and multiply
    // looking at values to get filtering function to modify table to look at keys seems fine


    let mut counts: Vec<&i32> = id_count.values().collect();
    counts.sort();
    // for part 1, we need the top 3; for part 2, we need the bottom 3
    // we do this by grabbing the maximum allowable / minimum allowable count
    let max_count = counts[2];
    counts.reverse();
    let min_count = counts[2];

    // cloning this because the min_count value depends on an immutable reference
    // and having a reference out disallows grabbing a mutable reference
    let mut top_ids = id_count.clone();
    top_ids.retain(|_k, &mut v| v >= *min_count);

    let mut bot_ids = id_count.clone();
    bot_ids.retain(|_k, &mut v| v <= *max_count);

    for(id, count) in top_ids.iter() {
        println!("One of the top 3, {id}, has count {count}!")
    };

    let solution_1: i32 = top_ids.keys().product();
    let solution_2: i32 = bot_ids.keys().product();
    println!("The answer to part 1 is {solution_1}!");
    println!("The answer to part 2 is {solution_2}!")

    

}

// i believe we don't need to set a lifetime because ints are primitive? question mark?
fn parse_ids(input : &str) -> Vec<i32> {
    input
        .lines()
        .filter_map(|line| line.parse::<i32>().ok())
        .collect()
}