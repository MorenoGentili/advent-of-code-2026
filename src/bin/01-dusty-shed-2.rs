use std::{collections::HashMap, fs};

use itertools::Itertools;

fn main() {
    match run() {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }
}

fn run() -> Result<String, String> {
    let ids = parse_input("01.txt")?;
    let grouped_ids = group_ids(ids);
    let result: i32 = multiply_the_three_least_common_ids(grouped_ids);
    return Ok(format!("{}", result));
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
