use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::fs;

// Right, Down, Left, Up
pub const DIRS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// An ASCII grid
#[derive(Clone)]
struct Grid {
    grid: Vec<u8>,
    width: i64,
    height: i64,
}

impl From<&str> for Grid {
    fn from(s: &str) -> Self {
        let lines = s.lines().collect::<Vec<_>>();
        let height = lines.len() as i64;
        let width = lines[0].len() as i64;
        let grid = lines
            .into_iter()
            .flat_map(|l| l.bytes())
            .collect::<Vec<_>>();

        Self {
            grid,
            width,
            height,
        }
    }
}

impl Grid {
    /// Get the byte at the given position
    fn get(&self, x: i64, y: i64) -> u8 {
        self.grid[(y as usize) * self.width as usize + (x as usize)]
    }

    /// Check if the given coordinates are within the grid's bounds
    fn has(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.width && y < self.height
    }
}

/// The direction we are currently heading in
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Left,
    Right,
    Top,
    Bottom,
}

/// A room's exit
struct Exit {
    /// How many steps it takes to reach the exit
    steps: u64,

    /// The next direction after exiting the room
    next_dir: Dir,

    /// The next global position after exiting the room
    next_pos: (i64, i64),
}

/// A room with a name, a map, a template, and entries from all four sides
struct Room {
    name: u8,
    map: Grid,
    template: Grid,
    from_left: FxHashMap<(i64, i64), Vec<Exit>>,
    from_top: FxHashMap<(i64, i64), Vec<Exit>>,
    from_right: FxHashMap<(i64, i64), Vec<Exit>>,
    from_bottom: FxHashMap<(i64, i64), Vec<Exit>>,
}

/// Use BFS in mundane mode to find all exits for a given entry
fn find_exits_mundane(start: (i64, i64), grid: &Grid) -> Vec<Exit> {
    let mut queue = VecDeque::new();
    let mut seen = FxHashSet::default();

    queue.push_back((start, 0));
    seen.insert(start);

    let mut result = Vec::new();

    while let Some((pos, steps)) = queue.pop_front() {
        if steps > 1 {
            // check if we found an exit
            if pos.1 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Top,
                    next_pos: pos,
                });
                continue;
            }
            if pos.1 == grid.height {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Bottom,
                    next_pos: pos,
                });
                continue;
            }
            if pos.0 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Left,
                    next_pos: pos,
                });
                continue;
            }
            if pos.0 == grid.width {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Right,
                    next_pos: pos,
                });
                continue;
            }
        } else if !grid.has(pos.0, pos.1) {
            continue;
        }

        for (dx, dy) in DIRS {
            let nx = pos.0 + dx;
            let ny = pos.1 + dy;
            if (!grid.has(nx, ny) || grid.get(nx, ny) != b'#') && seen.insert((nx, ny)) {
                queue.push_back(((nx, ny), steps + 1));
            }
        }
    }

    result
}

/// Perform Dijkstra's in recursive mode to find all exits for a given entry
fn find_exits_recursive(
    start_map: (i64, i64),
    start: (i64, i64),
    dir: Dir,
    map: &Grid,
    rooms: &[Option<Room>],
    width: i64,
    height: i64,
) -> Vec<Exit> {
    struct State {
        steps: u64,
        map_pos: (i64, i64),
        pos: (i64, i64),
        dir: Dir,
    }

    impl PartialEq for State {
        fn eq(&self, other: &Self) -> bool {
            self.steps == other.steps
        }
    }

    impl Eq for State {}

    impl Ord for State {
        fn cmp(&self, other: &Self) -> Ordering {
            other.steps.cmp(&self.steps)
        }
    }

    impl PartialOrd for State {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    let mut queue = BinaryHeap::new();
    queue.push(State {
        steps: 0,
        map_pos: start_map,
        pos: start,
        dir,
    });

    let mut best: FxHashMap<(i64, i64), u64> = FxHashMap::default();
    best.insert(start, 0);

    let mut result = Vec::new();

    while let Some(State {
        steps,
        map_pos,
        pos,
        dir,
    }) = queue.pop()
    {
        if steps > 0 {
            // check if we found an exit
            if map_pos.1 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Top,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.1 == map.height {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Bottom,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.0 == -1 {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Left,
                    next_pos: pos,
                });
                continue;
            }
            if map_pos.0 == map.width {
                result.push(Exit {
                    steps,
                    next_dir: Dir::Right,
                    next_pos: pos,
                });
                continue;
            }
        } else if !map.has(map_pos.0, map_pos.1) {
            continue;
        }

        let r = &rooms[map.get(map_pos.0, map_pos.1) as usize]
            .as_ref()
            .unwrap();
        let next = match dir {
            Dir::Right => &r.from_left,
            Dir::Left => &r.from_right,
            Dir::Bottom => &r.from_top,
            Dir::Top => &r.from_bottom,
        };
        if next.is_empty() {
            // dead end
            continue;
        }

        if let Some(next) = next.get(&(pos.0 % width, pos.1 % height)) {
            for n in next {
                let (dx, dy) = match n.next_dir {
                    Dir::Right => (1, 0),
                    Dir::Left => (-1, 0),
                    Dir::Bottom => (0, 1),
                    Dir::Top => (0, -1),
                };

                let nx = map_pos.0 * width + n.next_pos.0;
                let ny = map_pos.1 * height + n.next_pos.1;
                let new_steps = steps + n.steps;
                if *best.get(&(nx, ny)).unwrap_or(&u64::MAX) > new_steps {
                    best.insert((nx, ny), new_steps);

                    let mnx = map_pos.0 + dx;
                    let mny = map_pos.1 + dy;

                    queue.push(State {
                        steps: new_steps,
                        map_pos: (mnx, mny),
                        pos: (nx, ny),
                        dir: n.next_dir,
                    });
                }
            }
        }
    }

    result
}

