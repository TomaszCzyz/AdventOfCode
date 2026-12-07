use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn parse_input(input_type: InputType) -> HashMap<u64, HashSet<u64>> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    let mut map = HashMap::<u64, HashSet<u64>>::new();

    input_string.lines().for_each(|line| {
        let split = line.split('-').collect::<Vec<_>>();

        let from_node = split[0].parse::<u64>().unwrap();
        let to_nodes = split[1]
            .split(',')
            .map(|num| num.parse().unwrap())
            .collect::<HashSet<_>>();

        map.entry(from_node)
            .and_modify(|x| {
                x.extend(to_nodes.iter().cloned());
            })
            .or_insert(HashSet::from_iter(to_nodes.iter().cloned()));

        for to_node in to_nodes {
            map.entry(to_node)
                .and_modify(|x| {
                    x.insert(from_node);
                })
                .or_insert(HashSet::from_iter([from_node]));
        }
    });

    map
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> u64 {
    let map = parse_input(input_type);

    let corner = map
        .iter()
        .find(|&(_, to_nodes)| to_nodes.len() == 2)
        .unwrap();

    let mut diag = Vec::from_iter([corner.0]);
    let mut neighbors = Vec::from_iter(corner.1.iter().cloned());
    let mut neighbors_1 = neighbors[0];
    let mut neighbors_2 = neighbors[1];
    loop {
        let second_neighbors_1 = &map[&neighbors_1];
        let second_neighbors_2 = &map[&neighbors_2];

        let next = second_neighbors_1
            .intersection(&second_neighbors_2)
            .filter(|&&node| node != *diag[diag.len() - 1])
            .next()
            .unwrap();

        diag.push(next);

        if map[next].len() == 2 {
            break;
        }

        neighbors = map[next]
            .iter()
            .cloned()
            .filter(|&node| node != neighbors_1 && node != neighbors_2)
            .collect::<Vec<_>>();

        neighbors_1 = neighbors[0];
        neighbors_2 = neighbors[1];
    }

    *diag[(diag.len() - 1) / 2]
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
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
            .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 6);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_06.txt".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 1282);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw("examples".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1282);
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_00.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }
}
