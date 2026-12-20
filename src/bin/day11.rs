use std::fs;

enum Operation {
    Plus,
    Minus,
}

#[derive(Clone, Copy)]
enum Condition {
    GreaterThan(i64),
    LessThan(i64),
}

struct Instruction {
    operation: Operation,
    immediate: i64,
    condition: Option<Condition>,
}

fn main() {
    let input = fs::read_to_string("./input/day11").unwrap();
    let instructions = parse_input(&input);
    let result = run_instructions(2026, &instructions);
    println!("Result: {}", result);
}

fn run_instructions(start: i64, instructions: &[Instruction]) -> i64 {
    instructions
        .iter()
        .fold(start, |acc, instruction| run_instruction(acc, instruction))
}

fn run_instruction(acc: i64, instruction: &Instruction) -> i64 {
    if !check_conditions(acc, instruction) {
        return acc;
    }
    match instruction.operation {
        Operation::Minus => instruction.immediate - acc,
        Operation::Plus => acc + instruction.immediate,
    }
}

fn check_conditions(acc: i64, instruction: &Instruction) -> bool {
    match instruction.condition {
        None => true,
        Some(Condition::GreaterThan(val)) => acc > val,
        Some(Condition::LessThan(val)) => acc < val,
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(|line| {
            let mut instruction = Instruction {
                operation: Operation::Plus,
                immediate: 0,
                condition: None,
            };
            let parts: Vec<_> = line.trim().split(" ").collect();
            match parts[3] {
                "+" => instruction.immediate = parts[4].parse().unwrap(),
                "-" => {
                    instruction.operation = Operation::Minus;
                    instruction.immediate = parts[2].parse().unwrap();
                }
                _ => panic!(
                    "Failed to parse instruction: {},\nInvalid operation: {}",
                    line, parts[3]
                ),
            }
            if parts.len() > 5 {
                instruction.condition = match parts[7] {
                    "<" => Some(Condition::LessThan(parts[8].parse().unwrap())),
                    ">" => Some(Condition::GreaterThan(parts[8].parse().unwrap())),
                    _ => panic!(
                        "Failed to parse instruction: {},\nInvalid condition: {}",
                        line, parts[7]
                    ),
                };
            }
            instruction
        })
        .collect()
}

fn print_instructions(instructions: Vec<Instruction>) -> String {
    instructions
        .iter()
        .map(|instruction| {
            format!(
                "acc = {}{}\n",
                print_operation(instruction),
                print_condition(instruction)
            )
        })
        .collect()
}

fn print_operation(instruction: &Instruction) -> String {
    match instruction.operation {
        Operation::Plus => format!("acc + {}", instruction.immediate),
        Operation::Minus => format!("{} - acc", instruction.immediate),
    }
}

fn print_condition(instruction: &Instruction) -> String {
    if let Some(condition) = instruction.condition {
        match condition {
            Condition::GreaterThan(val) => format!(" if acc > {}", val),
            Condition::LessThan(val) => format!(" if acc < {}", val),
        }
    } else {
        "".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
        ";

    #[test]
    fn parsing_test() {
        let instructions = parse_input(INPUT);
        let trimmed_input: String = INPUT
            .trim()
            .lines()
            .map(|line| line.trim().to_owned() + "\n")
            .collect();
        assert_eq!(trimmed_input, print_instructions(instructions));
    }

    #[test]
    fn part1() {
        let start = 2026;
        let instructions = parse_input(INPUT);
        let result = run_instructions(start, &instructions);
        assert_eq!(result, 3545);
    }
}
