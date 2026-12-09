use std::collections::{HashMap, VecDeque};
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

fn solve_part_1(input_type: InputType) -> String {
    let instructions = parse_input(input_type);

    let mut nodes_in_order = Vec::<String>::new();
    let mut queue = VecDeque::<String>::new();

    let mut current_node = SHOVEL.to_string();
    loop {
        nodes_in_order.push(current_node.clone());

        let current_ins = &instructions[&current_node];
        match current_ins {
            Instruction::At(_, _) => {}
            Instruction::From(_, _, n) => {
                queue.push_back(n.clone());
            }
            Instruction::Between(node_1, node_2) => {
                queue.push_back(node_1.clone());
                queue.push_back(node_2.clone());
            }
        }

        if let Some(ins) = queue.pop_front() {
            current_node = ins;
        } else {
            break;
        }
    }

    println!("{:?}", nodes_in_order);

    let mut nodes_coords = HashMap::<String, (i64, i64)>::new();
    for node in nodes_in_order.iter().rev() {
        // println!();
        // println!("node: {}", node);

        match instructions[node] {
            Instruction::At(x, y) => {
                nodes_coords.insert(node.clone(), (x, y));
            }
            Instruction::From(from_x, from_y, ref from_node) => {
                // println!("\t from -> {} {} {}", from_x, from_y, from_node);
                let from_node_coords = nodes_coords[from_node];
                nodes_coords.insert(node.clone(), (from_node_coords.0 + from_x, from_node_coords.1 + from_y));
            }
            Instruction::Between(ref n1, ref n2) => {
                let n1_coords = nodes_coords[n1];
                let n2_coords = nodes_coords[n2];
                let new_x = (n1_coords.0 + n2_coords.0) / 2;
                let new_y = (n1_coords.1 + n2_coords.1) / 2;
                nodes_coords.insert(node.clone(), (new_x, new_y));
            }
        }
        // println!("nodes_coords: {:?}", nodes_coords);
    }

    let shovel_coords = nodes_coords[SHOVEL];
    format!("{},{}", shovel_coords.0, shovel_coords.1)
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
        assert_eq!(answer, "10185,13797");
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_07.txt".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, "13156,13841");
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
