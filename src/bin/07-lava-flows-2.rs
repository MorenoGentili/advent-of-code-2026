use std::{ collections::HashMap, fs, hash::Hash, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };
use regex::Regex;
use z3::{ ast::Real, SatResult, Solver, };

fn run(input: Input) -> Result<String, String> {
    let solver = Solver::new();
    let mut parameters: HashMap<usize, (Real, Real)> = HashMap::new();
    for instruction in input.instructions {
        match instruction {
            Instruction::IsAt(is_at) => {
                let (nx, ny) = get_parameters(&mut parameters, is_at.name);
                solver.assert(nx.eq(Real::from_rational(is_at.point.x as i64, 1)));
                solver.assert(ny.eq(Real::from_rational(is_at.point.y as i64, 1)));
            },
            Instruction::IsBetween(is_between) => {
                let (nx, ny) = get_parameters(&mut parameters, is_between.name);
                let (d1x, d1y) = get_parameters(&mut parameters, is_between.dependency1);
                let (d2x, d2y) = get_parameters(&mut parameters, is_between.dependency2);
                solver.assert((d2x + d1x).div(Real::from_rational(2, 1)).eq(nx));
                solver.assert((d2y + d1y).div(Real::from_rational(2, 1)).eq(ny));
            },
            Instruction::IsFrom(is_from) => {
                let (nx, ny) = get_parameters(&mut parameters, is_from.name);
                let (dx, dy) = get_parameters(&mut parameters, is_from.dependency);
                solver.assert((nx - dx).eq(Real::from_rational(is_from.point.x as i64, 1)));
                solver.assert((ny - dy).eq(Real::from_rational(is_from.point.y as i64, 1)));
            }
        }
    }

    let (nx, ny) = get_parameters(&mut parameters, input.x_name);
    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();

            let x = model.eval(&nx, true).unwrap();
            let y = model.eval(&ny, true).unwrap();

            return Ok(format!("{},{}", x.approx(0), y.approx(0)));
        }
        SatResult::Unsat => {
            return Err(String::from("Error: unsat"));
        }
        SatResult::Unknown => {
            return Err(String::from("Error: unknown"));
        }
    }
}

fn get_parameters(parameters: &mut HashMap<usize, (Real, Real)>, name: usize) -> (Real, Real) {
    let p = parameters.entry(name).or_insert_with(|| {
        let px = Real::new_const(format!("p_{}_x", name));
        let py = Real::new_const(format!("p_{}_y", name));
        (px, py)
    });

    (p.0.clone(), p.1.clone())
}

fn get_instruction_name(instruction: &Instruction) -> usize {
    let name: usize = match *instruction {
        Instruction::IsFrom(is_from) => is_from.name,
        Instruction::IsBetween(is_between) => is_between.name,
        Instruction::IsAt(is_at) => is_at.name
    };
    name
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
    x_name: usize,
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
    let is_at = Regex::new(r"^(?<name>[A-Z]+) is at (?<x>\d+),(?<y>\d+)$").unwrap();
    let is_from = Regex::new(r"^(?<name>[A-Z]+) is (?<x>[-+]\d+),(?<y>[-+]\d+) from (?<dependency>[A-Z]+)$").unwrap();
    let is_between = Regex::new(r"^(?<name>[A-Z]+) is between (?<dependency1>[A-Z]+) and (?<dependency2>[A-Z]+)$").unwrap();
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
        x_name: resolve_name(String::from("X")),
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