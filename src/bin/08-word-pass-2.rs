use std::{ fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(input: Input) -> Result<String, String> {
    let wordpass: Vec<char> = String::from(input.seed).chars().collect();
    let seed_length = wordpass.len() as u64;
    let mut password: Vec<char> = vec![];
    for i in 0..input.length {
        let mut offset = input.start + i as u64;
        while offset >= seed_length {
            offset = find_where_character_came_from(offset, seed_length);
        }

        password.push(wordpass[offset as usize]);
    }
    
    // let password: String = wordpass[input.start-1..input.start-1+input.length].iter().collect::<String>();
    Ok(password.iter().collect::<String>())
}

fn find_where_character_came_from(offset: u64, seed_length: u64) -> u64 {
    let mut current_offset = seed_length;
    let mut current_step: u64 = 0;
    while current_offset <= offset {
        current_step += 1;
        current_offset += current_step;
    }
    
    // current_offset -= current_step;
    let relative_offset = current_offset - 1 - offset;
    return current_step - 1 + relative_offset;
}

struct Input {
    seed: String,
    start: u64,
    length: usize
}

fn parse_input(filename: &str) -> Result<Input, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let lines: Vec<&str> = message.lines().collect();
    let seed = String::from(lines[0].split(": ").last().unwrap());
    let start = lines[1].split(": ").last().unwrap().parse::<u64>().unwrap() - 1 + 100_000_000_000_000;
    let length = lines[2].split(": ").last().unwrap().parse::<usize>().unwrap();

    Ok(Input { seed, start, length })
}

fn main() {
    let input = parse_input("08.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}