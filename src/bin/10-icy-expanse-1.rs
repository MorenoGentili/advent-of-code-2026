use std::{ collections::{HashSet, VecDeque}, fs, ops::Sub, path::PathBuf, time::{SystemTime, UNIX_EPOCH} };

fn run(regions: Vec<Region>) -> Result<usize, String> {
    let mut total: usize = 1;
    for region in regions {
        let steps = calculate_steps(&region);
        total *= steps;
    }
    Ok(total)
}

fn calculate_steps(region: &Region) -> usize {
    let mut minimum_steps: Vec<usize> = vec![];
    for robot in &region.robots {
        let mut queue: VecDeque<Steps> = VecDeque::new();
        let mut visited: HashSet<Point> = HashSet::new();
        queue.push_back(Steps { amount: 0, point: robot.clone() });
        while queue.len() > 0 {
            let step = queue.pop_front().unwrap();
            if region.shelters.contains(&step.point) {
                minimum_steps.push(step.amount);
                break;
            }

            let cells = get_adjacent_cells(region, step.point);
            for cell in cells {
                if visited.contains(&cell) {
                    continue;
                }

                visited.insert(cell);
                queue.push_back(Steps { amount: step.amount + 1, point: cell });
            }
        }
    }

    minimum_steps.iter().sum()
}

fn get_adjacent_cells(region: &Region, point: Point) -> Vec<Point> {
    let width = region.cells[0].len();
    let height = region.cells.len();

    let mut adjacent_cells: Vec<Point> = vec![];

    if point.x > 0 && let Cell::Path = region.cells[point.y][point.x - 1] {
        adjacent_cells.push(Point { x: point.x - 1, y: point.y });
    }

    if point.y > 0 && let Cell::Path = region.cells[point.y - 1][point.x] {
        adjacent_cells.push(Point { x: point.x, y: point.y - 1 });
    }

    if point.x < width - 1 && let Cell::Path = region.cells[point.y][point.x + 1] {
        adjacent_cells.push(Point { x: point.x + 1, y: point.y });
    }

    if point.y < height - 1 && let Cell::Path = region.cells[point.y + 1][point.x] {
        adjacent_cells.push(Point { x: point.x, y: point.y + 1 });
    }

    adjacent_cells
}

enum Cell {
    Path,
    Crystal,
    Shelter,
    Robot
}

struct Steps {
    amount: usize,
    point: Point
}

struct Region {
    robots: Vec<Point>,
    shelters: Vec<Point>,
    cells: Vec<Vec<Cell>>
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: usize,
    y: usize
}

fn parse_input(filename: &str) -> Result<Vec<Region>, String> {
    let mut path = PathBuf::from("./src/bin");
    path.push(filename);

    let message = fs::read_to_string(&path).map_err(|err| format!("Could not read input {}", err))?;
    let mut regions: Vec<Vec<Vec<Cell>>> = message.split("\r\n\r\n").map(|r| 
        r.lines()
            .map(|l| l.chars().map(|c| match c {
                '#' => Cell::Crystal,
                '.' => Cell::Path,
                '@' => Cell::Robot,
                'S' => Cell::Shelter,
                _ => panic!("Character not supported")
            }).collect()).collect()).collect();

    let mut input: Vec<Region> = vec![];
    for mut region in regions {
        let mut robots: Vec<Point> = vec![];
        let mut shelters: Vec<Point> = vec![];
        for x in 0..region[0].len() {
            for y in 0..region.len() {
                match &region[y][x] {
                    Cell::Robot => {
                        robots.push(Point { x, y });
                        region[y][x] = Cell::Path;
                    },
                    Cell::Shelter => {
                        shelters.push(Point { x, y });
                        region[y][x] = Cell::Path;
                    }
                    _ => {}
                }
            }
        }

        input.push(Region { cells: region, robots, shelters });
    }
    
    Ok(input)
}

fn main() {
    let input = parse_input("10.txt").unwrap();
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    match run(input) {
        Ok(result) => println!("{}", result),
        Err(err) => panic!("{}", err),
    }

    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("It took {}µs", end.sub(start).as_micros());
}