/// Apply recursive expansion to the given room and return a new room
fn expand(room: &Room, rooms: &[Option<Room>], width: i64, height: i64) -> Room {
    let mut from_left = FxHashMap::default();
    let mut from_top = FxHashMap::default();
    let mut from_right = FxHashMap::default();
    let mut from_bottom = FxHashMap::default();

    // for each entry from top and bottom, find all exits
    for x in 0..room.map.width {
        // from top
        for start in &rooms[room.map.get(x, 0) as usize]
            .as_ref()
            .unwrap()
            .from_top
        {
            let s = (x * width + start.0.0, start.0.1);
            let cs = find_exits_recursive((x, 0), s, Dir::Bottom, &room.map, rooms, width, height);
            if !cs.is_empty() {
                from_top.insert(s, cs);
            }
        }

        // from bottom
        for start in &rooms[room.map.get(x, room.map.height - 1) as usize]
            .as_ref()
            .unwrap()
            .from_bottom
        {
            let s = (
                x * width + start.0.0,
                (room.map.height - 1) * height + start.0.1,
            );
            let cs = find_exits_recursive(
                (x, room.map.height - 1),
                s,
                Dir::Top,
                &room.map,
                rooms,
                width,
                height,
            );
            if !cs.is_empty() {
                from_bottom.insert(s, cs);
            }
        }
    }

    // for each entry from left and right, find all exits
    for y in 0..room.map.height {
        // from left
        for start in &rooms[room.map.get(0, y) as usize]
            .as_ref()
            .unwrap()
            .from_left
        {
            let s = (start.0.0, y * height + start.0.1);
            let cs = find_exits_recursive((0, y), s, Dir::Right, &room.map, rooms, width, height);
            if !cs.is_empty() {
                from_left.insert(s, cs);
            }
        }

        // from right
        for start in &rooms[room.map.get(room.map.width - 1, y) as usize]
            .as_ref()
            .unwrap()
            .from_right
        {
            let s = (
                (room.map.width - 1) * width + start.0.0,
                y * height + start.0.1,
            );
            let cs = find_exits_recursive(
                (room.map.width - 1, y),
                s,
                Dir::Left,
                &room.map,
                rooms,
                width,
                height,
            );
            if !cs.is_empty() {
                from_right.insert(s, cs);
            }
        }
    }

    Room {
        name: room.name,
        map: room.map.clone(),
        template: room.template.clone(),
        from_left,
        from_top,
        from_right,
        from_bottom,
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // parse input
    let mut rooms: [Option<Room>; 256] = [const { None }; 256];
    for r in input.split("\n\n\n") {
        let mut blocks = r.split("\n\n");

        let name = blocks.next().unwrap().as_bytes()[6];
        let map = Grid::from(blocks.next().unwrap());
        let template = Grid::from(blocks.next().unwrap());

        let mut from_left = FxHashMap::default();
        let mut from_top = FxHashMap::default();
        let mut from_right = FxHashMap::default();
        let mut from_bottom = FxHashMap::default();

        // for each entry from top and bottom, find all exits
        for x in 0..template.width {
            // from top
            if template.get(x, 0) == b'.' {
                let s = (x, 0);
                let cs = find_exits_mundane(s, &template);
                if !cs.is_empty() {
                    from_top.insert(s, cs);
                }
            }

            // from bottom
            if template.get(x, template.height - 1) == b'.' {
                let s = (x, template.height - 1);
                let cs = find_exits_mundane(s, &template);
                if !cs.is_empty() {
                    from_bottom.insert(s, cs);
                }
            }
        }

        // for each entry from left and right, find all exits
        for y in 0..template.height {
            // left
            if template.get(0, y) == b'.' {
                let s = (0, y);
                let cs = find_exits_mundane(s, &template);
                if !cs.is_empty() {
                    from_left.insert(s, cs);
                }
            }

            // right
            if template.get(template.width - 1, y) == b'.' {
                let s = (template.width - 1, y);
                let cs = find_exits_mundane(s, &template);
                if !cs.is_empty() {
                    from_right.insert(s, cs);
                }
            }
        }

        let r = Room {
            name,
            map,
            template,
            from_left,
            from_top,
            from_right,
            from_bottom,
        };

        rooms[name as usize] = Some(r);
    }

    let base_map = rooms[b'T' as usize].as_ref().unwrap().map.clone();

    let mut width = base_map.width;
    let mut height = base_map.height;

    // perform 8 recursive expansions
    for _ in 0..8 {
        let mut new_rooms: [Option<Room>; 256] = [const { None }; 256];
        for r in rooms.iter().flatten() {
            new_rooms[r.name as usize] = Some(expand(r, &rooms, width, height));
        }
        rooms = new_rooms;

        width *= base_map.width;
        height *= base_map.height;
    }

    // Iterate over all left entries in the expanded grid and look for the
    // shortest path to the right edge.
    let mut min = u64::MAX;
    for y in 0..base_map.height {
        for start in &rooms[base_map.get(0, y) as usize]
            .as_ref()
            .unwrap()
            .from_left
        {
            let start_map = (0, y);
            let start = (0, y * height + start.0.1);
            for e in find_exits_recursive(
                start_map,
                start,
                Dir::Right,
                &base_map,
                &rooms,
                width,
                height,
            ) {
                if e.next_dir == Dir::Right {
                    // we've stepped out of the grid, so we need to subtract 1
                    min = min.min(e.steps - 1);
                }
            }
        }
    }
    println!("{min}");
}
