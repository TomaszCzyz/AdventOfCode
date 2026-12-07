use std::collections::HashMap;
///! template
use std::fs::read_to_string;
use std::string::ToString;

#[derive(Debug)]
enum Instruction {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

fn parse_input(input_type: InputType) -> HashMap<String, Instruction> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    let mut ins = HashMap::new();

    input_string.lines().for_each(|line| {
        let chars = line.chars();
        let node = chars.take_while(|c| *c != ' ').collect::<String>();
        let without_node = line.chars().skip(node.len() + 1).collect::<String>();

        let i = if without_node.starts_with("is at") {
            let split = without_node
                .chars()
                .skip("is at ".len())
                .collect::<String>()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>();

            Instruction::At(split[0], split[1])
        } else if without_node.starts_with("is between") {
            let string = without_node
                .chars()
                .skip("is between ".len())
                .collect::<String>();
            let split = string.split(' ').collect::<Vec<_>>();

            Instruction::Between(split[0].to_string(), split[2].to_string())
        } else {
            // "is"
            let from_node = without_node
                .chars()
                .skip_while(|c| *c != 'm')
                .skip(2)
                .collect::<String>();

            let split = without_node
                .chars()
                .skip("is ".len())
                .take_while(|c| *c != ' ')
                .collect::<String>()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>();

            Instruction::From(split[0], split[1], from_node)
        };

        ins.insert(node, i);
    });

    ins
}

enum InputType {
    FilePath(String),
    Raw(String),
}

const SHOVEL: &str = "SHOVEL";

fn solve_part_1(input_type: InputType) -> usize {
    let instructions = parse_input(input_type);

    println!("instructions[SHOVEL] {:?}", instructions[SHOVEL]);

    let mut adj_matrix = HashMap::<String, Vec<String>>::new();

    for (from, to_ins) in instructions {
        match to_ins {
            Instruction::At(_, _) => {}
            Instruction::From(_, _, node) => {
                adj_matrix.insert(from, vec![node]);
            }
            Instruction::Between(node_1, node_2) => {
                adj_matrix.insert(from, vec![node_1, node_2]);
            }
        }
    }

    // let is_at_ins = instructions
    //     .iter()
    //     .filter(|ins| matches!(ins, Instruction::At(_, _)))
    //     .collect::<Vec<_>>();

    // println!("{:?}", instructions);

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
        let input = InputType::Raw(
            "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_07.txt".to_string());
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
        let input = InputType::FilePath("./inputs/input_07.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }
}
