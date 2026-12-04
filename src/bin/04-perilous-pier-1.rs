use std::{fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(barcodes: Vec<Barcode>) -> Result<usize, String> {
    let mut instructions = 0;
    for barcode in barcodes {
        match calculate_instruction_size_by_trying_all(&barcode.colors) {
            0 => return Err(format!("Barcode {} had 0 instructions", barcode.text)),
            size => instructions += size
        }
    }

    return Ok(instructions);
}

fn calculate_instruction_size_by_trying_all(colors: &Vec<Color>) -> usize {
    for size in 1..=colors.len() {
        let pattern_template: &[Color] = &colors[0..size];
        if can_fit_pattern(colors, pattern_template) {
            return size;
        }
    }
    0
}

fn can_fit_pattern(colors: &Vec<Color>, pattern_template: &[Color]) -> bool {
    let mut pattern: Vec<Color> = pattern_template.iter().map(|f| f.clone()).collect();
    for n in (0..colors.len()).step_by(pattern.len()) {
        let slice: &[Color] = &colors[n..(n+pattern.len()).min(colors.len())];
        if !starts_with(&mut pattern, slice) {
            return false;
        }
    }
    true
}

fn starts_with(pattern: &mut [Color], slice: &[Color]) -> bool {
    for (p, s) in pattern.iter_mut().zip(slice.iter()) {
        if *p == Color::Missing {
            *p = *s;
        } else if p != s && *s != Color::Missing {
            return false;
        }
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Missing
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Barcode
{
    text: String,
    colors: Vec<Color>
}

fn parse_input(filename: &str) -> Result<Vec<Barcode>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .lines()
            .map(|l| {
                let colors: Vec<Color> = l
                    .chars()
                    .map(|c| match c {
                        'r' => Color::Red,
                        'o' => Color::Orange,
                        'y' => Color::Yellow,
                        'g' => Color::Green,
                        'b' => Color::Blue,
                        'v' => Color::Violet,
                        _ => Color::Missing,
                    })
                    .collect();
                Barcode { text: String::from(l), colors }
            })
            .collect()),
        Err(err) => Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let input: Vec<Barcode> = parse_input("04.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
