use std::fs;

struct Test {
    input: &'static str,
    answer: usize,
}

const TESTS: [Test; 10] = [
    Test {
        input: "#...#
                .....
                .....
                .....
                #...#",
        answer: 1,
    },
    Test {
        input: ".#..#
                .....
                .....
                .#..#
                .....",
        answer: 1,
    },
    Test {
        input: ".....
                .....
                .##..
                .##..
                .....",
        answer: 1,
    },
    Test {
        input: "#.###
                .##.#
                ##.##
                .#.#.
                .##.#",
        answer: 1,
    },
    Test {
        input: "#..#
                .##.
                .##.
                #..#",
        answer: 2,
    },
    Test {
        input: "#...#
                .....
                ..#.#
                .....
                #.#.#",
        answer: 2,
    },
    Test {
        input: "#...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#",
        answer: 2,
    },
    Test {
        input: ".##..
                .##.#
                .....
                #.##.
                ..##.",
        answer: 2,
    },
    Test {
        input: "#.#.#
                .....
                #.#.#
                .....
                #.#.#",
        answer: 5,
    },
    Test {
        input: "#####
                #####
                #####
                #####
                #####",
        answer: 30,
    },
];

const ROTATION_TESTS: [Test; 8] = [
    Test {
        input: "#...#
                .....
                .....
                .....
                #...#",
        answer: 1,
    },
    Test {
        input: ".#...
                ....#
                .....
                #....
                ...#.",
        answer: 1,
    },
    Test {
        input: "..#..
                .....
                #...#
                .....
                ..#..",
        answer: 1,
    },
    Test {
        input: "....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....",
        answer: 1,
    },
    Test {
        input: "#..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#",
        answer: 6,
    },
    Test {
        input: "..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..",
        answer: 6,
    },
    Test {
        input: "#.###
                .##.#
                ##.##
                .#.#.
                .##.#",
        answer: 5,
    },
    Test {
        input: "#######
                #######
                #######
                #######
                #######
                #######
                #######",
        answer: 196,
    },
];

fn main() {
    let input = fs::read_to_string("./input/day03").unwrap();

    for (i, test) in TESTS.iter().enumerate() {
        let forest = read_input(test.input);
        let total = total_squares(&forest);
        assert_eq!(total, test.answer, "Test: {} failed", i);
    }

    let forest = read_input(&input);
    let total = total_squares(&forest);
    println!("Part 1 total squares: {}", total);

    for (i, test) in ROTATION_TESTS.iter().enumerate() {
        let forest = read_input(test.input);
        let total = total_rotated_squares(&forest);
        assert_eq!(total, test.answer, "Test: {} failed", i);
    }

    let total = total_rotated_squares(&forest);
    println!("Part 2 total rotated squares: {}", total);
}

fn read_input(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => panic!("invalid character: {}", c),
                })
                .collect()
        })
        .collect()
}

#[allow(dead_code)]
fn print_map(map: &Vec<Vec<bool>>) {
    for row in map {
        for tree in row {
            if *tree {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

fn total_squares(forest: &Vec<Vec<bool>>) -> usize {
    let mut total = 0;
    for (y, row) in forest.iter().enumerate() {
        for (x, tree) in row.iter().enumerate() {
            if *tree {
                total += find_second_corner(forest, x, y);
            }
        }
    }
    total
}

fn find_second_corner(forest: &Vec<Vec<bool>>, x: usize, y: usize) -> usize {
    let mut total = 0;
    let row = &forest[y];
    for size in 1..row.len() - x {
        if row[x + size] {
            total += check_remaining_corners(forest, x, y, size);
        }
    }
    total
}

fn check_remaining_corners(forest: &Vec<Vec<bool>>, x: usize, y: usize, size: usize) -> usize {
    if y + size >= forest.len() {
        0
    } else if forest[y + size][x] && forest[y + size][x + size] {
        1
    } else {
        0
    }
}

fn total_rotated_squares(forest: &Vec<Vec<bool>>) -> usize {
    let mut total = 0;
    for (y, row) in forest.iter().enumerate() {
        for (x, tree) in row.iter().enumerate() {
            if *tree {
                total += find_second_corner_rotated(forest, x, y);
            }
        }
    }
    total
}

fn find_second_corner_rotated(forest: &Vec<Vec<bool>>, x: usize, y: usize) -> usize {
    let mut total = 0;
    for y_size in 0..forest.len() - y {
        let row = &forest[y + y_size];
        for x_size in 1..row.len() - x {
            if row[x + x_size] {
                total += check_remaining_corners_rotated(forest, x, y, x_size, y_size);
            }
        }
    }
    total
}

fn check_remaining_corners_rotated(
    forest: &Vec<Vec<bool>>,
    x: usize,
    y: usize,
    x_size: usize,
    y_size: usize,
) -> usize {
    if y + y_size + x_size >= forest.len() || x < y_size {
        0
    } else if forest[y + x_size][x - y_size] && forest[y + x_size + y_size][x + x_size - y_size] {
        1
    } else {
        0
    }
}
