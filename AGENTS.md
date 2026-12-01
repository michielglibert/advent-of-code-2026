# Advent of Code 2026

This project compares the user's manual solutions with independently written AI solutions. All solution code must be Rust.

## Project layout

- `manual-solutions/`: the user's solutions; preserve these files.
- `manual-solutions/src/bin/dayXX/`: each day's assignment, input, and manual Rust files.
- `ai-solutions/`: the independent AI solutions.
- `ai-solutions/src/bin/dayXX/`: each day's copied assignment and input, with `main.rs` as the binary entry point and `part1.rs` and `part2.rs` as modules.

The current day is `day01`. Its assignment is named `day1.md`; use the actual assignment filename present in each day folder, including `dayXX.md` when used.

## Reading restrictions

- You may list filenames and directories to understand the structure.
- Only read the day's assignment Markdown file and its input files. Do not read other project file contents.
- Never read any existing `part1.rs`, `part2.rs`, or `main.rs`, including files under `ai-solutions/`.
- Do not inspect prohibited contents through Git history, diffs, search results, tooling, or any other indirect method.

## Workflow for each day

1. Locate the requested day under `manual-solutions/src/bin/dayXX/` using filenames only.
2. Before reading the assignment or input and before writing a solution, copy only the assignment and input files into `ai-solutions/src/bin/dayXX/`, preserving their filenames. Never copy the manual Rust files.
3. Read the copied assignment and input files.
4. Implement each part independently in its own module. Each module exposes a `solve` function that takes the puzzle input as `&str` and returns its answer. In the day's `main.rs`, declare both modules, load the copied input once with `include_str!`, and print the labeled answers from `part1::solve(input)` and `part2::solve(input)` in order. Do not modify the manual solutions.
5. At the very top of all three Rust files, include a clear Rust comment declaring AI use and the actual model used, for example:

   ```rust
   // This solution was generated using AI.
   // Model: <actual model name used for this solution>
   ```

   Replace the placeholder with the known model identity; never invent a model name or version. If the exact identity is unavailable, state that explicitly.
6. Check each part against the assignment's examples and run the daily binary on the copied input with `cargo run --bin dayXX` from `ai-solutions/`. Verification must respect the same reading restrictions.

Choose efficient algorithms and keep the Rust code minimal, clear, and human-readable. No additional solution-style rules apply.
