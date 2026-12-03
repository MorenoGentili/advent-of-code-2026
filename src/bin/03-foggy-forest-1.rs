use std::{fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(map: Vec<Vec<char>>) -> Result<usize, String> {
    let tree = '#';
    let mut squares: usize = 0;
    for x in 0..map.len() {
        for y in 0..map[x].len() {
            if map[x][y] != tree {
                continue;
            }

            for y1 in y+1..map[x].len() {
                if map[x][y1] != tree {
                    continue;
                }

                let side = y1 - y;
                if x + side < map.len() && map[x + side][y] == tree && map[x + side][y1] == tree {
                    squares += 1;
                }
            }
        }
    }
    
    return Ok(squares);
}


fn parse_input(filename: &str) -> Result<Vec<Vec<char>>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .lines()
            .map(|l| l.chars().collect())
            .collect()),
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
