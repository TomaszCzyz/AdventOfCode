use std::collections::HashMap;
use std::fs::read_to_string;

const RED: u8 = 0;
const ORANGE: u8 = 1;
const YELLOW: u8 = 2;
const GREEN: u8 = 3;
const BLUE: u8 = 4;
const VIOLET: u8 = 5;

const SEQUENCE: [u8; 6] = [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET];
const SEQUENCE_COUNT: usize = 6;

type Instructions = Vec<u8>;

fn parse_input(instructions_string: String) -> Instructions {
    instructions_string
        .chars()
        .map(|c| match c {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            _ => panic!(),
        })
        .collect()
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> usize {
    let instructions_string = match input_type {
        InputType::FilePath(path) => read_to_string(path)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .to_string(),
        InputType::Raw(input_string) => input_string,
    };

    let instructions = parse_input(instructions_string);

    let mut curr_position = 0;
    for instruction in instructions {
        curr_position += find_distance_to_next(curr_position, instruction) as usize;
    }

    curr_position
}

fn find_distance_to_next(current_pos: usize, instruction: u8) -> u8 {
    let current_instruction = (current_pos % SEQUENCE_COUNT) as u8;

    //     v  <-4->  *
    // r o y g b v | r o y g b v
    // 0 1 2 3 4 5 | 6 7 8 9

    if instruction <= current_instruction {
        instruction + 6 - current_instruction
    } else {
        instruction - current_instruction
    }
}

fn solve_part_2(input_type: InputType) -> usize {
    let instructions_string = match input_type {
        InputType::FilePath(path) => read_to_string(path)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .to_string(),
        InputType::Raw(input_string) => input_string,
    };

    let instructions = parse_input(instructions_string.clone());

    let mut instructions_counts = HashMap::<u8, usize>::new();
    instructions.iter().for_each(|&instruction| {
        instructions_counts
            .entry(instruction)
            .and_modify(|e| *e = *e + 1)
            .or_insert(1);
    });

    let optimal_sequence = [RED, VIOLET, BLUE, GREEN, YELLOW, ORANGE];

    let mut instructions_compressed = Vec::new();
    for instruction in optimal_sequence {
        if instructions_counts.contains_key(&instruction) {
            instructions_compressed.push(instruction);
        }
    }

    let mut curr_position = 0;
    for instruction in instructions_compressed {
        let dist = find_distance_to_next(curr_position, instruction) as usize;
        curr_position += dist;
    }

    curr_position + instructions_counts.values().map(|c| *c - 1).sum::<usize>() * SEQUENCE_COUNT
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example_1() {
        let input_type = InputType::Raw("obbvb".into());
        let answer = solve_part_1(input_type);
        assert_eq!(answer, 16);

        let input_type = InputType::Raw("roygbv".into());
        let answer = solve_part_1(input_type);
        assert_eq!(answer, 11);

        let input_type = InputType::Raw("vbgyor".into());
        let answer = solve_part_1(input_type);
        assert_eq!(answer, 30);

        let input_type = InputType::Raw("vvvvvv".into());
        let answer = solve_part_1(input_type);
        assert_eq!(answer, 35);
    }

    #[test]
    fn part_1() {
        let input_type = InputType::FilePath("./inputs/input_02.txt".into());
        let answer = solve_part_1(input_type);

        assert_eq!(answer, 3714);
    }

    #[test]
    fn part_2_example() {
        let input_type = InputType::Raw("rybryb".into());
        let answer = solve_part_2(input_type);
        assert_eq!(answer, 32);

        let input_type = InputType::Raw("vrvbvg".into());
        let answer = solve_part_2(input_type);
        assert_eq!(answer, 33);

        let input_type = InputType::Raw("groovyyoyo".into());
        let answer = solve_part_2(input_type);
        assert_eq!(answer, 55);

        let input_type = InputType::Raw("roygbvroygbvroygbv".into());
        let answer = solve_part_2(input_type);
        assert_eq!(answer, 103);
    }

    #[test]
    fn part_2() {
        let input_type = InputType::FilePath("./inputs/input_02.txt".into());
        let answer = solve_part_2(input_type);

        assert_eq!(answer, 6097);
    }
}
