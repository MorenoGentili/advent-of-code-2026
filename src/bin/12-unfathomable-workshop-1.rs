use core::fmt;
use std::{ collections::{HashMap, HashSet, VecDeque}, fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(rooms: Vec<Room>) -> Result<usize, String> {
    let mut solutions: HashMap<char, Vec<Solution>> = HashMap::new();
    for room in &rooms {
        let room_solutions = get_mundane_room_solutions(&room.mundane);
        solutions.insert(room.name, room_solutions);
    }

    let directions: Vec<(Direction, Direction)> = vec![
        (Direction::North, Direction::West),
        (Direction::North, Direction::South),
        (Direction::North, Direction::East),
        (Direction::West, Direction::East),
        (Direction::West, Direction::South),
        (Direction::East, Direction::South),
    ];

    for _ in 1..=8 {
        let mut other_solutions: HashMap<char, Vec<Solution>> = HashMap::new();
        for room in &rooms {
            let mut room_solutions: Vec<Solution> = vec![];
            for direction in &directions {
                if let Some(room_steps) = walk2(&room, &solutions, direction.0, direction.1) {
                    room_solutions.push(Solution { from: direction.0, to: direction.1, steps: room_steps });
                }
            }

            other_solutions.insert(room.name, room_solutions);
        }

        solutions = other_solutions;
    }

    let starting_room = rooms.iter().filter(|r| r.name == 'T').next().unwrap();
    if let Some(steps) = walk2(starting_room, &solutions, Direction::West, Direction::East) {
        Ok(steps - 1)
    } else {
        Ok(0)
    }
}

fn walk2(room: &Room, solutions: &HashMap<char, Vec<Solution>>, from: Direction, to: Direction) -> Option<usize> {
    let mut steps: usize = usize::MAX;
    let width = room.recursive[0].len();
    let height = room.recursive.len();
    let mut queue: VecDeque<Movement> = VecDeque::new();
    let mut visited_points: HashMap<(Point, Direction), usize> = HashMap::new();

    match from {
        Direction::North => {
            for x in 0..width {
                queue.push_back(Movement { point: Point { x, y: 0 }, steps: 0, from: Direction::North });
            }
        },
        Direction::East => {
            for y in 0..height {
                queue.push_back(Movement { point: Point { x: width - 1, y }, steps: 0, from: Direction::East });
            }
        },
        Direction::South => {
            for x in 0..width {
                queue.push_back(Movement { point: Point { x, y: height - 1 }, steps: 0, from: Direction::South });
            }
        },
        Direction::West => {
            for y in 0..height {
                queue.push_back(Movement { point: Point { x: 0, y }, steps: 0, from: Direction::West });
            }
        }
    }

    while queue.len() > 0 {
        let current_movement = queue.pop_front().unwrap();
        let cell = room.recursive[current_movement.point.y][current_movement.point.x];
        let mut current_solutions: Vec<&Solution> = vec![];
        
        for sol in solutions.get(&cell).unwrap().iter() {
            if sol.from == current_movement.from || sol.to == current_movement.from {
                current_solutions.push(sol);
            }  
        }

        if current_solutions.len() == 0 {
            continue;
        }

        if let Some(steps_to_get_there) = visited_points.get_mut(&(current_movement.point, current_movement.from)) {
            if *steps_to_get_there <= current_movement.steps {
                continue;
            } else {
                *steps_to_get_there = current_movement.steps;
            }
        } else {
            visited_points.insert((current_movement.point.clone(), current_movement.from), current_movement.steps);
        }

        for solution in current_solutions {
            let destination = if solution.from == current_movement.from {
                solution.to
            } else {
                solution.from
            };
            
            match destination {
                Direction::East => {
                    if to == Direction::East && current_movement.point.x == width - 1 {
                        steps = steps.min(current_movement.steps + solution.steps);
                    } else if current_movement.point.x < width - 1 {
                        queue.push_back(Movement { point: Point { x: current_movement.point.x + 1, y: current_movement.point.y }, steps: current_movement.steps + solution.steps, from: Direction::West });
                    }
                },
                Direction::North => {
                    if to == Direction::North && current_movement.point.y == 0 {
                        steps = steps.min(current_movement.steps + solution.steps);
                    } else if current_movement.point.y > 0 {
                        queue.push_back(Movement { point: Point { x: current_movement.point.x, y: current_movement.point.y - 1 }, steps: current_movement.steps + solution.steps, from: Direction::South });
                    }
                },
                Direction::South => {
                    if to == Direction::South && current_movement.point.y == height - 1 {
                        steps = steps.min(current_movement.steps + solution.steps);
                    } else if current_movement.point.y < height - 1 {
                        queue.push_back(Movement { point: Point { x: current_movement.point.x, y: current_movement.point.y + 1 }, steps: current_movement.steps + solution.steps, from: Direction::North });
                    }
                },
                Direction::West => {
                    if to == Direction::West && current_movement.point.x == 0 {
                        steps = steps.min(current_movement.steps + solution.steps);
                    } else if current_movement.point.x > 0 {
                        queue.push_back(Movement { point: Point { x: current_movement.point.x - 1, y: current_movement.point.y }, steps: current_movement.steps + solution.steps, from: Direction::East });
                    }
                }
            }
        }
    }

    if steps == usize::MAX {
        None
    } else {
        Some(steps)
    }
}

fn get_mundane_room_solutions(mundane: &Vec<Vec<Cell>>) -> Vec<Solution> {
    let width = mundane[0].len();
    let height = mundane.len();

    let north = Point { x: width / 2, y: 0 };
    let south = Point { x: width / 2, y: height - 1 };
    let west = Point { x: 0, y: height / 2 };
    let east = Point { x: width - 1, y: height / 2 };

    let mut solutions: Vec<Solution> = vec![];
    let movements = vec![
        (Direction::North, &north, Direction::West, &west),
        (Direction::North, &north, Direction::East, &east),
        (Direction::South, &south, Direction::East, &east),
        (Direction::South, &south, Direction::West, &west),
        (Direction::North, &north, Direction::South, &south),
        (Direction::West, &west, Direction::East, &east)
    ];

    for (from, from_point, to, to_point) in movements {
        if let Some(solution) = get_mundane_room_solution(mundane, width, height, from, from_point, to, to_point) {
            solutions.push(solution);
        }
    }

    solutions
}

fn get_mundane_room_solution(mundane: &Vec<Vec<Cell>>, width: usize, height: usize, from: Direction, from_point: &Point, to: Direction, to_point: &Point) -> Option<Solution> {
    let directions: Vec<(i32, i32)> = vec![ (-1, 0), (1, 0), (0, 1), (0, -1) ];
    let mut queue: VecDeque<Position> = VecDeque::new();
    let mut visited_points: HashSet<Point> = HashSet::new();

    queue.push_back(Position { point: from_point.clone(), steps: 0 });

    while queue.len() > 0 {
        let current_position = queue.pop_front().unwrap();
        visited_points.insert(current_position.point.clone());
        if &current_position.point == to_point {
            return Some(Solution { from, to, steps: current_position.steps + 1 });
        } else {
            for (dx, dy) in &directions {
                if (current_position.point.x == 0 && *dx < 0) ||
                   (current_position.point.y == 0 && *dy < 0) ||
                   (current_position.point.x == width - 1 && *dx > 0) ||
                   (current_position.point.y == height - 1 && *dy > 0) {
                        continue;
                }

                let new_point = Point {
                    x: (current_position.point.x as i32 + dx) as usize,
                    y: (current_position.point.y as i32 + dy) as usize
                };

                if visited_points.contains(&new_point) {
                    continue;
                }

                match mundane[new_point.y][new_point.x] {
                    Cell::Empty => {
                        queue.push_back(Position { point: new_point, steps: current_position.steps + 1 });
                    },
                    _ => {}
                }
            }
        }
    }

    None
}

struct Solution {
    from: Direction,
    to: Direction,
    steps: usize
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    North,
    South,
    East,
    West
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Direction::North => "North",
            Direction::South => "South",
            Direction::East => "East",
            Direction::West => "West",
        };
        write!(f, "{label}")
    }
}

struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Cell>>
}

struct Position {
    point: Point,
    steps: usize
}

struct Movement {
    point: Point,
    steps: usize,
    from: Direction
}

enum Cell {
    Wall,
    Empty
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: usize,
    y: usize
}

fn parse_input(filename: &str) -> Result<Vec<Room>, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);
    
    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let rooms: Vec<Room> = message
        .split("\r\n\r\n\r\n")
        .map(|r| {
            let parts: Vec<&str> = r.split("\r\n\r\n").collect();
            let name: char = parts[0].split('"').nth(1).unwrap().to_string().chars().next().unwrap();
            let recursive: Vec<Vec<char>> = parts[1].lines().map(|l|
                l.chars().collect()).collect();
            let mundane: Vec<Vec<Cell>> = parts[2].lines().map(|l| 
                l.chars().map(|c| match c {
                    '#' => Cell::Wall,
                    '.' => Cell::Empty,
                    _ => panic!("Cell type not supported")
                }).collect()).collect();

            Room { name, recursive, mundane }
        }).collect();

    
    Ok(rooms)
}

fn main() {
    let input = parse_input("12.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}
