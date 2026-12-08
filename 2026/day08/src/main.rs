use std::fs;

/// Recursively compute the i'th letter in the password
fn letter(seed: &[u8], mut i: usize) -> u8 {
    if i < seed.len() {
        return seed[i];
    }

    i -= seed.len();

    // triangular root
    let root = ((8 * i + 1).isqrt() - 1) / 2;

    // triangular number
    let start = root * (root + 1) / 2;

    letter(seed, 2 * root - (i - start))
}

/// Find the substring between start and start+len in the password
fn decode(seed: &[u8], start: usize, len: usize) -> String {
    let mut result = String::new();
    for i in start..start + len {
        result.push(letter(seed, i - 1) as char);
    }
    result
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().rsplit_once(' ').unwrap();
    let (_, start) = lines.next().unwrap().rsplit_once(' ').unwrap();
    let (_, len) = lines.next().unwrap().rsplit_once(' ').unwrap();
    let start = start.parse::<usize>().unwrap();
    let len = len.parse::<usize>().unwrap();

    // part 1
    println!("{}", decode(seed.as_bytes(), start, len));

    // part 2
    println!("{}", decode(seed.as_bytes(), 100000000000000 + start, len));
}
