use std::{collections::HashMap, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(program: Vec<char>) -> Result<usize, String> {
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut all_instructions = group_program_instructions(&program, &waypoints);
    let mut current_position: usize = 0;
    let mut distance_traveled: usize = 0;
    for _ in program {
        let mut distance = waypoints.len();
        while all_instructions.get(&current_position).copied().unwrap_or(0) == 0 {
            current_position = match current_position {
                0 => waypoints.len() - 1,
                _ => current_position - 1
            };
            
            distance -= 1;
        }

        let value = all_instructions.get_mut(&current_position).unwrap();
        *value = value.checked_sub(1).unwrap();
        distance_traveled += distance;
    }

    return Ok(distance_traveled);
}

fn group_program_instructions(program: &Vec<char>, waypoints: &Vec<char>) -> HashMap<usize, usize> {
    let mut instructions: HashMap<usize, usize> = HashMap::new();
    for counter in 0..program.len() {
        let current_instruction = program[counter];
        let current_position = waypoints.iter().position(|i| i == &current_instruction).unwrap();
        *instructions.entry(current_position).or_insert(0) += 1;
    }
    instructions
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
