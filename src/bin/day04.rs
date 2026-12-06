#![allow(dead_code)]
use std::fs;

struct Test {
    barcode: &'static str,
    answer: usize,
}

const TESTS: [Test; 6] = [
    Test {
        barcode: "rgbrgbrgbr",
        answer: 3,
    },
    Test {
        barcode: "?rv",
        answer: 2,
    },
    Test {
        barcode: "o??v???y",
        answer: 5,
    },
    Test {
        barcode: "??bg?v??",
        answer: 4,
    },
    Test {
        barcode: "??b?????",
        answer: 1,
    },
    Test {
        barcode: "???",
        answer: 1,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Red,
}

fn main() {
    let file = fs::read_to_string("./input/day04").unwrap();

    for (i, test) in TESTS.iter().enumerate() {
        let barcode = parse_barcode(test.barcode);
        let total = minimum_instructions(&barcode);
        assert_eq!(
            total, test.answer,
            "Test {} failed, calculated: {}, correct answer: {}",
            i, total, test.answer
        )
    }

    let total: usize = file
        .lines()
        .map(|line| minimum_instructions(&parse_barcode(line)))
        .sum();
    println!("Part 1 Total: {}", total);

    let barcode: Vec<_> = file.lines().flat_map(parse_barcode).collect();
    let total = minimum_instructions(&barcode);
    println!("Part 2 Total: {}", total);
}

fn parse_barcode(input: &str) -> Vec<Option<Color>> {
    input
        .chars()
        .map(|c| match c {
            '?' => None,
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => panic!("Invalid Color: {:?}", c),
        })
        .collect()
}

fn minimum_instructions_old(barcode: &Vec<Option<Color>>) -> usize {
    (1..barcode.len())
        .find(|&i| check(barcode, i))
        .unwrap_or(barcode.len())
}

fn check_old(barcode: &Vec<Option<Color>>, len: usize) -> bool {
    (0..len).all(|i| {
        let find_color = barcode.iter().skip(i).step_by(len).find(|&c| *c != None);
        if let Some(color) = find_color {
            barcode
                .iter()
                .skip(i)
                .step_by(len)
                .all(|c| *c == None || c == color)
        } else {
            true
        }
    })
}

fn minimum_instructions(barcode: &[Option<Color>]) -> usize {
    (1..barcode.len())
        .find(|&i| check(barcode, i))
        .unwrap_or(barcode.len())
}

fn check(barcode: &[Option<Color>], len: usize) -> bool {
    (0..len).all(|i| {
        let mut group = barcode.iter().skip(i).step_by(len).flatten();
        group.next().is_none_or(|color| group.all(|c| c == color))
    })
}
