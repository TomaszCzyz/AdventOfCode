///! template
use std::fs::read_to_string;

fn parse_input(input_type: InputType) -> Vec<u64> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    input_string
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> usize {
    _ = parse_input(input_type);

    todo!()
}

fn solve_part_2(input_type: InputType) -> usize {
    _ = parse_input(input_type);

    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example() {
        let input = InputType::Raw("examples".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_00.txt".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw("examples".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_00.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }
}
