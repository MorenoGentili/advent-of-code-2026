use core::fmt;
use std::{collections::{HashSet, VecDeque}, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(buttons: Vec<Button>) -> Result<usize, String> {
    let max_displayable_value = 9999;
    let mut unique_numbers:HashSet<usize> = HashSet::new();
    unique_numbers.insert(0);

    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(0);

    while queue.len() > 0 {
        let value = queue.pop_front().unwrap();
        for i in 0..buttons.len() {
            let new_value = press_button(&buttons[i], value);
            if new_value <= max_displayable_value && unique_numbers.insert(new_value) {
                queue.push_back(new_value);
            }
        }
    }

    let total = unique_numbers.iter().sum();
    Ok(total)
}

fn press_button(button: &Button, value: usize) -> usize {
    match button.operator {
        Operator::Append => (value * 10) + button.operand1.unwrap(),
        Operator::Backspace => value / 10,
        Operator::Divide => value / button.operand1.unwrap(),
        Operator::Multiply => value * button.operand1.unwrap(),
        Operator::Octal => format!("{value:o}").parse().unwrap(),
        Operator::Replace => value.to_string().replace(&button.operand1.unwrap().to_string(), &button.operand2.unwrap().to_string()).parse::<usize>().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operator {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            Operator::Append => "Append",
            Operator::Multiply => "Multiply",
            Operator::Divide => "Divide",
            Operator::Replace => "Replace",
            Operator::Octal => "Octal",
            Operator::Backspace => "Backspace",
        };
        write!(f, "{symbol}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Button
{
    operator: Operator,
    operand1: Option<usize>,
    operand2: Option<usize>
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.operand1, self.operand2) {
            (Some(a), Some(b)) => write!(f, "{} {a} {b}", self.operator),
            (Some(a), None) => write!(f, "{} {a}", self.operator),
            (None, Some(b)) => write!(f, "{} {b}", self.operator),
            (None, None) => write!(f, "{}", self.operator),
        }
    }
}

fn parse_input(filename: &str) -> Result<Vec<Button>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .split(' ')
            .map(|button| {
                let operation = button.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
                let chars: Vec<char> = operation.chars().collect();
                let result = match (operation.len(), chars[0]) {
                    (1, c) => Ok(Button { operator: Operator::Append, operand1: Some(c.to_string().parse::<usize>().unwrap()), operand2: None }),
                    (2, '*') => Ok(Button { operator: Operator::Multiply, operand1: Some(chars[1].to_string().parse::<usize>().unwrap()), operand2: None }),
                    (2, '/') => Ok(Button { operator: Operator::Divide, operand1: Some(usize::try_from(chars[1].to_string().parse::<usize>().unwrap()).unwrap()), operand2: None }),
                    (3, 'o') => Ok(Button { operator: Operator::Octal, operand1: None, operand2: None }),
                    (4, 'b') => Ok(Button { operator: Operator::Backspace, operand1: None, operand2: None }),
                    (4, _) => Ok(Button { operator: Operator::Replace, operand1: Some(usize::try_from(chars[0].to_string().parse::<usize>().unwrap()).unwrap()), operand2: Some(usize::try_from(chars[3].to_string().parse::<usize>().unwrap()).unwrap()) }),
                    _ => Err(format!("Could not recognize operation {}", operation))
                };
                result.unwrap()
            }).collect()),
        Err(err) => Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let input: Vec<Button> = parse_input("05.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
