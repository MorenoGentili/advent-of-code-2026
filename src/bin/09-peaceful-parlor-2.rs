use core::panic;
use std::{ fs, hash::Hash, io, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(mut board: Vec<Vec<Cell>>) -> Result<u64, String> {
    let starting_point = wire_board(&mut board);
    let mut walk: Vec<Route> = vec![];
    let mut previous_point = Point { x: -1000, y: -1000 };
    let mut current_point = starting_point.clone();

    while current_point != starting_point || walk.len() == 0 {
        let current_trace: Option<Trace> = match &board[current_point.y as usize][current_point.x as usize] {
            Cell::DamagedTrace => {
                let mut viable_traces = get_viable_traces(&board, current_point);

                if viable_traces.len() == 0 {
                    None
                } else {
                    let trace = viable_traces.pop().unwrap();
                    let new_trace = Trace { point1: trace.point1, point2: trace.point2, symbol: trace.symbol, time: trace.time };
                    walk.push(Route { current: current_point.clone(), previous: previous_point.clone(), viable_traces });
                    board[current_point.y as usize][current_point.x as usize] = Cell::Trace(trace);
                    Some(new_trace)
                }
            },
            Cell::Obstacle => { panic!("Cannot walk on a obstacle ") },
            Cell::Trace(trace) => Some(Trace { point1: trace.point1, point2: trace.point2, symbol: trace.symbol, time: trace.time })
        };

        let mut should_backtrack: bool;

        let mut next_point: Option<Point> = None;
        
        if let Some(trace) = current_trace {
            let point1 = Point { x: trace.point1.x + current_point.x, y: trace.point1.y + current_point.y };
            let point2 = Point { x: trace.point2.x + current_point.x, y: trace.point2.y + current_point.y };
            let next = if point1 != previous_point {
                point1
            } else {
                point2
            };
        
            should_backtrack = match &board[next.y as usize][next.x as usize] {
                Cell::DamagedTrace => false,
                Cell::Trace(t) =>
                    (trace.point1.x != -t.point1.x || trace.point1.y != -t.point1.y) &&
                    (trace.point2.x != -t.point1.x || trace.point2.y != -t.point1.y) &&
                    (trace.point1.x != -t.point2.x || trace.point1.y != -t.point2.y) &&
                    (trace.point2.x != -t.point2.x || trace.point2.y != -t.point2.y),
                Cell::Obstacle => true
            };
            
            next_point = Some(next);
        } else {
            should_backtrack = true;
        }

        if !should_backtrack && let Some(nextp) = next_point && nextp == starting_point {
            should_backtrack = has_any_damaged_trace(&board);
        }

        if should_backtrack {
            loop {
                // TODO: non fare pop se ci sono ancora elementi nell'array.
                let mut previous = walk.pop().unwrap();
                current_point = previous.current;
                previous_point = previous.previous;

                if previous.viable_traces.len() > 0 {
                    let trace = previous.viable_traces.pop().unwrap();
                    board[current_point.y as usize][current_point.x as usize] = Cell::Trace(trace);
                    walk.push(previous);
                    break;
                } else {
                    board[current_point.y as usize][current_point.x as usize] = Cell::DamagedTrace;
                }
            }
        } else {
            previous_point = current_point.clone();
            current_point = next_point.unwrap();
        }

        // render_board(&board);
        let mut input = String::new();
        // read_line appends the line (including trailing \n or \r\n) to `input`
        // io::stdin().read_line(&mut input);
    }


    // render_board(&board);
    let cost_to_print = calculate_cost_to_print(board);
    Ok(cost_to_print)
}

fn has_any_damaged_trace(board: &[Vec<Cell>]) -> bool {
    let height = board.len();
    let width = board[0].len();

    for x in 0..width {
        for y in 0..height {
            match board[y as usize][x as usize] {
                Cell::DamagedTrace => {
                    return true;
                },
                _ => {}
            }
        }
    }

    false
}

fn get_viable_traces(board: &[Vec<Cell>], current_point: Point) -> Vec<Trace> {
    let width = board[0].len() as i32;
    let height = board.len() as i32;
    
    let mut traces: Vec<Point> = vec![];
    let mut damaged: Vec<Point> = vec![];
    let offsets: Vec<Point> = vec![
        Point { x: 1, y: 0 },
        Point { x: -1, y: 0 },
        Point { x: 0, y: 1 },
        Point { x: 0, y: -1 },
    ];

    for offset in offsets {
        if let Some(cell) = get_adjacent_cell(board, width, height, current_point.x, current_point.y, offset.x, offset.y) {
            match cell {
                Cell::Trace(trace) => {
                    if (trace.point1.x == -offset.x && trace.point1.y == -offset.y) || (trace.point2.x == -offset.x && trace.point2.y == -offset.y) {
                        traces.push(Point { x: current_point.x + offset.x, y: current_point.y + offset.y});
                    }
                },
                Cell::DamagedTrace => {
                    damaged.push(Point { x: current_point.x + offset.x, y: current_point.y + offset.y});
                },
                Cell::Obstacle => { }
            }
        }    
    }

    match traces.len() {
        2 => { 
            return vec![get_trace_connecting_traces(current_point.x, current_point.y, traces[0], traces[1])];
        },
        1 => {
            return get_traces_connecting_damaged(current_point.x, current_point.y, traces[0], damaged);
        },
        _ => { return vec![] },
    }
}

fn get_trace_connecting_traces(x: i32, y: i32, point1: Point, point2: Point) -> Trace {
    get_trace(Point { x: point1.x - x, y: point1.y - y }, Point { x: point2.x - x, y: point2.y - y })
}

fn get_traces_connecting_damaged(x: i32, y: i32, point: Point, damaged: Vec<Point>) -> Vec<Trace> {
    let mut traces: Vec<Trace> = vec![];
    for d in damaged {
        traces.push(get_trace(Point { x: point.x - x, y: point.y - y }, Point { x: d.x - x, y: d.y - y }));
    }

    traces
}

fn get_adjacent_cell(board: &[Vec<Cell>], width: i32, height: i32, x: i32, y: i32, dx: i32, dy: i32) -> Option<&Cell> {
    if (x == 0 && dx < 0) ||
       (y == 0 && dy < 0) ||
       (x == width - 1 && dx > 0) ||
       (y == height - 1 && dy > 0) {
        None
    } else {
        Some(&board[(y + dy) as usize][(x + dx) as usize])
    }
}


fn get_viable_trace(board: &[Vec<Cell>], width: i32, height: i32, x: i32, y: i32, dx1: i32, dy1: i32, dx2: i32, dy2: i32) -> Option<Trace> {
    if x == 0 && (dx1 < 0 || dx2 < 0) ||
       y == 0 && (dy1 < 0 || dy2 < 0) ||
       x == width - 1 && (dx1 > 0 || dx2 > 0) ||
       y == height - 1 && (dy1 > 0 || dy2 > 0) {
        return None;
    }

    // TODO: Qui c'è qualcosa che non va

    let can_cell1 = match &board[(y + dy1) as usize][(x + dx1) as usize] {
        Cell::DamagedTrace => true,
        Cell::Trace(trace) => (trace.point1.x == -dx1 && trace.point1.y == -dy1) || (trace.point2.x == -dx1 && trace.point2.y == -dy1),
        _ => false
    };

    let can_cell2 = match &board[(y + dy2) as usize][(x + dx2) as usize] {
        Cell::DamagedTrace => true,
        Cell::Trace(trace) => (trace.point1.x == -dx2 && trace.point1.y == -dy2) || (trace.point2.x == -dx2 && trace.point2.y == -dy2),
        _ => false
    };

    if can_cell1 && can_cell2 {
        Some(get_trace(Point { x: dx1, y: dy1 }, Point { x: dx2, y: dy2 }))
    } else {
        None
    }
}

fn wire_board(board: &mut [Vec<Cell>]) -> Point {
    let width = board[0].len() as i32;
    let height = board.len() as i32;
    let mut repairs_made = true;
    let mut starting_point = Point { x: 0, y: 0 };
    while repairs_made {
        repairs_made = false;
        for x in 0..width {
            for y in 0..height {
                match board[y as usize][x as usize] {
                    Cell::DamagedTrace => {
                        let mut viable_points: Vec<Point> = vec![
                            Point { x: -1, y: 0 },
                            Point { x: 1, y: 0 },
                            Point { x: 0, y: -1 },
                            Point { x: 0, y: 1 }
                        ];

                        for i in (0..viable_points.len()).rev() {
                            let viable_point = viable_points[i];
                            let adjacent_point = Point { x: x + viable_point.x, y: y + viable_point.y };
                            let should_remove = 
                                adjacent_point.x < 0 ||
                                adjacent_point.x >= width ||
                                adjacent_point.y < 0 ||
                                adjacent_point.y >= height ||
                                match &board[adjacent_point.y as usize][adjacent_point.x as usize] {
                                    // Here
                                    Cell::Trace(trace) => (trace.point1.x != -viable_point.x || trace.point1.y != -viable_point.y) && (trace.point2.x != -viable_point.x || trace.point2.y != -viable_point.y),
                                    Cell::DamagedTrace => count_connecting_to_cell(&board, width, height, x, y) == 2,
                                    Cell::Obstacle => true,
                                };

                            if should_remove {
                                viable_points.remove(i);
                            }
                        }

                        if let [point1, point2] = viable_points.as_slice() {
                            repairs_made = true;
                            board[y as usize][x as usize] = Cell::Trace(get_trace(point1.clone(), point2.clone()));
                        }
                    },
                    Cell::Trace(_) => { starting_point = Point { x, y }; }
                    _ => {}
                }
            }
        }
    }
    starting_point
}

fn count_connecting_to_cell(board: &[Vec<Cell>], width: i32, height: i32, x: i32, y: i32) -> usize {
    let mut connecting: usize = 0;

    if is_connecting_to_cell(board, width, height, x, y, -1, 0) { connecting += 1; }
    if is_connecting_to_cell(board, width, height, x, y, 1, 0) { connecting += 1; }
    if is_connecting_to_cell(board, width, height, x, y, 0, -1) { connecting += 1; }
    if is_connecting_to_cell(board, width, height, x, y, 0, 1) { connecting += 1; }

    connecting
}

fn is_connecting_to_cell(board: &[Vec<Cell>], width: i32, height: i32, x: i32, y: i32, dx: i32, dy: i32) -> bool {
    if x == 0 && dx < 0 ||
       y == 0 && dy < 0 ||
       x == width - 1 && dx > 0 ||
       y == height - 1 && dy > 0 {
        return false;
    }

    if let Cell::Trace(trace) = &board[(y + dy) as usize][(x + dx) as usize] {
        return (trace.point1.x == -dx && trace.point1.y == -dy) || (trace.point2.x == -dx && trace.point2.y == -dy)
    }

    false
}

fn render_board(board: &[Vec<Cell>]) {
    let width = board[0].len();
    let height = board.len();
    for y in 0..height {
        for x in 0..width {
            print!("{}", match &board[y][x] {
                Cell::Trace(trace) => trace.symbol,
                Cell::DamagedTrace => '.',
                Cell::Obstacle => '#'
            });
        }

        println!("");
    }

    println!("")
}

fn get_trace(point1: Point, point2: Point) -> Trace {
    let (time, symbol) = match (&point1.x, &point1.y, &point2.x, &point2.y) {
        (0, 1, 0, -1) | (0, -1, 0, 1) => (2, '|'), // |
        (-1, 0, 1, 0) | (1, 0, -1, 0) => (3, '-'), // -
        (1, 0, 0, 1) | (0, 1, 1, 0) => (5, 'F'), // F
        (-1, 0, 0, 1) | (0, 1, -1, 0) => (7, '7'), // 7
        (1, 0, 0, -1) | (0, -1, 1, 0) => (11, 'L'), // L
        (-1, 0, 0, -1) | (0, -1, -1, 0) => (13, 'J'), // J 
        _ => panic!("Point combination not supported")
    };

    Trace { point1, point2, time, symbol }
}

fn calculate_cost_to_print(board: Vec<Vec<Cell>>) -> u64 {
    let mut cost_to_print: u64 = 0;
    let width = board[0].len();
    let height = board.len();
    for x in 0..width {
        for y in 0..height {
            cost_to_print += match &board[y][x] {
                Cell::Trace(trace) => trace.time * (1 + x * 1000 + y) as u64,
                _ => 0
            }
        }
    }

    cost_to_print
}

struct Route {
    current: Point,
    previous: Point,
    viable_traces: Vec<Trace>
}

enum Cell {
    Obstacle,
    DamagedTrace,
    Trace(Trace)
}

struct Trace {
    point1: Point,
    point2: Point,
    time: u64,
    symbol: char
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32
}

fn parse_input(filename: &str) -> Result<Vec<Vec<Cell>>, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let board: Vec<Vec<Cell>> = message
        .lines()
        .map(|l| l
            .chars()
            .map(|c| match c {
                '|' => Cell::Trace(get_trace(Point { x: 0, y: -1 }, Point { x: 0, y: 1 })),
                '-' => Cell::Trace(get_trace(Point { x: -1, y: 0 }, Point { x: 1, y: 0 })),
                'F' => Cell::Trace(get_trace(Point { x: 1, y: 0 }, Point { x: 0, y: 1 })),
                '7' => Cell::Trace(get_trace(Point { x: -1, y: 0 }, Point { x: 0, y: 1 })),
                'L' => Cell::Trace(get_trace(Point { x: 0, y: -1 }, Point { x: 1, y: 0 })),
                'J' => Cell::Trace(get_trace(Point { x: 0, y: -1 }, Point { x: -1, y: 0 })),
                '.' => Cell::DamagedTrace,
                '#' => Cell::Obstacle,
                _ => panic!("Cell not supported")
            }).collect())
        .collect();

    Ok(board)
}

fn main() {
    let input = parse_input("09.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}