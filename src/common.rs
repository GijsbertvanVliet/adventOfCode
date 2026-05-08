use std::collections::HashSet;
use std::fmt::{Debug, Display};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn read_file_multiple_lines(file_name: &str) -> Result<Vec<String>, std::io::Error> {
    let mut result = Vec::new();
    let file: File = File::open(file_name)?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        result.push(line?);
    }
    Ok(result)
}

pub fn read_file_one_line(file_name: &str) -> Result<String, std::io::Error> {
    let file: File = File::open(file_name)?;
    let mut reader = BufReader::new(file);
    let mut result: String = String::new();
    reader.read_line(&mut result)?;
    Ok(result)
}

pub fn print_grid<const NR_OF_ROWS: usize, const NR_OF_COLUMNS: usize, T>(input: &[[T; NR_OF_COLUMNS]; NR_OF_ROWS])
where
    T : Display
{
    for row in input {
        print(row)
    }
}

pub fn print<const NR_OF_COLUMNS: usize, T>(input: &[T; NR_OF_COLUMNS])
where
    T: Display
{
    for char in input{
        print!("{}", char);
    }
    println!()
}

pub fn to_char_array<const EXPECTED_SIZE: usize>(string: &String) -> [char; EXPECTED_SIZE] {
    let letters: Vec<char> = string.chars().collect();
    letters.try_into().unwrap()
}

pub fn to_array<const EXPECTED_SIZE: usize, T>(vector: Vec<T>) -> [T; EXPECTED_SIZE]
where
    T: Debug,
{
    vector.try_into().unwrap()
}

pub fn get_at_index<'a ,const EXPECTED_SIZE: usize, T>(array: &'a [T; EXPECTED_SIZE], index: &usize) -> &'a T {
    &array[*index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_to_char_array() {
        let string: String = String::from("blub");
        let result: [char; 4] = to_char_array(&string);
        assert_eq!(result, ['b', 'l', 'u', 'b'])
    }

    #[test]
    #[should_panic]
    fn panic_when_to_char_array_expected_size_mismatches() {
        let string: String = String::from("blub");
        let _: [char; 10] = to_char_array(&string);
    }

    #[test]
    fn get_element_at_index() {
        let array: [char; 3] = ['a', 'b', 'c'];
        assert_eq!(get_at_index(&array, &2), &'c')
    }

    #[test]
    #[should_panic]
    fn get_element_at_index_should_panic() {
        let array: [char; 3] = ['a', 'b', 'c'];
        get_at_index(&array, &5);
    }

    #[test]
    fn convert_vector_to_array() {
        let vector = vec![1, 2, 3];
        let result: [i32; 3] = to_array(vector);
        assert_eq!(result, [1, 2, 3])
    }

    #[test]
    #[should_panic]
    fn panic_when_to_array_expected_size_mismatches() {
        let vector = vec![1, 2, 3];
        let result: [i32; 4] = to_array(vector);
    }

    #[test]
    fn create_array() {
        let array: [usize; 5] = core::array::from_fn(|x| x);
        assert_eq!(array, [0,1,2,3,4])
    }
}
