use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let lines = input.lines().collect::<Vec<_>>();
    let width = lines[0].len() as isize;
    let height = lines.len() as isize;
    let grid = lines
        .into_iter()
        .flat_map(|l| l.bytes())
        .collect::<Vec<_>>();

    let mut squares = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if grid[(y * width + x) as usize] == b'#' {
                squares.push((x, y));
            }
        }
    }

    let mut total1 = 0;
    let mut total2 = 0;
    for (ia, sa) in squares.iter().enumerate() {
        for sb in squares.iter().skip(ia + 1) {
            let dx = sb.0 - sa.0;
            let dy = sb.1 - sa.1;

            let bottom_right_x = sb.0 - dy;
            let bottom_right_y = sb.1 + dx;
            let bottom_left_x = sa.0 - dy;
            let bottom_left_y = sa.1 + dx;

            if bottom_right_x >= 0
                && bottom_right_x < width
                && bottom_right_y >= 0
                && bottom_right_y < height
                && grid[(bottom_right_y * width + bottom_right_x) as usize] == b'#'
                && bottom_left_x >= 0
                && bottom_left_x < width
                && bottom_left_y >= 0
                && bottom_left_y < height
                && grid[(bottom_left_y * width + bottom_left_x) as usize] == b'#'
            {
                if sa.1 == sb.1 {
                    total1 += 1;
                }
                total2 += 1;
            }
        }
    }
    println!("{}", total1);
    println!("{}", total2 / 2);
}
