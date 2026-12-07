use std::collections::HashSet;
use std::fs::read_to_string;
use std::ops::Rem;

#[derive(Debug, Clone)]
enum Instruction {
    AppendDigit(u64),
    MultiplyBy(u64),
    DivideBy(u64),
    ReplaceDigit(u64, u64),
    ConvertToOct,
}

impl Instruction {
    pub fn apply(&self, input: u64) -> u64 {
        match self {
            Instruction::AppendDigit(d) => input * 10 + d,
            Instruction::MultiplyBy(d) => input * d,
            Instruction::DivideBy(d) => input.div_euclid(*d),
            Instruction::ReplaceDigit(from, to) => replace_digits(input, *from, *to),
            Instruction::ConvertToOct => decimal_to_octal(input),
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
            "bksp" => Instruction::DivideBy(10),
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

#[derive(Copy, Clone)]
struct Slot {
    is_visited: bool,
    was_bkcp_used: bool,
    was_divide_used: bool,
    was_forward_instructions_used: bool,
}

impl Slot {
    pub fn empty() -> Self {
        Self {
            is_visited: false,
            was_bkcp_used: false,
            was_divide_used: false,
            was_forward_instructions_used: false,
        }
    }
}

fn solve_part_2(input_type: InputType) -> usize {
    let instructions = parse_input(input_type);

    let divide_ins = instructions
        .iter()
        .find(|ins| match ins {
            Instruction::DivideBy(d) => *d != 10,
            _ => false,
        })
        .unwrap();

    let forward_ins = instructions
        .iter()
        .filter(|ins| !matches!(ins, Instruction::DivideBy(_)))
        .collect::<Vec<_>>();

    // assumption that there is only two backward instruction (it is true for my inputs)
    let mut slots = [Slot::empty(); 9999 + 1];
    slots[0] = Slot {
        is_visited: true,
        was_bkcp_used: true,
        was_divide_used: true,
        was_forward_instructions_used: false,
    };

    let mut current_pos = 0usize;
    while current_pos <= 9999 {
        if !slots[current_pos].is_visited {
            current_pos += 1;
            continue;
        }

        if !slots[current_pos].was_forward_instructions_used {
            for instruction in forward_ins.iter() {
                let result = instruction.apply(current_pos as u64) as usize;
                if result <= 9999 {
                    slots[result].is_visited = true;
                }
            }
            slots[current_pos].was_forward_instructions_used = true;
        }

        let mut i = current_pos;
        while i > 0 {
            if slots[i].was_bkcp_used {
                break;
            }
            slots[i].was_bkcp_used = true;
            slots[i].is_visited = true;

            i = i.div_euclid(10);
        }

        let mut j = current_pos;
        while j > 0 {
            if slots[j].was_divide_used {
                break;
            }

            slots[j].was_divide_used = true;
            slots[j].is_visited = true;

            j = divide_ins.apply(j as u64) as usize;
        }

        if i != current_pos || j != current_pos {
            current_pos = i.min(j);
        } else {
            current_pos += 1;
        }
    }

    // X   X   X       /                   /<
    //                                              v
    // 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 36 | 45...
    // *   *   *       *   *               *        *                                   *

    slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| slot.is_visited)
        .map(|(idx, _)| idx)
        .sum()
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
        let input = InputType::Raw("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 35332647);
    }

    #[test]
    fn part_2() {
        let input = InputType::Raw("[oct] [1->9] [9] [/3] [0->5] [*9] [bksp] [*7] [4]".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 38265882);
    }
}
