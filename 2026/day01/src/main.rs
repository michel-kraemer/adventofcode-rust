use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let mut lines = input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .collect::<Vec<_>>();

    // sort input
    lines.sort_unstable();

    // accumulate counts per number
    let mut counts = lines
        .chunk_by(|a, b| a == b)
        .map(|c| (c[0], c.len()))
        .collect::<Vec<_>>();

    // sort by counts
    counts.sort_unstable_by_key(|c| c.1);

    // part 1
    println!(
        "{}",
        counts[counts.len() - 3..]
            .iter()
            .map(|c| c.0)
            .product::<u64>()
    );

    // part 2
    println!("{}", counts[0..3].iter().map(|c| c.0).product::<u64>());
}
