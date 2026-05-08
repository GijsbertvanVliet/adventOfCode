use crate::common::get_at_index;
// use crate::common::print_grid;
use crate::common::read_file_multiple_lines;
use crate::common::to_array;
use crate::common::to_char_array;
use std::fmt::{Display, Formatter};

pub fn count_beam_splitters() {
    let rough_file_input = read_file_multiple_lines("resources/day7Input.txt").unwrap();
    let file_input: [[char; 141]; 142] =
        to_array(rough_file_input.iter().map(to_char_array).collect());
    // print_grid(&file_input);
    let first_line: [PositionWithInfo; 141] =
        get_first_beam_splitter_row(&file_input[0], &file_input[1]);
    let mut current_line: [PositionWithInfo; 141] = first_line;
    for i in 2..142 {
        current_line = get_next_beam_splitter_row(&current_line, get_at_index(&file_input, &i));
    }
    let answer = get_sum(&current_line);
    println!("day seven answer {}", answer);
}

fn get_sum(line: &[PositionWithInfo; 141]) -> usize {
    let mut sum = 0;
    for i in line {
        sum += i.nr_of_paths_to_position;
    }
    sum
}

fn get_next_beam_splitter_row(
    previous_line: &[PositionWithInfo; 141],
    next_line: &[char; 141],
) -> [PositionWithInfo; 141] {
    let index_array: [usize; 141] = core::array::from_fn(|x| x);
    index_array.map(|index| {
        let current_position = get_at_index(next_line, &index);
        let count_at_index = get_counts_from_previous_line(previous_line, &index);
        PositionWithInfo {
            value: *current_position,
            nr_of_paths_to_position: count_at_index,
        }
    })
}

fn get_counts_from_previous_line(previous_line: &[PositionWithInfo; 141], index: &usize) -> usize {
    let left_up_position: Option<&PositionWithInfo> = match index {
        0 => None,
        _ => Some(get_at_index(previous_line, &(index - 1))),
    };
    let up_position: &PositionWithInfo = get_at_index(previous_line, &index);
    let right_up_position: Option<&PositionWithInfo> = match index {
        140 => None,
        _ => Some(get_at_index(previous_line, &(index + 1))),
    };
    left_up_position
        .map(|x| x.get_count_diagonal())
        .unwrap_or(0)
        + up_position.get_count_vertical()
        + right_up_position
            .map(|x| x.get_count_diagonal())
            .unwrap_or(0)
}

fn get_first_beam_splitter_row(
    first_line: &[char; 141],
    second_line: &[char; 141],
) -> [PositionWithInfo; 141] {
    let index_array: [usize; 141] = core::array::from_fn(|x| x);
    index_array.map(|index| {
        let first_line_character = get_at_index(first_line, &index);
        let seconds_line_character = get_at_index(second_line, &index);
        let number_of_paths_to_position: usize = if *first_line_character == 'S' { 1 } else { 0 };
        PositionWithInfo {
            value: *seconds_line_character,
            nr_of_paths_to_position: number_of_paths_to_position,
        }
    })
}

#[derive(Copy, Clone, PartialEq, Debug)]
struct PositionWithInfo {
    value: char,
    nr_of_paths_to_position: usize,
}

impl PositionWithInfo {
    fn get_count_diagonal(&self) -> usize {
        if self.value == '^' {
            self.nr_of_paths_to_position
        } else {
            0
        }
    }
    fn get_count_vertical(&self) -> usize {
        if self.value == '.' {
            self.nr_of_paths_to_position
        } else {
            0
        }
    }
}

impl Display for PositionWithInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.value, self.nr_of_paths_to_position)
    }
}

fn deref(vector: &Vec<&u8>) -> Vec<u8> {
    vector.into_iter().map(|&&u| u).collect()
}

#[cfg(test)]
mod tests {}
