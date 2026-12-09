use std::fs;

/// Check if the given character connects to the right
fn is_connect_to_right(b: u8) -> bool {
    b == b'-' || b == b'F' || b == b'L'
}

/// Check if the given character connects to the top
fn is_connect_to_top(b: u8) -> bool {
    b == b'|' || b == b'L' || b == b'J'
}

/// Check if the given character connects to the left
fn is_connect_to_left(b: u8) -> bool {
    b == b'-' || b == b'7' || b == b'J'
}

/// Check if the given character connects to the bottom
fn is_connect_to_bottom(b: u8) -> bool {
    b == b'|' || b == b'7' || b == b'F'
}

/// Get the character at the given position in the grid. If the position is out
/// of the grid's bounds, return an obstruction '#'
fn get(x: isize, y: isize, grid: &[u8], width: usize, height: usize) -> u8 {
    if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
        grid[y as usize * width + x as usize]
    } else {
        b'#'
    }
}

/// Check every empty place on the mainboard and fill it with a trace if it's
/// absolutely certain that there cannot be any other trace
fn fill_certain(grid: &mut [u8], width: usize, height: usize) {
    // loop until we cannot fill in any other more traces
    loop {
        let mut to_add = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if grid[y * width + x] != b'.' {
                    continue;
                }

                // get the contents of the cells around the current one
                let top = get(x as isize, y as isize - 1, grid, width, height);
                let bottom = get(x as isize, y as isize + 1, grid, width, height);
                let right = get(x as isize + 1, y as isize, grid, width, height);
                let left = get(x as isize - 1, y as isize, grid, width, height);

                // check which of these cells are connected to the current one
                let connect_right = is_connect_to_left(right);
                let connect_left = is_connect_to_right(left);
                let connect_top = is_connect_to_bottom(top);
                let connect_bottom = is_connect_to_top(bottom);

                // fill in absolutely certain traces
                if (connect_top && connect_bottom)
                    || (left != b'.' && right != b'.' && !connect_left && !connect_right)
                {
                    to_add.push((x, y, b'|'));
                } else if (connect_right && connect_left)
                    || (top != b'.' && bottom != b'.' && !connect_top && !connect_bottom)
                {
                    to_add.push((x, y, b'-'));
                } else if (connect_right && connect_bottom)
                    || (top != b'.' && left != b'.' && !connect_top && !connect_left)
                {
                    to_add.push((x, y, b'F'));
                } else if (connect_left && connect_bottom)
                    || (top != b'.' && right != b'.' && !connect_top && !connect_right)
                {
                    to_add.push((x, y, b'7'));
                } else if (connect_right && connect_top)
                    || (bottom != b'.' && left != b'.' && !connect_bottom && !connect_left)
                {
                    to_add.push((x, y, b'L'));
                } else if (connect_left && connect_top)
                    || (bottom != b'.' && right != b'.' && !connect_bottom && !connect_right)
                {
                    to_add.push((x, y, b'J'));
                }
            }
        }

        if to_add.is_empty() {
            break;
        }

        for a in &to_add {
            grid[a.1 * width + a.0] = a.2;
        }
    }
}

/// Check if the trace starting at `pos` and continuing towards `next` forms a
/// cycle
fn is_cycle(
    mut pos: (usize, usize),
    mut next: (usize, usize),
    grid: &mut [u8],
    width: usize,
) -> bool {
    let start = pos;

    loop {
        let prev = pos;
        pos = next;
        if pos.0 > prev.0 {
            // came from left
            match grid[pos.1 * width + pos.0] {
                b'7' => next = (pos.0, pos.1 + 1),
                b'J' => next = (pos.0, pos.1 - 1),
                b'-' => next = (pos.0 + 1, pos.1),
                _ => unreachable!(),
            }
        } else if pos.0 < prev.0 {
            // came from right
            match grid[pos.1 * width + pos.0] {
                b'F' => next = (pos.0, pos.1 + 1),
                b'L' => next = (pos.0, pos.1 - 1),
                b'-' => next = (pos.0 - 1, pos.1),
                _ => unreachable!(),
            }
        } else if pos.1 > prev.1 {
            // came from top
            match grid[pos.1 * width + pos.0] {
                b'L' => next = (pos.0 + 1, pos.1),
                b'J' => next = (pos.0 - 1, pos.1),
                b'|' => next = (pos.0, pos.1 + 1),
                _ => unreachable!(),
            }
        } else if pos.1 < prev.1 {
            // came from bottom
            match grid[pos.1 * width + pos.0] {
                b'F' => next = (pos.0 + 1, pos.1),
                b'7' => next = (pos.0 - 1, pos.1),
                b'|' => next = (pos.0, pos.1 - 1),
                _ => unreachable!(),
            }
        }

        if grid[next.1 * width + next.0] == b'.' {
            return false;
        }

        if next == start {
            return true;
        }
    }
}

/// Check if the cell at (x,y) must be filled with a trace, and if so, return it
fn must_connect(x: usize, y: usize, grid: &mut [u8], width: usize, height: usize) -> Option<u8> {
    // get the contents of the cells around the current one
    let top = get(x as isize, y as isize - 1, grid, width, height);
    let bottom = get(x as isize, y as isize + 1, grid, width, height);
    let right = get(x as isize + 1, y as isize, grid, width, height);
    let left = get(x as isize - 1, y as isize, grid, width, height);

    // check which of these cells are connected to the current one
    let connect_right = is_connect_to_left(right);
    let connect_left = is_connect_to_right(left);
    let connect_top = is_connect_to_bottom(top);
    let connect_bottom = is_connect_to_top(bottom);

    // return a trace if it absolutely must be placed here
    if connect_left && connect_top {
        Some(b'J')
    } else if connect_left && connect_right {
        Some(b'-')
    } else if connect_left && connect_bottom {
        Some(b'7')
    } else if connect_top && connect_bottom {
        Some(b'|')
    } else if connect_top && connect_right {
        Some(b'L')
    } else if connect_bottom && connect_right {
        Some(b'F')
    } else {
        None
    }
}

