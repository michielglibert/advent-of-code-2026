// This solution was generated using AI.
// Model: GPT-6

mod part1;
mod part2;

fn main() {
    let input = include_str!("input");
    println!("Part 1: {}", part1::solve(input));
    println!("Part 2: {}", part2::solve(input));
}
