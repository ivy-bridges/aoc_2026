

fn get_distance(from: i32, to: i32) -> i32 {
    if to > from { // if it's stepping forward through the sequence, it's simple
        to - from
    } else { // otherwise the sequence ends and it goes to the next loop
        (to + 6) - from
    }
    // there should be a succinct way to phrase this with % though :/
}

// converts color to position in [0,5] mod 6
fn to_mod(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _   => panic!("Invalid character in string")
    }
}

pub fn solve(input: &str) -> [String; 2] {


    // folding function that carries along tuple of (distance, current) in accumulator
    let take_step: fn((i32, i32), char) -> (i32, i32) = 
    |(distance, current), next|
     (distance+get_distance(current,to_mod(next)), to_mod(next));
    // this is unreadable
    // but i like setting up for a fold

    let naive_distance = input
        .chars()
        .fold((0,0), take_step )
        .0;// accumulator tracks distance and current color; we only need the first

    // best way to travel furthest is to sort, so you get all the 6-steps and then a 5
    let mut optimized_path: Vec<char> = input.chars().collect();
    // GOSH mutation is weird to just Do
    // to start with r and then work backwards, we just shift and reverse
    // this is the worst line i've ever written
    optimized_path.sort_by(|a, b| ((to_mod(*a)+5)%6).cmp(&((to_mod(*b)+5)%6)));
    optimized_path.reverse();

   // println!("{optimized_path:?}");

    let optimized_distance = optimized_path
        .into_iter()
        .fold((0,0), take_step)
        .0;



    [naive_distance.to_string(), optimized_distance.to_string()]
}

