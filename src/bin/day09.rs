use std::{fmt::Debug, fs};

#[derive(Clone, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
}

#[derive(Clone, PartialEq, Eq)]
struct Board {
    size: usize,
    grid: Vec<Vec<Tile>>,
}

impl From<&str> for Board {
    fn from(string: &str) -> Self {
        let grid: Vec<Vec<Tile>> = string
            .trim()
            .lines()
            .map(|line| {
                line.trim()
                    .chars()
                    .map(|char| match char {
                        '#' => Tile::Obstruction,
                        '.' => Tile::Damaged,
                        '|' => Tile::Vertical,
                        '-' => Tile::Horizontal,
                        'F' => Tile::F,
                        '7' => Tile::Seven,
                        'L' => Tile::L,
                        'J' => Tile::J,
                        c => panic!("Invalid Input: {}", c),
                    })
                    .collect()
            })
            .collect();
        let size = grid.len();
        assert!(grid.iter().all(|line| line.len() == size));
        Self { size, grid }
    }
}

impl Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            for tile in row {
                let char = match tile {
                    Tile::Obstruction => '#',
                    Tile::Damaged => '.',
                    Tile::Vertical => '|',
                    Tile::Horizontal => '-',
                    Tile::F => 'F',
                    Tile::Seven => '7',
                    Tile::L => 'L',
                    Tile::J => 'J',
                };
                write!(f, "{}", char)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() {
    let input = fs::read_to_string("./input/day09").unwrap();
    let board = Board::from(input.as_str());
    let board = fill(board);
    println!("{}", print_time(&board));
}

fn print_time(board: &Board) -> usize {
    board
        .grid
        .iter()
        .enumerate()
        .map(|(row, line)| {
            line.iter()
                .enumerate()
                .map(|(column, tile)| {
                    (1 + row + column * 1000)
                        * match tile {
                            Tile::Vertical => 2,
                            Tile::Horizontal => 3,
                            Tile::F => 5,
                            Tile::Seven => 7,
                            Tile::L => 11,
                            Tile::J => 13,
                            _ => 0,
                        }
                })
                .sum::<usize>()
        })
        .sum()
}

fn fill(mut board: Board) -> Board {
    while add_tile(&mut board) {}
    board
}

fn add_tile(board: &mut Board) -> bool {
    let cloned_board = board.clone();
    for (y, row) in board.grid.iter_mut().enumerate() {
        for (x, tile) in row.iter_mut().enumerate() {
            if *tile != Tile::Damaged {
                continue;
            }
            if let Some(new_tile) = check_damaged(&cloned_board, x, y) {
                *tile = new_tile;
                return true;
            }
        }
    }
    false
}

fn check_damaged(board: &Board, x: usize, y: usize) -> Option<Tile> {
    let up = check_up(board, x, y);
    let down = check_down(board, x, y);
    let left = check_left(board, x, y);
    let right = check_right(board, x, y);
    match (up, down, left, right) {
        (false, false, true, true) => return Some(Tile::Horizontal),
        (true, true, false, false) => return Some(Tile::Vertical),
        (false, true, false, true) => return Some(Tile::F),
        (false, true, true, false) => return Some(Tile::Seven),
        (true, false, false, true) => return Some(Tile::L),
        (true, false, true, false) => return Some(Tile::J),
        _ => {}
    }
    let up = must_up(board, x, y);
    let down = must_down(board, x, y);
    let left = must_left(board, x, y);
    let right = must_right(board, x, y);
    match (up, down, left, right) {
        (false, false, true, true) => return Some(Tile::Horizontal),
        (true, true, false, false) => return Some(Tile::Vertical),
        (false, true, false, true) => return Some(Tile::F),
        (false, true, true, false) => return Some(Tile::Seven),
        (true, false, false, true) => return Some(Tile::L),
        (true, false, true, false) => return Some(Tile::J),
        _ => {}
    }
    None
}

fn check_up(board: &Board, x: usize, y: usize) -> bool {
    if y == 0 {
        return false;
    }
    match board.grid[y - 1][x] {
        Tile::Obstruction | Tile::Horizontal | Tile::L | Tile::J => false,
        Tile::Damaged | Tile::Vertical | Tile::F | Tile::Seven => true,
    }
}

fn check_down(board: &Board, x: usize, y: usize) -> bool {
    if y == board.size - 1 {
        return false;
    }
    match board.grid[y + 1][x] {
        Tile::Obstruction | Tile::Horizontal | Tile::F | Tile::Seven => false,
        Tile::Damaged | Tile::Vertical | Tile::L | Tile::J => true,
    }
}

fn check_left(board: &Board, x: usize, y: usize) -> bool {
    if x == 0 {
        return false;
    }
    match board.grid[y][x - 1] {
        Tile::Obstruction | Tile::Vertical | Tile::Seven | Tile::J => false,
        Tile::Damaged | Tile::Horizontal | Tile::F | Tile::L => true,
    }
}

fn check_right(board: &Board, x: usize, y: usize) -> bool {
    if x == board.size - 1 {
        return false;
    }
    match board.grid[y][x + 1] {
        Tile::Obstruction | Tile::Vertical | Tile::F | Tile::L => false,
        Tile::Damaged | Tile::Horizontal | Tile::Seven | Tile::J => true,
    }
}

fn must_up(board: &Board, x: usize, y: usize) -> bool {
    if y == 0 {
        return false;
    }
    match board.grid[y - 1][x] {
        Tile::Obstruction | Tile::Damaged | Tile::Horizontal | Tile::L | Tile::J => false,
        Tile::Vertical | Tile::F | Tile::Seven => true,
    }
}

fn must_down(board: &Board, x: usize, y: usize) -> bool {
    if y == board.size - 1 {
        return false;
    }
    match board.grid[y + 1][x] {
        Tile::Obstruction | Tile::Damaged | Tile::Horizontal | Tile::F | Tile::Seven => false,
        Tile::Vertical | Tile::L | Tile::J => true,
    }
}

fn must_left(board: &Board, x: usize, y: usize) -> bool {
    if x == 0 {
        return false;
    }
    match board.grid[y][x - 1] {
        Tile::Obstruction | Tile::Damaged | Tile::Vertical | Tile::Seven | Tile::J => false,
        Tile::Horizontal | Tile::F | Tile::L => true,
    }
}

fn must_right(board: &Board, x: usize, y: usize) -> bool {
    if x == board.size - 1 {
        return false;
    }
    match board.grid[y][x + 1] {
        Tile::Obstruction | Tile::Damaged | Tile::Vertical | Tile::F | Tile::L => false,
        Tile::Horizontal | Tile::Seven | Tile::J => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_time_test() {
        let input = "
            F-7
            |#|
            L-J
            ";
        let board = input.into();
        assert_eq!(50104, print_time(&board));
    }

    #[test]
    fn debug() {
        let input = "
            F-7
            |#|
            L-J
            ";
        let board = Board::from(input);
        let clean_input = input
            .trim()
            .lines()
            .map(|line| line.trim().to_owned() + "\n")
            .collect::<String>();
        assert_eq!(clean_input, format!("{:?}", board));
    }

    #[test]
    fn fill_small_grid() {
        let input = "
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#..
        ";
        let output = "
            F-7#F7
            L.....
            F..JF.
            L..7..
            F.....
            L-J#LJ
        ";
        let board = Board::from(input);
        let board = fill(board);
        let output_board = Board::from(output);
        assert_eq!(board, output_board);
    }

    #[test]
    fn fill_large_grid() {
        let input = "
            ..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........
        ";
        let output = "
            F7F-.....7
            |||F..|L..
            ..||FJL-..
            ...LJF-..J
            L..7#L..-7
            F..JF-.F7|
            |F7#L..|||
            |||F...JLJ
            ||||..---7
            LJLJL----J
        ";
        let board = Board::from(input);
        let board = fill(board);
        let output_board = Board::from(output);
        assert_eq!(board, output_board);
    }

    #[test]
    fn part1() {
        let input = "
            ..........
            .|.F..|...
            ..|....-..
            ...L.F-..J
            L...#...-.
            .....-...|
            ..7#L..|..
            |.........
            ..||..-.-.
            ..........
        ";
        let board = Board::from(input);
        let board = fill(board);
        let print_time = print_time(&board);
        assert_eq!(print_time, 1853455);
    }
}
