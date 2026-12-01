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
    let mut counts: Vec<(u64, u64)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut c = 1;
        while i < lines.len() - 1 && lines[i] == lines[i + 1] {
            c += 1;
            i += 1;
        }
        counts.push((lines[i], c));
        i += 1;
    }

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
