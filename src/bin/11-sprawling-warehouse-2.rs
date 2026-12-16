use std::{
    collections::{HashSet, VecDeque}, fs, hash::Hash, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH},
};

use regex::Regex;

fn run(instructions: Vec<Instruction>) -> Result<usize, String> {
    let mut candidate_location_ids: HashSet<i64> = HashSet::new();
    let mut cache: HashSet<(i64, usize)> = HashSet::new();
    let mut queue: VecDeque<Position> = VecDeque::new();
    queue.push_back(Position { acc: 2026, index: instructions.len() });
    while queue.len() > 0 {
        let position = queue.pop_front().unwrap();
        if position.index == 0 {
            candidate_location_ids.insert(position.acc);
        } else {
            let next_index = position.index - 1;
            let instruction = &instructions[next_index];
            match instruction {
                Instruction::Add(add) => {
                    let next_acc = position.acc - add.value;
                    if verify(next_acc, &add.condition) && cache.insert((next_acc, next_index)) {
                        queue.push_back(Position { acc: next_acc, index: next_index });
                    }

                    if add.condition.is_some() && !verify(position.acc, &add.condition) && cache.insert((position.acc, next_index)) {
                        queue.push_back(Position { acc: position.acc, index: next_index });
                    }
                },
                Instruction::Sub(sub) => {
                    let next_acc = sub.value - position.acc;
                    if verify(next_acc, &sub.condition) && cache.insert((next_acc, next_index)) {
                        queue.push_back(Position { acc: next_acc, index: next_index });
                    }

                    if sub.condition.is_some() && !verify(position.acc, &sub.condition) && cache.insert((position.acc, next_index)) {
                        queue.push_back(Position { acc: position.acc, index: next_index });
                    }
                }
            }
        }
    }

    Ok(candidate_location_ids.len())
}

fn verify(acc: i64, optional_condition: &Option<Condition>) -> bool {
    if let Some(condition) = optional_condition {
        match condition.operator {
            Operator::GreaterThan => acc > condition.value,
            Operator::LessThan => acc < condition.value,
        }
    } else {
        true
    }
}

enum Instruction {
    Add(Arguments),
    Sub(Arguments),
}

struct Position {
    acc: i64,
    index: usize
}

struct Arguments {
    value: i64,
    condition: Option<Condition>,
}

struct Condition {
    operator: Operator,
    value: i64,
}

enum Operator {
    GreaterThan,
    LessThan,
}

fn parse_input(filename: &str) -> Result<Vec<Instruction>, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let mut instructions: Vec<Instruction> = vec![];
    let add = Regex::new(r"acc = acc \+ (?<value>[-0-9]+)( if acc (?<condition_operator>[><]) (?<condition_value>[-0-9]+))?").unwrap();
    let sub = Regex::new(r"acc = (?<value>[-0-9]+) - acc( if acc (?<condition_operator>[><]) (?<condition_value>[-0-9]+))?").unwrap();

    let message =
        fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    for line in message.lines() {
        if let Some(captures) = add.captures(line) {
            instructions.push(Instruction::Add(get_arguments(captures)));
        } else if let Some(captures) = sub.captures(line) {
            instructions.push(Instruction::Sub(get_arguments(captures)));
        } else {
            return Err(format!("Line not understood: {}", line));
        }
    }

    Ok(instructions)
}

fn get_arguments(captures: regex::Captures<'_>) -> Arguments {
    let value = captures["value"].to_string().parse::<i64>().unwrap();
    if let (Some(condition_operator), Some(condition_value)) = (
        captures.name("condition_operator"),
        captures.name("condition_value"),
    ) {
        let condition = Condition {
            operator: match condition_operator.as_str() {
                ">" => Operator::GreaterThan,
                "<" => Operator::LessThan,
                _ => panic!("Operator not understood"),
            },
            value: condition_value.as_str().parse::<i64>().unwrap(),
        };

        Arguments {
            value,
            condition: Some(condition),
        }
    } else {
        Arguments {
            value,
            condition: None,
        }
    }
}

fn main() {
    let input = parse_input("11.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
