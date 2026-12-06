use std::{collections::HashSet, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(buttons: Vec<Button>) -> Result<usize, String> {
    let mut unique_numbers:HashSet<usize> = HashSet::new();
    let max_presses: usize = 3;

    for len in 0..=max_presses {
        for n in 0..=buttons.len().pow(len as u32) {
            let selected_buttons = select_buttons(&buttons, n, len);
            let subtotal = press_buttons(&selected_buttons);
            unique_numbers.insert(subtotal);
        }
    }

    let total = unique_numbers.iter().sum();
    Ok(total)
}

fn select_buttons(buttons: &[Button], mut n: usize, len: usize) -> Vec<Button> {
    let mut selected = Vec::with_capacity(len);
    let base = buttons.len();

    for _ in 0..len {
        let digit = n % base;
        selected.push(buttons[digit].clone());
        n /= base;
    }

    selected
}

fn press_buttons(buttons: &[Button]) -> usize {
    let mut subtotal: usize = 0;
    for button in buttons {
        subtotal = match button.operator {
            Operator::Append => (subtotal * 10) + button.operand1.unwrap(),
            Operator::Backspace => subtotal / 10,
            Operator::Divide => subtotal / button.operand1.unwrap(),
            Operator::Multiply => subtotal * button.operand1.unwrap(),
            Operator::Octal => format!("{subtotal:o}").parse().unwrap(),
            Operator::Replace => subtotal.to_string().replace(&button.operand1.unwrap().to_string(), &button.operand2.unwrap().to_string()).parse::<usize>().unwrap()
        }
    }

    subtotal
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Button
{
    operator: Operator,
    operand1: Option<usize>,
    operand2: Option<usize>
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
