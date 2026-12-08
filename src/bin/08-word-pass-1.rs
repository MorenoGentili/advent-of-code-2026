use std::{ fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(input: Input) -> Result<String, String> {
    let mut wordpass: Vec<char> = String::from(input.seed).chars().collect();
    let mut pass: usize = 1;
    while wordpass.len() < input.start + input.length {
        for i in (pass-1..pass*2-1).rev() {
            wordpass.push(wordpass[i]);
        }

        pass += 1;
    }

    let password: String = wordpass[input.start-1..input.start-1+input.length].iter().collect::<String>();
    Ok(String::from(password))
}

struct Input {
    seed: String,
    start: usize,
    length: usize
}

fn parse_input(filename: &str) -> Result<Input, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let lines: Vec<&str> = message.lines().collect();
    let seed = String::from(lines[0].split(": ").last().unwrap());
    let start = lines[1].split(": ").last().unwrap().parse::<usize>().unwrap();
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