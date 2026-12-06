use std::{collections::HashSet, fs};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split(' ').map(parse_button).collect()
}

fn parse_button(input: &str) -> Button {
    let mut chars = input.chars().skip(1);
    match chars.next().unwrap() {
        '*' => Button::Multiply(chars.next().unwrap().to_digit(10).unwrap()),
        '/' => Button::Divide(chars.next().unwrap().to_digit(10).unwrap()),
        'o' => Button::Octal,
        'b' => Button::Backspace,
        c => {
            let num1 = c.to_digit(10).unwrap();
            match chars.next().unwrap() {
                '-' => {
                    chars.next();
                    Button::Replace(num1, chars.next().unwrap().to_digit(10).unwrap())
                }
                _ => Button::Append(num1),
            }
        }
    }
}

fn reachable_numbers(current: u32, buttons: &[Button], remaining_presses: u32) -> Vec<u32> {
    if remaining_presses == 0 {
        return vec![current];
    }
    buttons
        .iter()
        .flat_map(|button| {
            let new_value = press(current, button);
            reachable_numbers(new_value, buttons, remaining_presses - 1)
        })
        .collect()
}

fn press(current: u32, button: &Button) -> u32 {
    match button {
        Button::Append(a) => current * 10 + a,
        Button::Multiply(a) => current * a,
        Button::Divide(a) => current / a,
        Button::Replace(a, b) => replace(current, a, b),
        Button::Octal => octal(current),
        Button::Backspace => current / 10,
    }
}

fn infinite_reachable(current: u32, buttons: &[Button], reachable: &mut HashSet<u32>) {
    for button in buttons {
        if let Some(new_value) = checked_press(current, button) {
            if reachable.insert(new_value) {
                infinite_reachable(new_value, buttons, reachable)
            }
        }
    }
}

fn checked_press(current: u32, button: &Button) -> Option<u32> {
    let next = match button {
        Button::Append(a) => current * 10 + a,
        Button::Multiply(a) => current * a,
        Button::Divide(a) => current / a,
        Button::Replace(a, b) => replace(current, a, b),
        Button::Octal => octal(current),
        Button::Backspace => current / 10,
    };
    if next < 10000 { Some(next) } else { None }
}

fn replace(current: u32, a: &u32, b: &u32) -> u32 {
    let string = current.to_string();
    let replaced = string.replace(&a.to_string(), &b.to_string());
    replaced.parse().unwrap()
}

fn octal(current: u32) -> u32 {
    if current == 0 {
        return 0;
    }
    let mut string = String::new();
    let mut acc = current;
    while acc != 0 {
        string.insert_str(0, &(acc % 8).to_string());
        acc /= 8;
    }
    string.parse().unwrap()
}

fn main() {
    let input = fs::read_to_string("./input/day05").unwrap();
    let buttons = parse_input(&input);
    let reachable_numbers = reachable_numbers(0, &buttons, 3)
        .into_iter()
        .collect::<HashSet<_>>();
    let result: u32 = reachable_numbers.iter().sum();
    println!("Part 1: {}", result);
    let mut infinitely_reachable_numbers = HashSet::new();
    infinite_reachable(0, &buttons, &mut infinitely_reachable_numbers);
    let result: u32 = infinitely_reachable_numbers.iter().sum();
    println!("Part 2: {}", result);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn append_test() {
        assert_eq!(9, press(0, &Button::Append(9)));
    }

    #[test]
    fn append_test_2() {
        assert_eq!(59, press(5, &Button::Append(9)));
    }

    #[test]
    fn multiply_test() {
        assert_eq!(10, press(5, &Button::Multiply(2)));
    }

    #[test]
    fn divide_test() {
        assert_eq!(3, press(9, &Button::Divide(3)));
    }

    #[test]
    fn divide_rounding_test() {
        assert_eq!(2, press(5, &Button::Divide(2)));
    }

    #[test]
    fn replace_test() {
        assert_eq!(33053, press(93059, &Button::Replace(9, 3)));
    }

    #[test]
    fn octal_test() {
        assert_eq!(173, press(123, &Button::Octal));
        assert_eq!(255, press(173, &Button::Octal));
    }

    #[test]
    fn backspace_test() {
        assert_eq!(2, press(26, &Button::Backspace));
        assert_eq!(0, press(2, &Button::Backspace));
    }

    #[test]
    fn button_parse() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse_input(input);
        let buttons_expected = vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        ];
        assert_eq!(buttons_expected, buttons);
    }

    #[test]
    fn test() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse_input(input);
        let reachable_numbers = reachable_numbers(0, &buttons, 3)
            .into_iter()
            .collect::<HashSet<_>>();
        let sum: u32 = reachable_numbers.iter().sum();
        assert_eq!(sum, 4268);
    }

    #[test]
    fn test_2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = parse_input(input);
        let mut infinitely_reachable_numbers = HashSet::new();
        infinite_reachable(0, &buttons, &mut infinitely_reachable_numbers);
        let sum: u32 = infinitely_reachable_numbers.iter().sum();
        assert_eq!(sum, 35332647);
    }
}
