mod part1;

fn main() {
    println!("Reading file...");
    let input = include_str!("./input");
    println!("Part 1: {}", part1::solve(input));
}
