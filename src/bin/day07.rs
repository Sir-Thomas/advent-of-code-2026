use std::{collections::HashMap, fs};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Clue {
    At(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
}

fn parse_clue(string: &str) -> (String, Clue) {
    let mut parts = string.trim().split(" ");
    let location = parts.next().unwrap().to_owned();
    let clue = match parts.nth(1).unwrap() {
        "between" => Clue::Between(
            parts.next().unwrap().to_owned(),
            parts.nth(1).unwrap().to_owned(),
        ),
        "at" => {
            let mut coords = parts.next().unwrap().split(",");
            Clue::At(
                coords.next().unwrap().parse().unwrap(),
                coords.next().unwrap().parse().unwrap(),
            )
        }
        coords_string => {
            let mut coords = coords_string.split(",");
            Clue::Relative(
                coords.next().unwrap().parse().unwrap(),
                coords.next().unwrap().parse().unwrap(),
                parts.nth(1).unwrap().to_owned(),
            )
        }
    };
    (location, clue)
}

fn find(clues: &HashMap<String, Clue>, target: &str) -> (i32, i32) {
    match clues
        .get(target)
        .unwrap_or_else(|| panic!("No clue for target: {}", target))
    {
        Clue::At(x, y) => (*x, *y),
        Clue::Relative(dx, dy, neighbor) => {
            let (x, y) = find(clues, neighbor);
            (x + dx, y + dy)
        }
        Clue::Between(neighbor1, neighbor2) => {
            let (x1, y1) = find(clues, neighbor1);
            let (x2, y2) = find(clues, neighbor2);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

fn better_find(
    clues: &HashMap<String, Clue>,
    target: &str,
    visited: &mut Vec<String>,
) -> (i32, i32) {
    visited.push(target.to_owned());
    let generated_clue;
    let clue = match clues.get(target) {
        Some(clue) => clue,
        None => {
            generated_clue = generate_clue(clues, target, visited);
            &generated_clue
        }
    };
    match clue {
        Clue::At(x, y) => (*x, *y),
        Clue::Relative(dx, dy, neighbor) => {
            let (x, y) = better_find(clues, neighbor, visited);
            (x + dx, y + dy)
        }
        Clue::Between(neighbor1, neighbor2) => {
            let (x1, y1) = better_find(clues, neighbor1, visited);
            let (x2, y2) = better_find(clues, neighbor2, visited);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

fn generate_clue(clues: &HashMap<String, Clue>, target: &str, visited: &mut Vec<String>) -> Clue {
    clues
        .iter()
        .filter_map(|(id, clue)| match clue {
            Clue::At(_, _) => None,
            Clue::Relative(dx, dy, neighbor) => {
                if neighbor == target && !visited.contains(id) {
                    Some(Clue::Relative(-dx, -dy, id.clone()))
                } else {
                    None
                }
            }
            Clue::Between(a, b) => {
                if a == target && !visited.contains(b) {
                    visited.push(id.clone());
                    visited.push(a.clone());
                    let mid = better_find(clues, id, visited);
                    let other = better_find(clues, b, visited);
                    Some(Clue::At(mid.0 * 2 - other.0, mid.1 * 2 - other.1))
                } else if b == target && !visited.contains(a) {
                    visited.push(id.clone());
                    visited.push(b.clone());
                    let mid = better_find(clues, id, visited);
                    let other = better_find(clues, a, visited);
                    Some(Clue::At(mid.0 * 2 - other.0, mid.1 * 2 - other.1))
                } else {
                    None
                }
            }
        })
        .next()
        .unwrap()
}

fn better_better_find(clues: &[(String, Clue)], target: &str) -> (i32, i32) {
    println!("{}", clues.len());
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut num_coords = coords.len();
    while !coords.contains_key(target) {
        for (id, clue) in clues {
            if coords.contains_key(id) {
                let (x, y) = coords.get(id).unwrap();
                match clue {
                    Clue::Relative(dx, dy, neighbor) => {
                        coords.insert(neighbor.clone(), (x - dx, y - dy));
                    }
                    Clue::Between(a, b) if coords.contains_key(a) => {
                        let (dx, dy) = coords.get(a).unwrap();
                        coords.insert(b.clone(), (x * 2 - dx, y * 2 - dy));
                    }
                    Clue::Between(a, b) if coords.contains_key(b) => {
                        let (dx, dy) = coords.get(b).unwrap();
                        coords.insert(a.clone(), (x * 2 - dx, y * 2 - dy));
                    }
                    _ => {}
                }
            } else {
                match clue {
                    Clue::At(x, y) => _ = coords.insert(id.clone(), (*x, *y)),
                    Clue::Relative(dx, dy, neighbor) if coords.contains_key(neighbor) => {
                        let (x, y) = coords.get(neighbor).unwrap();
                        coords.insert(id.clone(), (x + dx, y + dy));
                    }
                    Clue::Between(a, b) if coords.contains_key(a) && coords.contains_key(b) => {
                        let (x1, y1) = coords.get(a).unwrap();
                        let (x2, y2) = coords.get(b).unwrap();
                        coords.insert(id.clone(), ((x1 + x2) / 2, (y1 + y2) / 2));
                    }
                    _ => {}
                }
            }
        }
        for (index, (id1, clue1)) in clues.iter().enumerate() {
            for (id2, clue2) in clues.iter().skip(index) {
                if !coords.contains_key(id2) && clue1 == clue2 && coords.contains_key(id1) {
                    coords.insert(id2.clone(), *coords.get(id1).unwrap());
                } else if !coords.contains_key(id1) && clue1 == clue2 && coords.contains_key(id2) {
                    coords.insert(id1.clone(), *coords.get(id2).unwrap());
                }
            }
        }
        if coords.len() == num_coords {
            for (id, clue) in clues {
                match clue {
                    Clue::Between(a, b) if !coords.contains_key(a) || !coords.contains_key(b) => {
                        println!("{:?} - {:?}", id, clue)
                    }
                    Clue::Relative(_, _, a) if !coords.contains_key(a) => {
                        println!("{:?} - {:?}", id, clue)
                    }
                    _ => {}
                }
            }
            panic!(
                "Can't find any more coordinates. Total found: {}",
                num_coords
            );
        }
        num_coords = coords.len();
    }
    *coords.get(target).unwrap()
}

fn main() {
    let file = fs::read_to_string("./input/day07").unwrap();
    let clues: HashMap<_, _> = file.lines().map(parse_clue).collect();
    let coords = find(&clues, "SHOVEL");
    println!("SHOVEL: {:?}", coords);
    let clues: Vec<_> = file.lines().map(parse_clue).collect();
    let coords = better_better_find(&clues, "X");
    println!("X: {:?}", coords);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1() {
        let input = "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";
        let clues: HashMap<_, _> = input.trim().lines().map(parse_clue).collect();
        let coords = find(&clues, "SHOVEL");
        println!("SHOVEL: {:?}", coords);
        assert_eq!(coords, (10185, 13797));
    }
}
