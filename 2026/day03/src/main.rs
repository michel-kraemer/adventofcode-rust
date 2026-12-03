use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let lines = input.lines().collect::<Vec<_>>();
    let width = lines[0].len();
    let height = lines.len();
    let grid = lines
        .into_iter()
        .flat_map(|l| l.bytes())
        .collect::<Vec<_>>();

    // part 1
    let mut squares = Vec::new();
    let mut total = 0;
    for y in 0..height {
        for x in 0..width {
            if grid[y * width + x] == b'#' {
                for x2 in x + 1..width {
                    if grid[y * width + x2] == b'#'
                        && y + (x2 - x) < height
                        && grid[(y + (x2 - x)) * width + x] == b'#'
                        && y + (x2 - x) < height
                        && grid[(y + (x2 - x)) * width + x2] == b'#'
                    {
                        total += 1;
                    }
                }
                squares.push((x as isize, y as isize));
            }
        }
    }
    println!("{total}");

    // part 2
    let mut total = 0;
    for (ia, sa) in squares.iter().enumerate() {
        for sb in squares.iter().skip(ia + 1) {
            let dx = sb.0 - sa.0;
            let dy = sb.1 - sa.1;

            let bottom_right_x = sb.0 - dy;
            let bottom_right_y = sb.1 + dx;
            let bottom_left_x = sa.0 - dy;
            let bottom_left_y = sa.1 + dx;

            if bottom_right_x >= 0
                && bottom_right_x < width as isize
                && bottom_right_y >= 0
                && bottom_right_y < height as isize
                && grid[(bottom_right_y * width as isize + bottom_right_x) as usize] == b'#'
                && bottom_left_x >= 0
                && bottom_left_x < width as isize
                && bottom_left_y >= 0
                && bottom_left_y < height as isize
                && grid[(bottom_left_y * width as isize + bottom_left_x) as usize] == b'#'
            {
                total += 1;
            }
        }
    }
    println!("{}", total / 2);
}
