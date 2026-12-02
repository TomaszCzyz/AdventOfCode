use std::fs::read_to_string;

fn parse_input(path: &str) -> Vec<u64> {
    let input_string = read_to_string(path).unwrap();

    input_string
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn solve_part_1(path: &str) -> u64 {
    _ = parse_input(path);
    todo!()
}

fn solve_part_2(path: &str) -> u64 {
    _ = parse_input(path);
    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example() {
        let answer = solve_part_1("./inputs/input_02_example.txt");

        assert_eq!(answer, 186276);
    }

    #[test]
    fn part_1() {
        let answer = solve_part_1("./inputs/input_02.txt");

        assert_eq!(answer, 186276);
    }

    #[test]
    fn part_2_example() {
        let answer = solve_part_2("./inputs/input_02_example.txt");

        assert_eq!(answer, 186276);
    }

    #[test]
    fn part_2() {
        let answer = solve_part_2("./inputs/input_02.txt");

        assert_eq!(answer, 186276);
    }
}
