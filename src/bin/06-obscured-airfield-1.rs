use std::{collections::{HashMap, HashSet, VecDeque}, fs, hash::Hash, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(connections: Vec<Connection>) -> Result<usize, String> {
    let corners: Vec<usize> = get_corners(&connections);
    let per_node_connections: HashMap<usize, Vec<usize>> = get_next_nodes(&connections);
    let light_in_the_middle  = 0;
    let mut all_distances: HashMap<usize, Vec<usize>> = HashMap::new();
    for corner in corners {
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        let mut distances: HashMap<usize, usize> = HashMap::new();
        queue.push_back((corner, 0));
        distances.insert(corner, 0);
        while queue.len() > 0 {
            let light = queue.pop_front().unwrap();
            let next_nodes = per_node_connections.get(&light.0).unwrap();
            for next_node in next_nodes {
                let entry = distances.get(next_node);
                if entry.is_none() {
                    distances.insert(next_node.clone(), light.1 + 1);
                    queue.push_back((next_node.clone(), light.1 + 1));
                }
            }
        }

        for distance in distances {
            all_distances.entry(distance.0).or_default().push(distance.1);
        }
    }

    let light_in_the_middle = all_distances
        .iter()
        .filter(|d| d.1[0] == d.1[1] && d.1[1] == d.1[2] && d.1[2] == d.1[3])
        .map(|d| d.0)
        .next()
        .unwrap();

    Ok(light_in_the_middle.clone())
}

fn get_next_nodes(connections: &[Connection]) -> HashMap<usize, Vec<usize>> {
    let mut next_nodes: HashMap<usize, Vec<usize>> = HashMap::new();

    for connection in connections {
        add_node(&mut next_nodes, connection.light1, connection.light2);
        add_node(&mut next_nodes, connection.light2, connection.light1);
    }

    next_nodes
}

fn add_node(next_nodes: &mut HashMap<usize, Vec<usize>>, light1: usize, light2: usize) {
    next_nodes.entry(light1).or_default().push(light2);
}

fn get_corners(connections: &[Connection]) -> Vec<usize> {
    let mut lights: HashMap<usize, usize> = HashMap::new();
    for connection in connections {
        *lights.entry(connection.light1).or_insert(0) += 1;
        *lights.entry(connection.light2).or_insert(0) += 1;
    }

    let corners: Vec<usize> = lights
        .iter()
        .filter(|l| l.1 == &2)
        .map(|l| l.0.clone())
        .collect();
    corners
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Connection
{
    light1: usize,
    light2: usize
}

fn parse_input(filename: &str) -> Result<Vec<Connection>, String> {
    match fs::read_to_string(format!("./src/bin/{}", filename)) {
        Ok(message) => Ok(message
            .lines()
            .map(|line| {
                let mut connections: Vec<Connection> = vec![];
                let parts: Vec<&str> = line.split('-').collect();
                let light = parts[0];
                let connected_lights: Vec<&str> = parts[1].split(',').collect();
                for connected_light in connected_lights {
                    connections.push(Connection {
                        light1: light.parse::<usize>().unwrap(),
                        light2: connected_light.parse::<usize>().unwrap()
                    });
                }

                connections
            })
            .flat_map(|inner| inner)
            .collect()),
        Err(err) => Err(format!("Could not read input {}", err)),
    }
}

fn main() {
    let input: Vec<Connection> = parse_input("06.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
