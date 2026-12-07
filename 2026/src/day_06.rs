use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn parse_input(input_type: &InputType) -> HashMap<u64, HashSet<u64>> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string, _) => input_string.clone(),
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
    Raw(String, Option<u64>),
}

fn solve_part_1(input_type: InputType) -> u64 {
    let map = parse_input(&input_type);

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

fn solve_part_2(input_type: InputType) -> String {
    let map = parse_input(&input_type);

    let corner = map
        .iter()
        .find(|&(_, to_nodes)| to_nodes.len() == 2)
        .unwrap();

    let x = Vec::from_iter(corner.1.clone().into_iter());
    let edge_1 = find_edge(&map, *corner.0, x[0]);
    let edge_2 = find_edge(&map, *corner.0, x[1]);
    println!("edge_1: {:?}", edge_1);
    println!("edge_2: {:?}", edge_2);

    let initial_corner_neighbors = Vec::from_iter(x.iter().cloned());

    let mut node_coords = HashMap::<u64, (usize, usize)>::new();
    traverse_diagonally(
        &map,
        &mut node_coords,
        *corner.0,
        initial_corner_neighbors.clone(),
        0,
        0,
    );

    for (i, node) in edge_1.iter().enumerate().skip(1) {
        if map[node].len() == 2 {
            node_coords.insert(*node, (i, 0));
            break;
        }

        let initial_corner_neighbors = map[node]
            .iter()
            .cloned()
            .filter(|&neighbor| neighbor != edge_1[i - 1])
            .collect::<Vec<_>>();

        traverse_diagonally(
            &map,
            &mut node_coords,
            *node,
            initial_corner_neighbors,
            i,
            0,
        );
    }

    for (j, node) in edge_2.iter().enumerate().skip(1) {
        if map[node].len() == 2 {
            node_coords.insert(*node, (0, j));
            break;
        }

        let initial_corner_neighbors = map[node]
            .iter()
            .cloned()
            .filter(|&neighbor| neighbor != edge_1[j - 1])
            .collect::<Vec<_>>();

        traverse_diagonally(
            &map,
            &mut node_coords,
            *node,
            initial_corner_neighbors,
            0,
            j,
        );
    }

    let mut vec = node_coords.iter().collect::<Vec<_>>();
    vec.sort_by_key(|&(node, coords)| coords);
    println!("node_coords:\n{:?}", vec);

    // let target_id_1 = (47, 30);
    // let target_id_2 = (29, 59);
    // let target_id_3 = (56, 35);
    // let search_id = 2026;

    let target_id_1 = (11, 20);
    let target_id_2 = (10, 22);
    let target_id_3 = (12, 20);
    let search_id = 7;

    let mut diag = node_coords
        .iter()
        .filter(|(n, coords)| coords.0 == coords.1)
        .collect::<Vec<_>>();
    diag.sort_unstable_by_key(|(n, coords)| coords.0);
    let zero_based_center = diag[(diag.len() - 1) / 2];

    let zero_based_id_1 = node_coords[&1];
    let zero_based_id_2 = node_coords[&2];
    let zero_based_id_3 = node_coords[&3];
    let zero_based_id_2026 = node_coords[&search_id];

    let transform = (
        target_id_1.0 - zero_based_id_1.0,
        target_id_1.1 - zero_based_id_1.1,
    );

    let transformed_id_2 = (
        transform.0 - zero_based_id_2.0,
        transform.1 - zero_based_id_2.1,
    );
    let transformed_id_3 = (
        transform.0 - zero_based_id_3.0,
        transform.1 - zero_based_id_3.1,
    );
    let transformed_id_2026 = (
        transform.0 - zero_based_id_2026.0,
        transform.1 - zero_based_id_2026.1,
    );

    // TODO: translate center to (0,0) -> rotate/flip -> transform back (double transform) -> validate
    println!("zero_based_center: {:?}", zero_based_center);

    println!("transformed_id_1: {:?}", target_id_1);
    println!("transform: {:?}", transform);

    println!("transformed_id_2: {:?}", transformed_id_2);
    println!("transformed_id_3: {:?}", transformed_id_3);
    println!("transformed_id_2026: {:?}", transformed_id_2026);

    format!("{},{}", transformed_id_2026.0, transformed_id_2026.1)
}

fn find_edge(map: &HashMap<u64, HashSet<u64>>, corner: u64, first_neighbor: u64) -> Vec<u64> {
    let mut edge = Vec::new();
    edge.push(corner);

    let mut prev = corner;
    let mut current = first_neighbor;
    loop {
        edge.push(current);

        let next = map[&current]
            .iter()
            .find(|&second_neighbor| map[second_neighbor].len() <= 3 && *second_neighbor != prev)
            .unwrap();

        prev = current;
        current = *next;
        if map[&current].len() != 2 {
            break;
        }
    }

    edge
}

fn traverse_diagonally(
    map: &HashMap<u64, HashSet<u64>>,
    nodes_coords: &mut HashMap<u64, (usize, usize)>,
    start_node: u64,
    start_node_neighbors: Vec<u64>,
    start_node_i: usize,
    start_node_j: usize,
) {
    nodes_coords.insert(start_node, (start_node_i, start_node_j));

    let mut i = start_node_i;
    let mut j = start_node_j;
    let mut current_node = start_node;
    let mut current_node_neighbors = start_node_neighbors;
    let mut neighbors_1 = current_node_neighbors[0];
    let mut neighbors_2 = current_node_neighbors[1];
    loop {
        let second_neighbors_1 = &map[&neighbors_1];
        let second_neighbors_2 = &map[&neighbors_2];

        let next = second_neighbors_1
            .intersection(&second_neighbors_2)
            .filter(|&&node| node != current_node)
            .next()
            .unwrap();

        current_node = *next;
        i += 1;
        j += 1;
        nodes_coords.insert(*next, (i, j));

        if map[next].len() <= 3 {
            break;
        }

        current_node_neighbors = map[next]
            .iter()
            .cloned()
            .filter(|&node| node != neighbors_1 && node != neighbors_2)
            .collect::<Vec<_>>();

        neighbors_1 = current_node_neighbors[0];
        neighbors_2 = current_node_neighbors[1];
    }

    println!("{:?}", nodes_coords);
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
            None,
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
            Some(7),
        );

        // 22      4  9  2     4: (10, 22) -> (10, 20)  9: (11, 22) -> (10, 21)   // counter clockwise rotation
        // 21      1  6  5
        // 20      3  8  7
        // ...
        // 00 ... 10 11 12

        // 22      2  5  7 (12, 22)
        // 21      9  6  8
        // 20      4  1  3
        // ...
        // 00 ... 10 11 12

        // the light with ID 1 at 11,20,
        // the light with ID 2 at 10,22,
        // the light with ID 3 at 12,20,
        //
        // then the light with ID 7 would end up at coordinates 12,22

        let answer = solve_part_2(input);
        assert_eq!(answer, "12,22".to_string());
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_00.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, "1");
    }
}
