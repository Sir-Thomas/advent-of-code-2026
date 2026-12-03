use std::{collections::HashMap, fs};

fn main() {
    let file = fs::read_to_string("./input/day01").unwrap();

    let ids = file.lines();

    let counts = ids.fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });

    println!("Part 1");

    let mut ranked: Vec<(&str, isize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    let (first, second, third): (isize, isize, isize) = (
        ranked[0].0.parse().unwrap(),
        ranked[1].0.parse().unwrap(),
        ranked[2].0.parse().unwrap(),
    );

    println!("Top 3: {}, {}, {}", first, second, third);
    println!("Answer: {}", first * second * third);
    println!();

    println!("Part 2");

    ranked.reverse();

    let (first, second, third): (isize, isize, isize) = (
        ranked[0].0.parse().unwrap(),
        ranked[1].0.parse().unwrap(),
        ranked[2].0.parse().unwrap(),
    );

    println!("Bottom 3: {}, {}, {}", first, second, third);
    println!("Answer: {}", first * second * third);
    println!();
}
