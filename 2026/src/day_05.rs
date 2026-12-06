use std::collections::HashSet;
///! template
use std::fs::read_to_string;
use std::ops::Rem;

#[derive(Debug, Clone)]
enum Instruction {
    AppendDigit(u64),
    MultiplyBy(u64),
    DivideBy(u64),
    ReplaceDigit(u64, u64),
    ConvertToOct,
    RemoveLastDigit,
}

impl Instruction {
    pub fn apply(&self, input: u64) -> u64 {
        match self {
            Instruction::AppendDigit(d) => input * 10 + d,
            Instruction::MultiplyBy(d) => input * d,
            Instruction::DivideBy(d) => input.div_euclid(*d),
            Instruction::ReplaceDigit(from, to) => replace_digits(input, *from, *to),
            Instruction::ConvertToOct => decimal_to_octal(input),
            Instruction::RemoveLastDigit => input.div_euclid(10),
        }
    }
}

fn replace_digits(input: u64, from: u64, to: u64) -> u64 {
    let mut divider = 10;
    while input.div_euclid(divider) > 0 {
        divider *= 10;
    }
    divider /= 10;

    let mut result = 0;
    let mut input_copy = input;
    while divider >= 1 {
        let left_most_digit = input_copy.div_euclid(divider);

        let new = if left_most_digit == from {
            divider * to
        } else {
            divider * left_most_digit
        };

        result += new;
        input_copy -= divider * left_most_digit;
        divider /= 10
    }
    result
}
fn decimal_to_octal(input: u64) -> u64 {
    let mut bits = Vec::new();
    let mut decimal = input;
    while decimal > 0 {
        let rem = decimal.rem(2);
        bits.insert(0, rem);
        decimal = decimal.div_euclid(2);
    }

    let i = bits.len().rem(3);
    let padding_len = if i == 0 { 0 } else { 3 - i };
    for _ in 0..padding_len {
        bits.insert(0, 0);
    }

    let mut octal = 0;
    let mut multiplier = 1;
    for chunk in bits.chunks(3).rev() {
        let octal_value = chunk[0] * 4 + chunk[1] * 2 + chunk[2] * 1;
        octal += octal_value * multiplier;
        multiplier *= 10;
    }

    octal
}

fn parse_input(input_type: InputType) -> Vec<Instruction> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    input_string
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .map(|part| part.trim_start_matches('[').trim_end_matches(']'))
        .map(|line| match line {
            "bksp" => Instruction::RemoveLastDigit,
            "oct" => Instruction::ConvertToOct,
            _ => match line.chars().count() {
                1 => Instruction::AppendDigit(line.parse().unwrap()),
                2 => match line.chars().next().unwrap() {
                    '*' => Instruction::MultiplyBy(
                        line.chars()
                            .skip(1)
                            .next()
                            .unwrap()
                            .to_string()
                            .parse()
                            .unwrap(),
                    ),
                    '/' => Instruction::DivideBy(
                        line.chars()
                            .skip(1)
                            .next()
                            .unwrap()
                            .to_string()
                            .parse()
                            .unwrap(),
                    ),
                    _ => unreachable!(),
                },
                4 => Instruction::ReplaceDigit(
                    line.chars().next().unwrap().to_string().parse().unwrap(),
                    line.chars()
                        .rev()
                        .next()
                        .unwrap()
                        .to_string()
                        .parse()
                        .unwrap(),
                ),
                _ => unreachable!(),
            },
        })
        .collect()
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> u64 {
    let instructions = parse_input(input_type);
    println!("{:?}", instructions);

    // let start_digits = instructions
    //     .iter()
    //     .filter_map(|ins| match ins {
    //         Instruction::AppendDigit(d) => Some(d),
    //         _ => None,
    //     })
    //     .copied()
    //     .collect::<Vec<_>>();
    // let mut numbers = HashSet::<u64>::from_iter(start_digits.iter().cloned());

    let mut numbers = HashSet::<u64>::new();

    for ins_first in instructions.iter().cloned() {
        for ins_second in instructions.iter().cloned() {
            for ins_third in instructions.iter().cloned() {
                let number = ins_third.apply(ins_second.apply(ins_first.apply(0)));
                println!(
                    "{}: {:?} {:?} {:?}",
                    number, ins_first, ins_second, ins_third
                );
                numbers.insert(number);
            }
        }
    }

    numbers.iter().sum()
}

fn solve_part_2(input_type: InputType) -> usize {
    _ = parse_input(input_type);

    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn decimal_to_octal_test() {
        let result = decimal_to_octal(71);
        assert_eq!(result, 107);
    }

    #[test]
    fn replace_digits_test() {
        let result = replace_digits(123, 1, 9);
        assert_eq!(result, 923);

        let result = replace_digits(142312991, 1, 9);
        assert_eq!(result, 942392999);
    }

    #[test]
    fn part_1_example() {
        let input = InputType::Raw("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string());
        let answer = solve_part_1(input);
        // 18351 <- to0 low
        // 39230 <- too high
        assert_eq!(answer, 4268);
    }

    #[test]
    fn part_1() {
        let input = InputType::Raw("[oct] [1->9] [9] [/3] [0->5] [*9] [bksp] [*7] [4]".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 25445);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw("examples".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_2() {
        let input = InputType::Raw("[oct] [1->9] [9] [/3] [0->5] [*9] [bksp] [*7] [4]".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }
}
