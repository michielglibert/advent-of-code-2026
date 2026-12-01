mod part1;
mod part2;

fn main() {
    println!("Reading file");
    let input = include_str!("./input");

    println!("Part 1: {}", part1::solve(input.to_string()));
    println!("Part 2: {}", part2::solve(input.to_string()));
}
