use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::fs;

// Right, Down, Left, Up
pub const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Perform BFS for each robot and return the number of steps it took it to get
/// to a shelter
fn compute_steps(starts: &[(usize, usize)], grid: &[u8], width: usize, height: usize) -> Vec<u64> {
    let mut result = Vec::new();
    for s in starts {
        let mut queue = VecDeque::new();
        queue.push_back((*s, 0));
        let mut seen = HashSet::new();
        seen.insert(*s);

        while let Some(((x, y), steps)) = queue.pop_front() {
            if grid[y * width + x] == b'S' {
                result.push(steps);
                break;
            }

            for (dx, dy) in DIRS {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;

                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < width
                    && (ny as usize) < height
                    && grid[ny as usize * width + nx as usize] != b'#'
                    && seen.insert((nx as usize, ny as usize))
                {
                    queue.push_back(((nx as usize, ny as usize), steps + 1));
                }
            }
        }
    }
    result
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    let blocks = input
        .split("\n\n")
        .map(|b| {
            let lines = b.lines().collect::<Vec<_>>();
            let height = lines.len();
            let width = lines[0].len();
            let grid = lines
                .into_iter()
                .flat_map(|l| l.bytes())
                .collect::<Vec<_>>();

            let mut starts = Vec::new();
            let mut ends = Vec::new();
            for y in 0..height {
                for x in 0..width {
                    let c = grid[y * width + x];
                    if c == b'@' {
                        starts.push((x, y));
                    } else if c == b'S' {
                        ends.push((x, y));
                    }
                }
            }

            (grid, width, height, starts, ends)
        })
        .collect::<Vec<_>>();

    // part 1 - simple BFS per robot
    let mut product = 1u64;
    let mut max_steps = Vec::new();
    for (grid, width, height, starts, _) in &blocks {
        let steps = compute_steps(starts, grid, *width, *height);
        let total = steps.iter().sum::<u64>();
        max_steps.push(total);
        product *= total;
    }
    println!("{product}");

    // part 2 - Slow A* variant with upper bounds (`max_steps`) from part 1
    let mut product = 1;
    for (bi, (grid, width, height, starts, ends)) in blocks.into_iter().enumerate() {
        let mut queue = BinaryHeap::new();
        queue.push(Reverse((0, 0, starts.clone())));
        let mut seen = HashSet::new();
        seen.insert(starts);

        let mut total = 0;
        while let Some(Reverse((_, steps, positions))) = queue.pop() {
            if ends.iter().all(|e| positions.contains(e)) {
                total += steps;
                break;
            }

            let mut possible = HashSet::new();
            for (dx, dy) in DIRS {
                for &(x, y) in &positions {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;

                    if nx >= 0
                        && ny >= 0
                        && (nx as usize) < width
                        && (ny as usize) < height
                        && grid[ny as usize * width + nx as usize] != b'#'
                    {
                        possible.insert((dx, dy));
                    }
                }
            }

            for pss in possible {
                let mut new_positions = positions.clone();
                for np in &mut new_positions {
                    let nx = np.0 as i32 + pss.0;
                    let ny = np.1 as i32 + pss.1;

                    if nx >= 0
                        && ny >= 0
                        && (nx as usize) < width
                        && (ny as usize) < height
                        && grid[ny as usize * width + nx as usize] != b'#'
                    {
                        *np = (nx as usize, ny as usize);
                    }
                }

                // compute how many steps each robot will take at least to get
                // to a shelter
                let new_steps = compute_steps(&new_positions, &grid, width, height);

                // take the maximum of these steps as a heuristic
                let remaining = new_steps.iter().max().unwrap();

                if steps + remaining < max_steps[bi] && !seen.contains(&new_positions) {
                    seen.insert(new_positions.clone());
                    queue.push(Reverse((steps + 1 + remaining, steps + 1, new_positions)));
                }
            }
        }

        product *= total;
    }
    println!("{product}");
}
