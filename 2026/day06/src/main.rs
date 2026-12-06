use std::{collections::VecDeque, fs};

use rustc_hash::{FxHashMap, FxHashSet};

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // compute all connections
    let mut connections: FxHashMap<u32, FxHashSet<u32>> = FxHashMap::default();
    for l in input.lines() {
        let (from, to) = l.split_once("-").unwrap();
        let from = from.parse::<u32>().unwrap();
        for t in to.split(',').map(|s| s.parse::<u32>().unwrap()) {
            connections.entry(from).or_default().insert(t);
            connections.entry(t).or_default().insert(from);
        }
    }

    // find all four corners.
    let mut corners = Vec::new();
    for c in &connections {
        // a corner only has two connections
        if c.1.len() == 2 {
            corners.push(*c.0);
        }
    }

    // perform BFS from all corners and count steps to each vertex
    let mut steps: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    let mut seen = vec![FxHashSet::default(); 4];
    let mut queue = VecDeque::new();
    for (i, c) in corners.iter().enumerate() {
        queue.push_back((*c, i, 0));
        seen[i].insert(*c);
    }
    while let Some((pos, start_index, s)) = queue.pop_front() {
        steps.entry(pos).or_insert_with(|| vec![0; 4])[start_index] = s;
        for &n in &connections[&pos] {
            if seen[start_index].insert(n) {
                queue.push_back((n, start_index, s + 1));
            }
        }
    }

    // part 1: find the one light that has the same distance to all corners
    for (k, v) in &steps {
        if v.iter().skip(1).all(|s| *s == v[0]) {
            println!("{k}");
            break;
        }
    }

    // part 2 ...

    // since the grid is a square, we can determine its width and height
    let width = connections.len().isqrt() as i32;

    let points = [(47, 30), (29, 59), (56, 35)];

    // find candidates for all four corners
    let mut corner_candidates = FxHashMap::default();
    #[allow(clippy::needless_range_loop)] // apparently a Clippy bug :-/
    for i in 0..4 {
        let mut counts: FxHashMap<(i32, i32), usize> = FxHashMap::default();
        for (j, p) in points.iter().enumerate() {
            let distance = steps[&(j as u32 + 1)][i] as i32;
            let top = p.1 - distance;
            let bottom = p.1 + distance;
            for x in p.0 - distance..=p.0 + distance {
                let dx = p.0.abs_diff(x) as i32;
                let y1 = top + dx;
                let y2 = bottom - dx;
                *counts.entry((x, y1)).or_default() += 1;
                if y2 != y1 {
                    *counts.entry((x, y2)).or_default() += 1;
                }
            }
        }
        corner_candidates.extend(
            counts
                .into_iter()
                .filter(|c| c.1 == 3)
                .map(|(coord, _)| (coord, i)),
        );
    }

    // find square
    let mut corner_coordinates = [(0, 0); 4];
    for (&a, &i) in &corner_candidates {
        if let Some(b) = corner_candidates.get(&(a.0 + width - 1, a.1))
            && let Some(c) = corner_candidates.get(&(a.0, a.1 + width - 1))
            && let Some(d) = corner_candidates.get(&(a.0 + width - 1, a.1 + width - 1))
        {
            // found top-left corner
            corner_coordinates[i] = a;
            corner_coordinates[*b] = (a.0 + width - 1, a.1);
            corner_coordinates[*c] = (a.0, a.1 + width - 1);
            corner_coordinates[*d] = (a.0 + width - 1, a.1 + width - 1);
            break;
        }
    }

    // compute bounding box
    let min_x = corner_coordinates.iter().map(|c| c.0).min().unwrap();
    let max_x = corner_coordinates.iter().map(|c| c.0).max().unwrap();
    let min_y = corner_coordinates.iter().map(|c| c.1).min().unwrap();
    let max_y = corner_coordinates.iter().map(|c| c.1).max().unwrap();

    // find the one coordinate where the distances to each corner in terms steps
    // we needed during our BFS equals the Manhattan distance
    let s2026 = &steps[&2026];
    for x in min_x..=max_x {
        for y in min_y..=max_y {
            let mut ok = true;
            for i in 0..4 {
                let ds = s2026[i];
                let dm = corner_coordinates[i].0.abs_diff(x) + corner_coordinates[i].1.abs_diff(y);
                if ds != dm {
                    ok = false;
                    break;
                }
            }
            if ok {
                println!("{x},{y}");
                break;
            }
        }
    }
}
