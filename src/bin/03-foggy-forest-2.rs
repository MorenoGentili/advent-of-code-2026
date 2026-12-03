use std::{
    fs,
    ops::Sub,
    time::{SystemTime, UNIX_EPOCH},
};

fn run(map: Vec<Vec<char>>) -> Result<usize, String> {
    let tree = '#';
    let mut squares: usize = 0;
    let height = map.len();
    let width = map[0].len();

    for y1 in 0..height {
        for x1 in 0..width {
            if map[y1][x1] != tree {
                continue;
            }

            let max_side_x = width - x1 - 1;
            let max_side_y = height - y1 - 1;

            for y2 in y1..=y1+max_side_y {
                for x2 in x1+1..=x1+max_side_x {
                    if map[y2][x2] != tree {
                        continue;
                    }

                    let delta_y = y2 - y1;
                    let delta_x = x2 - x1;

                    if y2 + delta_x >= height || delta_y > x2 || map[y2 + delta_x][x2 - delta_y] != tree {
                        continue;
                    }

                    if y1 + delta_x >= height || delta_y > x1 || map[y1 + delta_x][x1 - delta_y] != tree {
                        continue;
                    }

                    squares += 1;
                }
            }
        }
    }

    return Ok(squares);
}

fn parse_input(filename: &str) -> Result<Vec<Vec<char>>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message.lines().map(|l| l.chars().collect()).collect()),
        Err(err) => return Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let input: Vec<Vec<char>> = parse_input("03.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
