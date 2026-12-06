use std::fs;
use std::collections::HashMap;

fn main() {
    println!("This is start of the program");

    let numbers:Vec<i64> = match fs::read_to_string("input.txt") {
        Ok(content) => {
            println!("Content ok, parsing numbers");
            // println!("File content:\n{}", content);
            let numbers: Vec<i64> = content
                .lines()
                .map(|line| line.trim().parse::<i64>().unwrap())
                .collect();
            // println!("Parsed numbers: {:?}", numbers);
            numbers
        }
        Err(error) => {
            println!("Failed to read file: {}", error);
            Vec::new()
        }
    };

    // println!("Numbers: {:?}", numbers);

    let mut counts: HashMap<i64, usize> = HashMap::new();

    for &number in &numbers {
        *counts.entry(number).or_insert(0) += 1;
    }

    // println!("Counts: {:?}", counts);

    let mut sorted_counts: Vec<(&i64, &usize)> = counts.iter().collect();
    sorted_counts.sort_by(|a, b| b.1.cmp(a.1));
    println!("Sorted counts: {:?}", sorted_counts);

    // part one: product of the three most frequent numbers
    let result_most_frequent: i64 = sorted_counts
        .iter()
        .take(3)
        .map(|&(number,_)| *number)
        .product();
    println!("Result, product of the three most frequent numbers: {}", result_most_frequent);

    // part two: product of the three least frequent numbers
    let result_least_frequent: i64 = sorted_counts
        .iter()
        .rev()
        .take(3)
        .map(|&(number,_)| *number)
        .product();
    println!("Result, product of the three least frequent numbers: {}", result_least_frequent);

}