/// Check if the given trace `b` can be placed at (x,y) using one step lookahead
/// as follows:
///
/// - Place the trace temporarily at (x,y)
/// - Check if its neighbor is a cell that must be filled (see [`must_connect`])
///   - If so, temporarily place this connection
///   - If there is a cycle now, return `false`
/// - Otherwise, return `true` (i.e. return `true` if the neighbor cell does not
///   have to be filled or if filling it does not lead to a cycle)
/// - Undo the temporary changes before returning
fn is_possibility(x: usize, y: usize, b: u8, grid: &mut [u8], width: usize, height: usize) -> bool {
    // get the contents of the cells around the current one
    let top = get(x as isize, y as isize - 1, grid, width, height);
    let bottom = get(x as isize, y as isize + 1, grid, width, height);
    let right = get(x as isize + 1, y as isize, grid, width, height);
    let left = get(x as isize - 1, y as isize, grid, width, height);

    // check which of these cells are connected to the current one
    let connect_right = is_connect_to_left(right);
    let connect_left = is_connect_to_right(left);
    let connect_top = is_connect_to_bottom(top);
    let connect_bottom = is_connect_to_top(bottom);

    // determine which neighbor to check
    let (nx, ny) = match b {
        b'|' if connect_top && bottom == b'.' => (x, y + 1),
        b'|' if connect_bottom && top == b'.' => (x, y - 1),

        b'-' if connect_left && right == b'.' => (x + 1, y),
        b'-' if connect_right && left == b'.' => (x - 1, y),

        b'F' if connect_bottom && right == b'.' => (x + 1, y),
        b'F' if connect_right && bottom == b'.' => (x, y + 1),

        b'7' if connect_bottom && left == b'.' => (x - 1, y),
        b'7' if connect_left && bottom == b'.' => (x, y + 1),

        b'L' if connect_top && right == b'.' => (x + 1, y),
        b'L' if connect_right && top == b'.' => (x, y - 1),

        b'J' if connect_top && left == b'.' => (x - 1, y),
        b'J' if connect_left && top == b'.' => (x, y - 1),

        _ => return false,
    };

    let mut result = true;

    // temporarily place the trace
    grid[y * width + x] = b;

    // check if the neighbor must be connected
    if let Some(mc) = must_connect(nx, ny, grid, width, height) {
        // temporarily place the neighbor
        grid[ny * width + nx] = mc;

        // check if there is a cycle now
        if is_cycle((x, y), (nx, ny), grid, width) {
            // there is a cycle, so this trace is forbidden
            result = false;
        }

        // undo the neighbor
        grid[ny * width + nx] = b'.';
    }

    // undo the trace
    grid[y * width + x] = b'.';

    result
}

/// Check every empty place on the mainboard and fill it with a trace if it's
/// absolutely certain that there cannot be any other trace. Use one step
/// lookahead (see [`is_possibility`]). Return immediately when a cell has been
/// filled.
fn fill_certain_lookahead(grid: &mut [u8], width: usize, height: usize) -> bool {
    for y in 0..height {
        for x in 0..width {
            let c = grid[y * width + x];
            if c != b'.' {
                continue;
            }

            let mut possibilities = Vec::new();
            if is_possibility(x, y, b'|', grid, width, height) {
                possibilities.push(b'|');
            }

            if is_possibility(x, y, b'-', grid, width, height) {
                possibilities.push(b'-');
            }
            if possibilities.len() > 1 {
                continue;
            }

            if is_possibility(x, y, b'F', grid, width, height) {
                possibilities.push(b'F');
            }
            if possibilities.len() > 1 {
                continue;
            }

            if is_possibility(x, y, b'7', grid, width, height) {
                possibilities.push(b'7');
            }
            if possibilities.len() > 1 {
                continue;
            }

            if is_possibility(x, y, b'L', grid, width, height) {
                possibilities.push(b'L');
            }
            if possibilities.len() > 1 {
                continue;
            }

            if is_possibility(x, y, b'J', grid, width, height) {
                possibilities.push(b'J');
            }
            if possibilities.len() > 1 {
                continue;
            }

            if !possibilities.is_empty() {
                grid[y * width + x] = possibilities[0];
                return true;
            }
        }
    }

    false
}

/// Compute the number of microseconds needed to print the mainboard (according
/// to the rules from the problem description)
fn compute_microseconds(grid: &[u8], width: usize, height: usize) -> u64 {
    let mut total = 0;
    for y in 0..height {
        for x in 0..width {
            let c = grid[y * width + x];
            if c == b'.' || c == b'#' {
                continue;
            }

            let time = 1 + y as u64 + x as u64 * 1000;
            let factor = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => unreachable!(),
            };
            total += time * factor;
        }
    }
    total
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let lines = input.lines().collect::<Vec<_>>();
    let width = lines[0].len();
    let height = lines.len();
    let mut grid = lines
        .into_iter()
        .flat_map(|l| l.bytes())
        .collect::<Vec<_>>();

    // part 1
    fill_certain(&mut grid, width, height);
    println!("{}", compute_microseconds(&grid, width, height));

    // part 2
    loop {
        fill_certain(&mut grid, width, height);
        if !fill_certain_lookahead(&mut grid, width, height) {
            break;
        }
    }
    println!("{}", compute_microseconds(&grid, width, height));
}
