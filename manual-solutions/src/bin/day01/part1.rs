use std::{cmp::Reverse, collections::HashMap};

pub fn solve(input: String) -> i32 {
    let mut counts = HashMap::<i32, i32>::new();

    for line in input.lines() {
        let number = line.parse::<i32>().unwrap();
        *counts.entry(number).or_insert(0) += 1;
    }

    let mut sorted: Vec<_> = counts.iter().collect();

    sorted.sort_by_key(|(_, value)| Reverse(*value));

    sorted[0].0 * sorted[1].0 * sorted[2].0
}
