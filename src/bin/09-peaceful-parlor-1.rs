use std::{ fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(mut board: Vec<Vec<Cell>>) -> Result<u64, String> {
    let width = board[0].len() as i32;
    let height = board.len() as i32;
    let mut repairs_made = true;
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
                            board[y as usize][x as usize] = get_cell(point1.clone(), point2.clone());
                        }
                    },
                    _ => {}
                }
            }
        }
    }

    render_board(&board);
    let cost_to_print = calculate_cost_to_print(board);
    Ok(cost_to_print)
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
}

fn get_cell(point1: Point, point2: Point) -> Cell {
    let (time, symbol) = match (&point1.x, &point1.y, &point2.x, &point2.y) {
        (0, 1, 0, -1) | (0, -1, 0, 1) => (2, '|'), // |
        (-1, 0, 1, 0) | (1, 0, -1, 0) => (3, '-'), // -
        (1, 0, 0, 1) | (0, 1, 1, 0) => (5, 'F'), // F
        (-1, 0, 0, 1) | (0, 1, -1, 0) => (7, '7'), // 7
        (1, 0, 0, -1) | (0, -1, 1, 0) => (11, 'L'), // L
        (-1, 0, 0, -1) | (0, -1, -1, 0) => (13, 'J'), // J 
        _ => panic!("Point combination not supported")
    };

    Cell::Trace(Trace { point1, point2, time, symbol })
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
                '|' => get_cell(Point { x: 0, y: -1 }, Point { x: 0, y: 1 }),
                '-' => get_cell(Point { x: -1, y: 0 }, Point { x: 1, y: 0 }),
                'F' => get_cell(Point { x: 1, y: 0 }, Point { x: 0, y: 1 }),
                '7' => get_cell(Point { x: -1, y: 0 }, Point { x: 0, y: 1 }),
                'L' => get_cell(Point { x: 0, y: -1 }, Point { x: 1, y: 0 }),
                'J' => get_cell(Point { x: 0, y: -1 }, Point { x: -1, y: 0 }),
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