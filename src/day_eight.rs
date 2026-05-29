use crate::common::get_at_index;
use crate::common::read_file_multiple_lines;
use crate::common::to_array;
use std::collections::HashSet;
use std::fmt::{Display, Formatter};

pub fn count_junctions() {
    let rough_file_input = read_file_multiple_lines("resources/day8Input.txt").unwrap();
    let junction_boxes: [JunctionBox; 1000] = to_array(
        rough_file_input
            .iter()
            .map(JunctionBox::from_line)
            .collect(),
    );
    let shortest_connections: Vec<(usize, usize)> = get_connections(&junction_boxes);
    let result = group_into_circuits(&junction_boxes, &shortest_connections);
    println!("day eight answer = {}", result)
}

fn group_into_circuits(
    junction_boxes: &[JunctionBox; 1000],
    connections: &Vec<(usize, usize)>,
) -> usize {
    let mut groups: Vec<HashSet<usize>> = create_disjoint_hash_sets();
    for connection in connections {
        let index_of_1 = find_set(&groups, &connection.0);
        let index_of_2 = find_set(&groups, &connection.1);
        if index_of_1 != index_of_2 {
            let set1: &HashSet<usize> = &groups.swap_remove(index_of_1.max(index_of_2));
            let set2: &HashSet<usize> = &groups.swap_remove(index_of_1.min(index_of_2));
            let vector: HashSet<&usize> = set1.union(set2).collect();
            groups.push(deref(&vector));
        }
        if groups.len() == 1 {
            return get_result(junction_boxes, &connection.0, &connection.1);
        }
    }
    0
}

fn get_result(junction_boxes: &[JunctionBox; 1000], index1: &usize, index2: &usize) -> usize {
    let box_1 = get_at_index(junction_boxes, index1);
    let box_2 = get_at_index(junction_boxes, index2);
    box_1.x * box_2.x
}

fn deref(vector: &HashSet<&usize>) -> HashSet<usize> {
    vector.into_iter().map(|&&u| u).collect()
}

fn create_disjoint_hash_sets() -> Vec<HashSet<usize>> {
    let mut result: Vec<HashSet<usize>> = vec![];
    for index in 0..1000usize {
        let mut hash_set = HashSet::new();
        hash_set.insert(index);
        result.push(hash_set);
    }
    result
}

fn find_set(sets: &Vec<HashSet<usize>>, index: &usize) -> usize {
    sets.iter().position(|set| set.contains(index)).unwrap()
}

fn get_connections(junction_boxes: &[JunctionBox; 1000]) -> Vec<(usize, usize)> {
    let mut distances: Vec<(usize, usize, f64)> = vec![];
    for i in 0..1000 {
        for j in (i + 1)..1000 {
            let junction_box_1 = get_at_index(junction_boxes, &i);
            let junction_box_2 = get_at_index(junction_boxes, &j);
            let distance = junction_box_1.distance(junction_box_2);
            distances.push((i, j, distance));
        }
    }
    distances.sort_by(|triple1, triple2| triple1.2.total_cmp(&triple2.2));
    distances.into_iter().map(|(i, j, _)| (i, j)).collect()
}

#[derive(Copy, Clone, PartialEq, Debug)]
struct JunctionBox {
    x: usize,
    y: usize,
    z: usize,
}

impl Display for JunctionBox {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl JunctionBox {
    fn from_line(line: &String) -> JunctionBox {
        let mut parts = line.split(',');
        let x = parts.next().unwrap().parse::<usize>().unwrap();
        let y = parts.next().unwrap().parse::<usize>().unwrap();
        let z = parts.next().unwrap().parse::<usize>().unwrap();
        JunctionBox { x, y, z }
    }

    fn distance(&self, other: &JunctionBox) -> f64 {
        f64::sqrt(
            (get_diff(self.x, other.x).pow(2)
                + get_diff(self.y, other.y).pow(2)
                + get_diff(self.z, other.z).pow(2)) as f64,
        )
    }
}
fn get_diff(a: usize, b: usize) -> usize {
    a.max(b) - b.min(a)
}
