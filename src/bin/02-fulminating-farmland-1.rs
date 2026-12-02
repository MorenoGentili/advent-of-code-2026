use std::{fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(program: Vec<char>) -> Result<usize, String> {
    let waypoint: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_position: usize = 0;
    let mut distance_traveled: usize = 0;
    for instruction in program {
        loop {
            current_position = (current_position + 1) % waypoint.len();
            distance_traveled += 1;
            if waypoint[current_position] == instruction {
                break;
            }
        }
    }
    
    return Ok(distance_traveled);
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
