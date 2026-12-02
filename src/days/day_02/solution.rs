use std::{char, fs};

pub fn distance_calc() {
    let file = fs::read_to_string(r#"./src/days/day_02/input.txt"#).unwrap();
    let char_collection: Vec<char> = file.trim().chars().collect();

    // Solution 2
    let longest_order: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];
    // Solution 2
    let mut sorted_char_collection = char_collection.to_vec();
    sorted_char_collection
        .sort_by_key(|item| longest_order.iter().position(|&x| x == *item).unwrap());

    let chars_map: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance_01 = 0;
    let mut distance_02 = 0;

    for (index, &character) in char_collection.iter().enumerate() {
        if index + 1 == char_collection.len() {
            continue;
        }
        let (a, b) = iterate_collection(index, &character, &char_collection, &chars_map);
        distance_01 += b - a
    }
    // Solution 2
    for (index, &character) in sorted_char_collection.iter().enumerate() {
        if index + 1 == sorted_char_collection.len() {
            continue;
        }
        let (a, b) = iterate_collection(index, &character, &sorted_char_collection, &chars_map);
        distance_02 += b - a
    }

    fn iterate_collection(
        index: usize,
        character: &char,
        collection: &[char],
        chars_map: &[char],
    ) -> (usize, usize) {
        let index_of_a = chars_map
            .iter()
            .position(|&item| item == *character)
            .unwrap();

        let mut index_of_b = chars_map
            .iter()
            .position(|&item| item == collection[index + 1])
            .unwrap();

        if index_of_b <= index_of_a {
            index_of_b += 6;
        };
        return (index_of_a, index_of_b);
    }

    println!("Result 02-1: {distance_01}");
    println!("Result 02-2: {distance_02}");
}
