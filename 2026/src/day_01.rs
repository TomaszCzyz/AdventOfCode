use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::read_to_string;

fn parse_input(path: &str) -> Vec<u64> {
    let input_string = read_to_string(path).unwrap();

    input_string
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn solve_part_1(input_file_path: &str) -> u64 {
    let input = parse_input(input_file_path);
    println!("{:?}", input);

    let mut counts: HashMap<u64, u64> = HashMap::new();
    input
        .into_iter()
        .for_each(|nun| *counts.entry(nun).or_insert(0) += 1);

    // [(num, count), ..]
    let mut top3 = counts.iter().take(3).collect::<Vec<_>>();
    top3.sort_unstable_by_key(|&(_, count)| Reverse(*count));

    for (num, count) in counts.iter().skip(3) {
        if *count > *top3[0].1 {
            top3.insert(0, (num, count))
        } else if *count > *top3[1].1 {
            top3.insert(1, (num, count))
        } else if *count > *top3[2].1 {
            top3.insert(2, (num, count))
        }
    }

    top3.iter().take(3).fold(1, |acc, n| acc * n.0)
}

fn solve_part_2(x: &str) -> u64 {
    let input = parse_input(x);

    let mut counts: HashMap<u64, u64> = HashMap::new();
    input
        .into_iter()
        .for_each(|nun| *counts.entry(nun).or_insert(0) += 1);

    // [(num, count), ..]
    let mut top3 = counts.iter().take(3).collect::<Vec<_>>();
    top3.sort_unstable_by_key(|&(_, count)| *count);

    for (num, count) in counts.iter().skip(3) {
        if *count < *top3[0].1 {
            top3.insert(0, (num, count))
        } else if *count < *top3[1].1 {
            top3.insert(1, (num, count))
        } else if *count < *top3[2].1 {
            top3.insert(2, (num, count))
        }
    }

    top3.iter().take(3).fold(1, |acc, n| acc * n.0)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example() {
        let answer = solve_part_1("./inputs/input_01_example.txt");

        assert_eq!(answer, 186276);
    }

    #[test]
    fn part_1() {
        let answer = solve_part_1("./inputs/input_01.txt");

        assert_eq!(answer, 281965740);
    }

    #[test]
    fn part_2_example() {
        let answer = solve_part_2("./inputs/input_01_example.txt");

        assert_eq!(answer, 193050);
    }

    #[test]
    fn part_2() {
        let answer = solve_part_2("./inputs/input_01.txt");

        assert_eq!(answer, 143638748);
    }
}
