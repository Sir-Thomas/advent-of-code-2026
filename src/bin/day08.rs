use std::fs;

fn main() {
    let input = fs::read_to_string("./input/day08").unwrap();
    let (seed, start, len) = parse_input(&input);
    let password = get_password(&seed, start, len);
    println!("{}", password);
    let password = get_password_optimized(&seed, start + 100000000000000, len);
    println!("{}", password);
}

fn parse_input(string: &str) -> (String, usize, usize) {
    let mut lines = string.trim().lines();
    let seed = lines.next().unwrap().trim().chars().skip(6).collect();
    let start = lines
        .next()
        .unwrap()
        .trim()
        .chars()
        .skip(16)
        .collect::<String>()
        .parse()
        .unwrap();
    let len = lines
        .next()
        .unwrap()
        .trim()
        .chars()
        .skip(17)
        .collect::<String>()
        .parse()
        .unwrap();
    (seed, start, len)
}

fn get_password(string: &str, start: usize, len: usize) -> String {
    let extended_string = extend_to(string, start + len);
    extended_string.chars().skip(start - 1).take(len).collect()
}

fn extend_to(string: &str, target_size: usize) -> String {
    let mut string = string.to_owned();
    for i in 1.. {
        if string.len() >= target_size {
            break;
        }
        string = extend(&string, i);
    }
    string
}

fn extend(string: &str, len: usize) -> String {
    let add: String = string
        .chars()
        .skip(len - 1)
        .take(len)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    string.to_owned() + &add
}

fn get_password_optimized(string: &str, start: usize, len: usize) -> String {
    (start..start + len).map(|i| char_at(string, i)).collect()
}

fn char_at(string: &str, index: usize) -> char {
    // This would need to be a function that takes an index, does some calculation on it, and
    // determines which character from the original string ends up at that index. I might come back
    // to this later, but I'm skipping it for now.
    '4'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input = "
            Seed: abcde
            Password start: 60
            Password length: 8
            ";
        let (seed, start, len) = parse_input(input);
        let output = get_password(&seed, start, len);
        assert_eq!(output, "dceacbed");
    }

    #[test]
    fn optimized() {
        let input = "
            Seed: abcde
            Password start: 60
            Password length: 8
            ";
        let (seed, start, len) = parse_input(input);
        let output = get_password_optimized(&seed, start, len);
        assert_eq!(output, "dceacbed");
    }

    #[test]
    fn part2() {
        let input = "
            Seed: abcde
            Password start: 60
            Password length: 8
            ";
        let (seed, start, len) = parse_input(input);
        let output = get_password_optimized(&seed, start + 100000000000000, len);
        assert_eq!(output, "edebcaac");
    }
}
