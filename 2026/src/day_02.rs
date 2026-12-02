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

fn solve_part_2(path: String) -> u64 {
    _ = parse_input(path);
    todo!()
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
        let answer = solve_part_2("./inputs/input_02_example.txt".to_string());

        assert_eq!(answer, 186276);
    }

    #[test]
    fn part_2() {
        let answer = solve_part_2("./inputs/input_02.txt".to_string());

        assert_eq!(answer, 186276);
    }
}
