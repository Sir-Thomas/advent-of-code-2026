use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            'r' => Self::Red,
            _ => panic!("Invalid Color: {:?}", c),
        }
    }
}

fn main() {
    let file = fs::read_to_string("./input/day02").unwrap();
    let mut colors: Vec<_> = file
        .chars()
        .filter(|c| c != &'\n')
        .map(Color::from)
        .collect();

    let test1: Vec<_> = "roygbv".chars().map(Color::from).collect();
    let result = test1.iter().fold((Color::Red, 0), fold_inner);
    assert_eq!(11, result.1);

    let test2: Vec<_> = "vbgyor".chars().map(Color::from).collect();
    let result = test2.iter().fold((Color::Red, 0), fold_inner);
    assert_eq!(30, result.1);

    let test3: Vec<_> = "vvvvvv".chars().map(Color::from).collect();
    let result = test3.iter().fold((Color::Red, 0), fold_inner);
    assert_eq!(35, result.1);

    let result = colors.iter().fold((Color::Red, 0), fold_inner);
    println!("Total spaces moved: {}", result.1);

    println!("Part 2");

    colors.sort_by(|a, b| b.cmp(a));
    let result = colors.iter().fold((Color::Red, 0), fold_inner);
    println!("Total spaces moved: {}", result.1);
}

fn spaces_moved(start: Color, end: &Color) -> isize {
    let spaces = (*end as isize - start as isize).rem_euclid(6);
    if spaces == 0 { 6 } else { spaces }
}

fn fold_inner(
    (current_color, current_distance): (Color, isize),
    next_color: &Color,
) -> (Color, isize) {
    let next_distance = current_distance + spaces_moved(current_color, next_color);
    (*next_color, next_distance)
}
