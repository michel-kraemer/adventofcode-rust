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
    let mut curr_index = 0;
    let mut total = 0;
    let mut available_colors = input.iter().map(|&i| to_index(i)).collect::<Vec<_>>();
    available_colors.sort_unstable();
    let mut available_colors = available_colors
        .chunk_by(|a, b| a == b)
        .map(|c| (c[0], c.len()))
        .collect::<Vec<_>>();
    while let Some(i) = available_colors
        .iter_mut()
        .filter(|c| c.1 > 0)
        .max_by_key(|c| dist(curr_index, c.0))
    {
        i.1 -= 1;
        total += dist(curr_index, i.0);
        curr_index = i.0;
    }
    println!("{total}");
}
