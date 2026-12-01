use std::fs;

pub fn find_appearances() {
    let file: String = fs::read_to_string(r#"./src/days/day_01/input.txt"#).unwrap();
    let mut collection: Vec<u16> = file
        .lines()
        .map(|value| value.trim().parse::<u16>().unwrap())
        .collect();

    collection.sort_unstable();
    let mut groups: Vec<&[u16]> = collection.chunk_by(|a, b| a == b).collect();
    groups.sort_by_key(|group| group.len());
    groups.reverse();
    let flattened: Vec<u16> = groups.iter().map(|group| group[0]).collect();

    let mut result_01: u32 = 1;
    for item in &flattened[0..=2] {
        result_01 *= *item as u32;
    }
    let mut result_02: u32 = 1;
    for item in &flattened[&flattened.len() - 3..flattened.len()] {
        result_02 *= *item as u32;
    }

    println!("Result 01-1: {:?}", result_01);
    println!("Result 01-2: {:?}", result_02);
}
