use std::fs;

fn to_index(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn dist(ci: usize, ii: usize) -> usize {
    if ci == ii {
        6
    } else {
        if ci > ii { (ii + 6) - ci } else { ii - ci }
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let input = input.trim().as_bytes();

    // part 1
    let mut curr_index = 0;
    let mut total = 0;
    for &i in input {
        let ii = to_index(i);
        total += dist(curr_index, ii);
        curr_index = ii;
    }
    println!("{total}");

    // part 2
    let mut counts = [0; 6];
    for &i in input {
        counts[to_index(i)] += 1;
    }
    let mut total = 0;
    let mut curr_index = 0;
    'outer: loop {
        for step in (1..=6).rev() {
            let i = (curr_index + step) % 6;
            if counts[i] > 0 {
                if step == 6 {
                    total += counts[i] * 6;
                    counts[i] = 0;
                } else {
                    total += step;
                    counts[i] -= 1;
                }
                curr_index = i;
                continue 'outer;
            }
        }
        break;
    }
    println!("{total}");
}
