use std::{collections::VecDeque, fs};

use rustc_hash::{FxHashMap, FxHashSet};

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // compute all connections
    let mut renames: FxHashMap<u32, usize> = FxHashMap::default();
    let mut connections: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();
    for l in input.lines() {
        let (from, to) = l.split_once("-").unwrap();
        let from = from.parse::<u32>().unwrap();
        let rl = renames.len();
        let from = *renames.entry(from).or_insert(rl);
        for t in to.split(',').map(|s| s.parse::<u32>().unwrap()) {
            let rl = renames.len();
            let t = *renames.entry(t).or_insert(rl);
            connections.entry(from).or_default().insert(t);
            connections.entry(t).or_default().insert(from);
        }
    }
    let id1 = renames[&1];
    let id2 = renames[&2];
    let id3 = renames[&3];
    let id2026 = renames[&2026];

    // find all four corners
    let mut corners = Vec::new();
    for c in &connections {
        // a corner only has two connections
        if c.1.len() == 2 {
            corners.push(*c.0);
        }
    }

    // perform BFS from all corners and count steps to each vertex
    let mut steps = vec![[0; 4]; renames.len()];
    let mut seen = vec![vec![false; renames.len()]; 4];
    let mut queue = VecDeque::new();
    for (i, c) in corners.iter().enumerate() {
        queue.push_back((*c, i, 0));
        seen[i][*c] = true;
    }
    while let Some((pos, start_index, s)) = queue.pop_front() {
        steps[pos][start_index] = s;
        for &n in &connections[&pos] {
            if !seen[start_index][n] {
                seen[start_index][n] = true;
                queue.push_back((n, start_index, s + 1));
            }
        }
    }

    // part 1: find the one light that has the same distance to all corners
    for (k, v) in steps.iter().enumerate() {
        if v.iter().skip(1).all(|s| *s == v[0]) {
            println!("{}", renames.iter().find(|r| *r.1 == k).unwrap().0);
            break;
        }
    }

    // part 2 ...

    // since the grid is a square, we can determine its width and height
    let width = connections.len().isqrt() as i32;

    let points: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];
    let sp = [&steps[id1], &steps[id2], &steps[id3]];

    // find candidates for all four corners
    let mut corner_candidates = FxHashMap::default();
    for i in 0..4 {
        let mut counts: FxHashMap<(i32, i32), usize> = FxHashMap::default();
        for (p, s) in points.iter().zip(&sp) {
            let distance = s[i];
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
    let mut left = 0;
    let mut top = 0;
    let mut top_left = 0;
    let mut bottom_left = 0;
    let mut top_right = 0;
    for (&a, &i) in &corner_candidates {
        if let Some(b) = corner_candidates.get(&(a.0 + width - 1, a.1))
            && let Some(c) = corner_candidates.get(&(a.0, a.1 + width - 1))
        {
            // found top-left corner
            left = a.0;
            top = a.1;
            top_left = i;
            bottom_left = *c;
            top_right = *b;
            break;
        }
    }

    // triangulate the light with ID 2026 using the formula for the height of a
    // triangle in L1 space, which is h = (a + b - c) / 2 iff points A and B
    // are axis-aligned
    let s2026 = &steps[id2026];
    println!(
        "{},{}",
        left + (s2026[top_left] as i32 + s2026[bottom_left] as i32 - (width - 1)) / 2,
        top + (s2026[top_left] as i32 + s2026[top_right] as i32 - (width - 1)) / 2
    );
}
