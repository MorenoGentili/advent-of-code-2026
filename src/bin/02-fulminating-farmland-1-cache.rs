use std::{cmp::Ordering, collections::HashMap, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(program: Vec<char>) -> Result<usize, String> {
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let distances = build_distance_cache(waypoints);

    let mut distance_traveled = 0;
    let mut current_position = 'r';
    for counter in 0..program.len() {
        let next_destination = program[counter];
        distance_traveled += distances.get(&(current_position, next_destination)).unwrap();
        current_position = next_destination;
    }
    
    return Ok(distance_traveled);
}

fn build_distance_cache(waypoints: Vec<char>) -> HashMap<(char, char), usize> {
    let mut distances: HashMap<(char, char), usize> = HashMap::new();
    let length = waypoints.len();
    for x in 0..length {
        for y in 0..length {
            let distance = calculate_distance(x, y, length);
            distances.insert((waypoints[x], waypoints[y]), distance);
        }
    }
    distances
}

fn calculate_distance(from: usize, to: usize, length: usize) -> usize {
    match from.cmp(&to) {
        Ordering::Less => to - from,
        Ordering::Greater => to + length - from,
        Ordering::Equal => length,
    }
}


fn parse_input(filename: &str) -> Result<Vec<char>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .lines()
            .next()
            .unwrap()
            .chars()
            .collect()),
        Err(err) => return Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let input: Vec<char> = parse_input("02.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
