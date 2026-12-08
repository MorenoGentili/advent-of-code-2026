use std::{ collections::HashMap, fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };
use regex::Regex;

fn run(input: Input) -> Result<String, String> {
    let mut map: HashMap<usize, Instruction> = HashMap::new();
    for instruction in input.instructions {
        let name: usize = match instruction {
            Instruction::IsFrom(is_from) => is_from.name,
            Instruction::IsBetween(is_between) => is_between.name,
            Instruction::IsAt(is_at) => is_at.name
        };

        map.insert(name, instruction);
    }

    let shovel_point = get_point(&map, input.shovel_name); 

    Ok(format!("{},{}", shovel_point.x, shovel_point.y))
}

fn get_point(map: &HashMap<usize, Instruction>, name: usize) -> Point {
    let instruction = map.get(&name).unwrap();
    match instruction {
        Instruction::IsAt(is_at) => is_at.point.clone(),
        Instruction::IsFrom(is_from) => {
            let dependency_point = get_point(map, is_from.dependency);
            Point { x: dependency_point.x + is_from.point.x, y: dependency_point.y + is_from.point.y }
        },
        Instruction::IsBetween(is_between) => {
            let dependency1_point = get_point(map, is_between.dependency1);
            let dependency2_point = get_point(map, is_between.dependency2);
            Point { x: (dependency1_point.x + dependency2_point.x) / 2, y: (dependency1_point.y + dependency2_point.y) / 2 }
        }
    }
}



#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct IsAtInstruction {
    name: usize,
    point: Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct IsFromInstruction {
    name: usize,
    point: Point,
    dependency: usize
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct IsBetweenInstruction {
    name: usize,
    dependency1: usize,
    dependency2: usize
}

struct Input {
    shovel_name: usize,
    instructions: Vec<Instruction>
}

enum Instruction {
    IsAt(IsAtInstruction),
    IsFrom(IsFromInstruction),
    IsBetween(IsBetweenInstruction),
}

fn parse_input(filename: &str) -> Result<Input, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let mut instructions: Vec<Instruction> = vec![];
    let is_at = Regex::new(r"(?<name>[A-Z]+) is at (?<x>\d+),(?<y>\d+)").unwrap();
    let is_from = Regex::new(r"(?<name>[A-Z]+) is (?<x>[-+]\d+),(?<y>[-+]\d+) from (?<dependency>[A-Z]+)").unwrap();
    let is_between = Regex::new(r"(?<name>[A-Z]+) is between (?<dependency1>[A-Z]+) and (?<dependency2>[A-Z]+)").unwrap();
    let mut names: HashMap<String, usize> = HashMap::new();
    let mut counter: usize = 0;
    let mut resolve_name = |name: String| -> usize {
        if let Some(&id) = names.get(&name) {
            id
        } else {
            let id = counter;
            counter += 1;
            names.insert(name, id);
            id
        }
    };

    for line in message.lines() {
        if let Some(captures) = is_at.captures(line) {
            instructions.push(Instruction::IsAt(IsAtInstruction {
                name: resolve_name(captures["name"].to_string()),
                point: Point { x: captures["x"].parse::<i32>().unwrap(), y: captures["y"].parse::<i32>().unwrap() } }));
        } else if let Some(captures) = is_from.captures(line) {
            instructions.push(Instruction::IsFrom(IsFromInstruction {
                name: resolve_name(captures["name"].to_string()),
                point: Point { x: captures["x"].parse::<i32>().unwrap(), y: captures["y"].parse::<i32>().unwrap() },
                dependency: resolve_name(captures["dependency"].to_string())
             }));
        } else if let Some(captures) = is_between.captures(line) {
            instructions.push(Instruction::IsBetween(IsBetweenInstruction {
                name: resolve_name(captures["name"].to_string()),
                dependency1: resolve_name(captures["dependency1"].to_string()),
                dependency2: resolve_name(captures["dependency2"].to_string())
            }));
        } else {
            return Err(format!("Line not understood: {}", line));
        }
    }

    Ok(Input {
        shovel_name: resolve_name(String::from("SHOVEL")),
        instructions })
}

fn main() {
    let input = parse_input("07.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}