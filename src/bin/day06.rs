#![allow(dead_code)]

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

fn main() {
    let input = fs::read_to_string("./input/day06").unwrap();
    let mut connections = parse_input(&input);
    let middle = find_middle(&mut connections);
    println!("Middle: {}", middle);
    let orientation = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let connections = parse_input(&input);
    let corners = find_corners(&connections);
    let (mut map, size) = build_map(&connections, &corners);
    //println!("{:?}", map);
    println!("ID 1 coords: {:?}", map.get(&1).unwrap());
    adjust_map(&mut map, &orientation, size);
    //println!("{:?}", map);
    println!("ID 1 coords: {:?}", map.get(&1).unwrap());
    println!("ID 2026 coords: {:?}", map.get(&2026).unwrap());
}

fn parse_input(input: &str) -> HashMap<u32, HashSet<u32>> {
    input.lines().fold(HashMap::new(), |mut connections, line| {
        //println!("Parsing line: {}", line.trim());
        let mut split = line.trim().split('-');
        let start: u32 = split.next().unwrap().parse().unwrap();
        let ends = split.next().unwrap().split(',');
        for end in ends {
            insert_wires(&mut connections, start, end.parse().unwrap());
        }
        connections
    })
}

fn insert_wires(connections: &mut HashMap<u32, HashSet<u32>>, start: u32, end: u32) {
    //println!("Connecting: {}-{}", start, end);
    connections
        .entry(start)
        .or_insert(HashSet::new())
        .insert(end);
    connections
        .entry(end)
        .or_insert(HashSet::new())
        .insert(start);
}

fn find_middle(connections: &mut HashMap<u32, HashSet<u32>>) -> &u32 {
    //let start = find_corner(connections);
    //traverse_connections(connections, *start)
    while connections.len() > 1 {
        let nodes_to_remove: Vec<_> = connections
            .iter()
            .filter_map(|(key, set)| if set.len() < 4 { Some(*key) } else { None })
            .collect();
        for node in nodes_to_remove {
            let items_to_update = connections.remove(&node).unwrap();
            for item in items_to_update {
                connections.get_mut(&item).unwrap().remove(&node);
            }
        }
    }
    connections.iter().next().unwrap().0
}

fn find_corners(connections: &HashMap<u32, HashSet<u32>>) -> Vec<u32> {
    connections
        .iter()
        .filter_map(|(id, neighbors)| {
            if neighbors.len() == 2 {
                Some(*id)
            } else {
                None
            }
        })
        .collect()
}

fn build_map(
    connections: &HashMap<u32, HashSet<u32>>,
    corners: &[u32],
) -> (HashMap<u32, (u32, u32)>, u32) {
    let x_plus_y = bfs(connections, corners[0]);
    let corner_1_distance = x_plus_y.get(&corners[1]).unwrap();
    let corner_2_distance = x_plus_y.get(&corners[2]).unwrap();
    let (x_max, x_max_minus_x_plus_y) = if corner_1_distance < corner_2_distance {
        (corner_1_distance, bfs(connections, corners[1]))
    } else {
        (corner_2_distance, bfs(connections, corners[2]))
    };
    (
        x_plus_y
            .iter()
            .map(|(id, distance1)| {
                let distance2 = x_max_minus_x_plus_y.get(id).unwrap();
                let y = (distance1 + distance2 - x_max) / 2;
                let x = distance1 - y;
                (*id, (x, y))
            })
            .collect(),
        *x_max,
    )
}

