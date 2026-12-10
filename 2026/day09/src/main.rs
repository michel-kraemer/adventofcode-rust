use std::fs;

struct Node {
    parent: usize,
    size: usize,
}

/// Union–find: find operation
///
/// https://en.wikipedia.org/wiki/Disjoint-set_data_structure
fn find(mut x: usize, nodes: &mut [Node]) -> usize {
    let mut root = x;
    while nodes[root].parent != root {
        root = nodes[root].parent;
    }

    while nodes[x].parent != root {
        let parent = nodes[x].parent;
        nodes[x].parent = root;
        x = parent;
    }

    root
}

/// Union–find: union operation
///
/// https://en.wikipedia.org/wiki/Disjoint-set_data_structure
fn union(mut x: usize, mut y: usize, nodes: &mut [Node]) {
    x = find(x, nodes);
    y = find(y, nodes);

    if x == y {
        return;
    }

    if nodes[x].size < nodes[y].size {
        (x, y) = (y, x);
    }

    nodes[y].parent = x;
    nodes[x].size += nodes[y].size;
}

/// Call this function after placing a trace onto the board to merge its
/// component with its neighbors
fn union_trace(x: usize, y: usize, grid: &[u8], width: usize, nodes: &mut [Node]) {
    let i = y * width + x;

    let (ai, bi) = get_neighbors(x, y, grid[i]);
    let ai = ai.1 * width + ai.0;
    let bi = bi.1 * width + bi.0;

    let a = grid[ai];
    let b = grid[bi];

    if a != b'.' {
        union(i, ai, nodes);
    }

    if b != b'.' {
        union(i, bi, nodes);
    }
}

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

