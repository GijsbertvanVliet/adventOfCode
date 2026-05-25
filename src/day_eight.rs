use std::collections::HashSet;
use std::fmt::{Display, Formatter};
use std::ops::Index;
use crate::common::read_file_multiple_lines;
use crate::common::to_array;
use crate::common::get_at_index;

pub fn count_junctions() {
    let rough_file_input = read_file_multiple_lines("resources/day8Input.txt").unwrap();
    let junction_boxes: [JunctionBox; 1000] = to_array(rough_file_input.iter().map(JunctionBox::from_line).collect());
    let shortest_connections: [(usize, usize); 1000] = get_shortest_connections(&junction_boxes);
    let mut circuits = group_into_circuits(&junction_boxes, &shortest_connections);
    let abs_cmp = |circuit1: &Circuit, circuit2: &Circuit| circuit1.size().cmp(&circuit2.size());
    circuits.sort_by(&abs_cmp);
    let sizes: Vec<usize> = circuits.iter().map(|circuit| circuit.size()).collect();
    let length = sizes.len();
    let result = sizes[length - 1] * sizes[length - 2] * sizes[length - 3];
    println!("day eight answer = {}", result)
}

fn group_into_circuits(junction_boxes: &[JunctionBox; 1000], shortest_connections: &[(usize, usize) ; 1000])-> Vec<Circuit> {
    let mut groups: Vec<HashSet<usize>> = create_disjoint_hash_sets();
    for connection in shortest_connections {
        let index_of_1 = find_set(&groups, &connection.0);
        let index_of_2 = find_set(&groups, &connection.1);
        if index_of_1 != index_of_2 {
            let set1: &HashSet<usize> = &groups.swap_remove(index_of_1.max(index_of_2));
            let set2: &HashSet<usize> = &groups.swap_remove(index_of_1.min(index_of_2));
            let vector: HashSet<&usize> = set1.union(set2).collect();
            groups.push(deref(&vector));
        }
    }
    groups.into_iter().map(|group| to_circuit(junction_boxes, group)).collect()
}

fn to_circuit(junction_boxes: &[JunctionBox; 1000], group: HashSet<usize>) -> Circuit {
    Circuit{boxes: group.into_iter().map(|index| *get_at_index(junction_boxes, &index)).collect()}
}

fn deref(vector: &HashSet<&usize>) -> HashSet<usize> {
    vector.into_iter().map(|&&u| u).collect()
}

fn create_disjoint_hash_sets() -> Vec<HashSet<usize>> {
    let mut result: Vec<HashSet<usize>> = vec!();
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

fn get_shortest_connections(junction_boxes: &[JunctionBox; 1000]) -> [(usize, usize); 1000] {
    let mut distances: Vec<(usize, usize, f64)> = vec!();
    for i in 0..1000 {
        for j in (i + 1) .. 1000 {
            let junction_box_1 = get_at_index(junction_boxes, &i);
            let junction_box_2 = get_at_index(junction_boxes, &j);
            let distance = junction_box_1.distance(junction_box_2);
            distances.push((i, j, distance));
        }
    }
    distances.sort_by(|triple1, triple2| triple1.2.total_cmp(&triple2.2));
    let indexes: Vec<(usize, usize)> = distances.into_iter().map(|(i, j, _)| (i, j)).collect();
    to_array(indexes[0..1000].to_vec())
}

#[derive(Debug)]
struct Circuit {
    boxes: Vec<JunctionBox>
}

impl Circuit {
    fn size(&self) -> usize {
        self.boxes.iter().len()
    }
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
        JunctionBox{x, y, z}
    }

    fn distance(&self, other: &JunctionBox) -> f64 {
        f64::sqrt((get_diff(self.x, other.x).pow(2) + get_diff(self.y, other.y).pow(2) + get_diff(self.z, other.z).pow(2)) as f64)
    }


}
fn get_diff(a: usize, b:usize) -> usize {
    a.max(b) - b.min(a)
}
