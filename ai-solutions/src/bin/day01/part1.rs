// This solution was generated using AI.
// Model: GPT-6

use std::cmp::Reverse;
use std::collections::HashMap;

pub fn solve(input: &str) -> u128 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let id: u32 = line.trim().parse().expect("expected a numeric container ID");
        *counts.entry(id).or_insert(0usize) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    assert!(entries.len() >= 3, "expected at least three distinct IDs");
    entries.select_nth_unstable_by_key(2, |&(_, count)| Reverse(count));
    let product: u128 = entries[..3].iter().map(|&(id, _)| u128::from(id)).product();
    product
}