/// Get all neighboring positions of a certain position and character
fn get_neighbors(x: usize, y: usize, b: u8) -> ((usize, usize), (usize, usize)) {
    match b {
        b'|' => ((x, y - 1), (x, y + 1)),
        b'-' => ((x - 1, y), (x + 1, y)),
        b'F' => ((x + 1, y), (x, y + 1)),
        b'7' => ((x - 1, y), (x, y + 1)),
        b'L' => ((x + 1, y), (x, y - 1)),
        b'J' => ((x - 1, y), (x, y - 1)),
        _ => unreachable!(),
    }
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

/// Check every place in the given queue and fill it with a trace if it's
/// absolutely certain that there cannot be any other trace. Iteratively check
/// neighbors and put them into the queue if they are empty. Process the queue
/// until it's empty.
fn fill_certain_queue(
    mut queue: Vec<(usize, usize)>,
    grid: &mut [u8],
    width: usize,
    height: usize,
    nodes: &mut [Node],
) -> bool {
    let mut changed = false;

    while let Some((x, y)) = queue.pop() {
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
        let n = if (connect_top && connect_bottom)
            || (left != b'.' && right != b'.' && !connect_left && !connect_right)
        {
            Some(b'|')
        } else if (connect_right && connect_left)
            || (top != b'.' && bottom != b'.' && !connect_top && !connect_bottom)
        {
            Some(b'-')
        } else if (connect_right && connect_bottom)
            || (top != b'.' && left != b'.' && !connect_top && !connect_left)
        {
            Some(b'F')
        } else if (connect_left && connect_bottom)
            || (top != b'.' && right != b'.' && !connect_top && !connect_right)
        {
            Some(b'7')
        } else if (connect_right && connect_top)
            || (bottom != b'.' && left != b'.' && !connect_bottom && !connect_left)
        {
            Some(b'L')
        } else if (connect_left && connect_top)
            || (bottom != b'.' && right != b'.' && !connect_bottom && !connect_right)
        {
            Some(b'J')
        } else {
            None
        };

        if let Some(n) = n {
            grid[y * width + x] = n;
            union_trace(x, y, grid, width, nodes);
            changed = true;

            if top == b'.' {
                queue.push((x, y - 1));
            }
            if bottom == b'.' {
                queue.push((x, y + 1));
            }
            if left == b'.' {
                queue.push((x - 1, y));
            }
            if right == b'.' {
                queue.push((x + 1, y));
            }
        }
    }

    changed
}

/// Check every empty place on the mainboard and fill it with a trace if it's
/// absolutely certain that there cannot be any other trace
fn fill_certain(grid: &mut [u8], width: usize, height: usize, nodes: &mut [Node]) {
    // loop until we cannot fill in any other more traces
    loop {
        let mut changed = false;
        for y in 0..height {
            for x in 0..width {
                if grid[y * width + x] != b'.' {
                    continue;
                }
                changed |= fill_certain_queue(vec![(x, y)], grid, width, height, nodes);
            }
        }

        if !changed {
            break;
        }
    }
}

/// Check if the trace starting at `pos` and continuing towards `next` forms a
/// cycle
fn is_cycle(
    pos: (usize, usize),
    next: (usize, usize),
    pos_b: u8,
    next_b: u8,
    width: usize,
    nodes: &mut [Node],
) -> bool {
    let (pa, pb) = get_neighbors(pos.0, pos.1, pos_b);
    let (na, nb) = get_neighbors(next.0, next.1, next_b);

    let ai = if pa == next { pb } else { pa };
    let bi = if na == pos { nb } else { na };

    let ai = ai.1 * width + ai.0;
    let bi = bi.1 * width + bi.0;

    find(ai, nodes) == find(bi, nodes)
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
/// - If placing this neighbor trace would lead to a cycle, return `false`
/// - In all other cases (i.e. if the neighbor cell does not have to be filled
///   or if filling it does not lead to a cycle), return `true`
/// - Remove the temporary trace before returning
fn is_possibility(
    x: usize,
    y: usize,
    b: u8,
    grid: &mut [u8],
    width: usize,
    height: usize,
    nodes: &mut [Node],
) -> bool {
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

    // check if the neighbor must be connected and if it connecting it leads to
    // a cycle
    if let Some(mc) = must_connect(nx, ny, grid, width, height)
        && is_cycle((x, y), (nx, ny), b, mc, width, nodes)
    {
        // there would be a cycle, so this trace is forbidden
        result = false;
    }

    // undo the trace
    grid[y * width + x] = b'.';

    result
}

/// Check every empty place on the mainboard and fill it with a trace if it's
/// absolutely certain that there cannot be any other trace. Use one step
/// lookahead (see [`is_possibility`]).
fn fill_certain_lookahead(grid: &mut [u8], width: usize, height: usize, nodes: &mut [Node]) {
    loop {
        let mut changed = false;

        for y in 0..height {
            'x: for x in 0..width {
                let c = grid[y * width + x];
                if c != b'.' {
                    continue;
                }

                let mut possibilities = Vec::new();
                for b in *b"|-F7LJ" {
                    if is_possibility(x, y, b, grid, width, height, nodes) {
                        possibilities.push(b);
                    }
                    if possibilities.len() > 1 {
                        continue 'x;
                    }
                }

                if !possibilities.is_empty() {
                    grid[y * width + x] = possibilities[0];
                    union_trace(x, y, grid, width, nodes);

                    let top = get(x as isize, y as isize - 1, grid, width, height);
                    let bottom = get(x as isize, y as isize + 1, grid, width, height);
                    let right = get(x as isize + 1, y as isize, grid, width, height);
                    let left = get(x as isize - 1, y as isize, grid, width, height);

                    let mut queue = Vec::new();
                    if top == b'.' {
                        queue.push((x, y - 1));
                    }
                    if bottom == b'.' {
                        queue.push((x, y + 1));
                    }
                    if left == b'.' {
                        queue.push((x - 1, y));
                    }
                    if right == b'.' {
                        queue.push((x + 1, y));
                    }
                    if !queue.is_empty() {
                        fill_certain_queue(queue, grid, width, height, nodes);
                    }

                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }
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

    // find connected components
    let mut nodes = (0..grid.len())
        .map(|i| Node { parent: i, size: 1 })
        .collect::<Vec<_>>();
    for y in 0..height {
        for x in 0..width {
            let c = grid[y * width + x];
            if c != b'.' && c != b'#' {
                union_trace(x, y, &grid, width, &mut nodes);
            }
        }
    }

    // part 1
    fill_certain(&mut grid, width, height, &mut nodes);
    println!("{}", compute_microseconds(&grid, width, height));

    // part 2
    fill_certain_lookahead(&mut grid, width, height, &mut nodes);
    println!("{}", compute_microseconds(&grid, width, height));
}