fn bfs(connections: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, u32> {
    let mut distances = HashMap::new();
    distances.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(item) = queue.pop_front() {
        for node in connections.get(&item).unwrap() {
            if !distances.contains_key(node) {
                distances.insert(*node, *distances.get(&item).unwrap() + 1);
                queue.push_back(*node);
            }
        }
    }
    distances
}

fn find_row(connections: &HashMap<u32, HashSet<u32>>, start: &u32, next: &u32) -> Vec<u32> {
    let mut row = Vec::new();
    row.push(*start);
    row.push(*next);
    let mut current = next;
    while connections.get(current).unwrap().len() > 2 {
        current = connections
            .get(current)
            .unwrap()
            .iter()
            .find(|node| connections.get(node).unwrap().len() < 4)
            .unwrap();
        row.push(*current);
    }
    row
}

fn adjust_map(map: &mut HashMap<u32, (u32, u32)>, orientation: &[(u32, (u32, u32))], size: u32) {
    let mut dx =
        map.get(&orientation[0].0).unwrap().0 as i32 - map.get(&orientation[1].0).unwrap().0 as i32;
    let mut dy =
        map.get(&orientation[0].0).unwrap().1 as i32 - map.get(&orientation[1].0).unwrap().1 as i32;
    let expected_dx = orientation[0].1.0 as i32 - orientation[1].1.0 as i32;
    let expected_dy = orientation[0].1.1 as i32 - orientation[1].1.1 as i32;
    //println!("({}, {}) ({}, {})", dx, dy, expected_dx, expected_dy);
    if dx == expected_dy || dx + expected_dy == 0 {
        for (_, (x, y)) in &mut *map {
            (*x, *y) = (*y, *x);
        }
        dx = map.get(&orientation[0].0).unwrap().0 as i32
            - map.get(&orientation[1].0).unwrap().0 as i32;
        dy = map.get(&orientation[0].0).unwrap().1 as i32
            - map.get(&orientation[1].0).unwrap().1 as i32;
    }
    if dx + expected_dx == 0 {
        for (_, (x, _)) in &mut *map {
            *x = size - *x;
        }
    }
    if dy + expected_dy == 0 {
        for (_, (_, y)) in &mut *map {
            *y = size - *y;
        }
    }
    let x_adjustment = orientation[0].1.0 as i32 - map.get(&orientation[0].0).unwrap().0 as i32;
    let y_adjustment = orientation[0].1.1 as i32 - map.get(&orientation[0].0).unwrap().1 as i32;
    for (_, (x, y)) in &mut *map {
        *x = (*x as i32 + x_adjustment) as u32;
        *y = (*y as i32 + y_adjustment) as u32;
    }
    println!(
        "Light 1 - Expected: ({}, {}) - Actual: ({}, {})",
        orientation[0].1.0,
        orientation[0].1.1,
        map.get(&orientation[0].0).unwrap().0,
        map.get(&orientation[0].0).unwrap().1
    );
    println!(
        "Light 2 - Expected: ({}, {}) - Actual: ({}, {})",
        orientation[1].1.0,
        orientation[1].1.1,
        map.get(&orientation[1].0).unwrap().0,
        map.get(&orientation[1].0).unwrap().1
    );
    println!(
        "Light 3 - Expected: ({}, {}) - Actual: ({}, {})",
        orientation[2].1.0,
        orientation[2].1.1,
        map.get(&orientation[2].0).unwrap().0,
        map.get(&orientation[2].0).unwrap().1
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1() {
        let input = "7-8
                     6-9,8
                     1-4,6
                     5-7,6,2
                     9-2,4
                     3-1
                     8-3";
        let mut connections = parse_input(input);
        let middle = find_middle(&mut connections);
        assert_eq!(*middle, 6);
    }

    #[test]
    fn part_2() {
        let input = "7-8
                     6-9,8
                     1-4,6
                     5-7,6,2
                     9-2,4
                     3-1
                     8-3";
        let orientation = vec![(1, (11, 20)), (2, (10, 20)), (3, (12, 20))];
        let connections = parse_input(input);
        let corners = find_corners(&connections);
        let (mut map, size) = build_map(&connections, &corners);
        adjust_map(&mut map, &orientation, size);
        assert_eq!(*map.get(&7).unwrap(), (12, 20));
    }
}
