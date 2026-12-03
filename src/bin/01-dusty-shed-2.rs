use std::{collections::HashMap, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};
use itertools::Itertools;

fn run(ids: Vec<i32>) -> Result<i32, String> {
    let grouped_ids: HashMap<i32, i32> = group_ids(ids);
    let result: i32 = multiply_the_three_least_common_ids(grouped_ids);
    return Ok(result);
}

fn group_ids(ids: Vec<i32>) -> HashMap<i32, i32> {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn multiply_the_three_least_common_ids(counts: HashMap<i32, i32>) -> i32 {
    counts
        .into_iter()
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .map(|t| t.0)
        .take(3)
        .product()
}

fn parse_input(filename: &str) -> Result<Vec<i32>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .lines()
            .map(|line| line.parse::<i32>().unwrap())
            .collect()),
        Err(err) => return Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let ids: Vec<i32> = parse_input("01.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(ids) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}ms", end.sub(start).as_millis());
}
