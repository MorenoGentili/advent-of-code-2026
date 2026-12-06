use std::{collections::{HashMap, HashSet}, fs, ops::Sub, time::{SystemTime, UNIX_EPOCH}};

fn run(connections: Vec<Connection>) -> Result<usize, String> {
    println!("Expected loss {}", connections.len());
    let mut lights: HashMap<usize, Point> = HashMap::new();
    let mut some_placed = true;
    while some_placed {
        some_placed = false;
        for connection in &connections {
            let point1 = lights.get(&connection.light1);
            let point2 = lights.get(&connection.light2);

            match (point1, point2) {
                (None, None) => {
                    match lights.len() {
                        0 => {
                                let point1 = find_point(&lights, &Point { x: 0, y: 0 });
                                lights.insert(connection.light1, point1);
                                let point2 = find_point(&lights,&point1);
                                lights.insert(connection.light2, point2);
                                some_placed = true;
                            },
                        _ => {}
                    }
                },
                (None, Some(p2)) => {
                    let point = find_point(&lights, p2);
                    lights.insert(connection.light1, point);
                    some_placed = true;
                },
                (Some(p1), None) => {
                    let point = find_point(&lights, p1);
                    lights.insert(connection.light2, point);
                    some_placed = true;
                },
                _ => {}
            }
        }
    }

    loop {
        let result = untangle(&mut lights, &connections);
        if result.is_none() {
            break;
        }

        lights = result.unwrap();
    }

    render(&lights, connections);

    let light_in_the_middle = get_light_in_the_middle(&lights);

    Ok(light_in_the_middle)
}

fn get_light_in_the_middle(lights: &HashMap<usize, Point>) -> usize {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;

    for light in lights {
        min_x = min_x.min(light.1.x);
        min_y = min_y.min(light.1.y);
        max_x = max_x.max(light.1.x);
        max_y = max_y.max(light.1.y);
    }

    let mid_x = ((max_x - min_x) / 2) + min_x;
    let mid_y = ((max_y - min_y) / 2) + min_y;
    let mid_point = Point { x: mid_x, y: mid_y };

    println!("{} {}", mid_x, mid_y);

    for light in lights {
        if light.1 == &mid_point {
            return light.0.clone();
        }
    }

    panic!("Could not find middle point");
}

fn untangle(lights: &mut HashMap<usize, Point>, connections: &Vec<Connection>) -> Option<HashMap<usize, Point>> {
    let mut current_loss = calculate_loss(lights, connections);
    println!("{}", current_loss as usize);
    let mut optimized = true;

    for connection in connections {
        let p1 = lights.get(&connection.light1).unwrap();
        let p2 = lights.get(&connection.light2).unwrap();
        let distance = calculate_distance(p1, p2);
        if distance > 1.0 {
            optimized = false;
            // TODO: Exchange
            let alt1 = swap(lights, &p1, Point { x: p2.x + 1, y: p2.y });
            let alt2 = swap(lights, &p1, Point { x: p2.x - 1, y: p2.y });
            let alt3 = swap(lights, &p1, Point { x: p2.x, y: p2.y + 1 });
            let alt4 = swap(lights, &p1, Point { x: p2.x, y: p2.y - 1 });

            let alt5 = swap(lights, &p2, Point { x: p1.x + 1, y: p1.y });
            let alt6 = swap(lights, &p2, Point { x: p1.x - 1, y: p1.y });
            let alt7 = swap(lights, &p2, Point { x: p1.x, y: p1.y + 1 });
            let alt8 = swap(lights, &p2, Point { x: p1.x, y: p1.y - 1 });

            // TODO: Compare loss
            let alts = vec![alt1, alt2, alt3, alt4, alt5, alt6, alt7, alt8];

            let mut best_alt: Option<HashMap<usize, Point>> = None;
            for alt in alts {
                let alt_loss = calculate_loss(&alt, connections);
                if alt_loss < current_loss {
                    current_loss = alt_loss;
                    best_alt = Some(alt);
                }
            }

            if best_alt.is_some() {
                return Some(best_alt.unwrap());
            }
        }
    }

    if !optimized {
        panic!("Could not optimize");
    }

    None
}

fn swap(lights: &HashMap<usize, Point>, p1: &Point, p2: Point) -> HashMap<usize, Point> {
    let light1 = lights.iter().filter(|l| l.1 == p1).map(|l| l. 0).next().unwrap();
    let light2 = lights.iter().filter(|l| l.1 == &p2).map(|l| l. 0).next();

    let mut alt = lights.clone();
    
    if let Some(point1) = alt.get_mut(light1) {
        *point1 = p2;
    }

    if light2.is_some() {
        if let Some(point2) = alt.get_mut(light2.unwrap()) {
            *point2 = p1.clone();
        }
    }
    alt
}

fn calculate_loss(lights: &HashMap<usize, Point>, connections: &Vec<Connection>) -> f64 {
    let mut loss = 0.0;
    for connection in connections {
        let p1 = lights.get(&connection.light1).unwrap();
        let p2 = lights.get(&connection.light2).unwrap();
        loss += calculate_distance(p1, p2);
    }

    return loss;
}

fn calculate_distance(p1: &Point, p2: &Point) -> f64 {
    (((p1.x - p2.x).pow(2) + (p1.y - p2.y).pow(2)) as f64).sqrt()
}

fn render(lights: &HashMap<usize, Point>, connections: Vec<Connection>) {
    let mut points: HashSet<Point> = HashSet::new();
    for light in lights {
        if !points.insert(light.1.clone()) {
            println!("Could not add");
        }
    }

    let mut lines: Vec<String> = vec![];
    lines.push(String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"-80 -100 160 150\">"));
    for point in points {
        lines.push(String::from(format!("<circle cx=\"{}\" cy=\"{}\" r=\"0.4\" stroke=\"#000\" stroke-width=\"0.1\" fill=\"transparent\" />", point.x, point.y)));
        // lines.push(String::from(format!("<text x=\"{}\" y=\"{}\" font-size=\"0.7\">{}</text>", point.x as f64 - 0.3, point.y as f64 + 0.2, point.1)));
    }

    for connection in connections {
        let light1 = lights.get(&connection.light1).unwrap();
        let light2 = lights.get(&connection.light2).unwrap();
        lines.push(String::from(format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#000\" stroke-width=\"0.05\" />", light1.x, light1.y, light2.x, light2.y)));
    }

    lines.push(String::from("</svg>"));

    println!("{}", lines.join("\n"));
}

fn find_point(lights: &HashMap<usize, Point>, point: &Point) -> Point {
    let mut points: HashSet<&Point> = HashSet::new();
    for light in lights {
        if !points.insert(light.1) {
            panic!("Already present");
        }
    }

    if !points.contains(point) {
        return point.clone();
    }

    let p1 = Point { x: point.x - 1, y: point.y };
    if !points.contains(&p1) {
        return p1;
    }

    let p2 = Point { x: point.x + 1, y: point.y };
    if !points.contains(&p2) {
        return p2;
    }

    let p3 = Point { x: point.x, y: point.y - 1 };
    if !points.contains(&p3) {
        return p3;
    }

    let p4 = Point { x: point.x, y: point.y + 1 };
    if !points.contains(&p4) {
        return p4;
    }

    for d in 0..1000 {
        for x in point.x-d..=point.x+d {
            for y in point.y-d..=point.y+d {
                let p = Point { x, y };
                if !points.contains(&p) {
                    return p;
                }
            }
        }
    }

    panic!("Could not place point");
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
