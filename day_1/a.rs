use std::{env, fs};
use std::collections::HashMap;

fn main() {
    let path = env::args().nth(1).expect("usage: <input_file>");
    let input = fs::read_to_string(path).expect("cannot read input");

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        let n: i64 = line.trim().parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    // keep only the number from each (number, count) pair, then multiply them
    // let answer: i64 = sorted.iter().take(3).map(|(n, _)| n).product();
    let answer: i64 = sorted.iter().rev().take(3).map(|(n, _)| n).product();

    println!("{answer}");
}
