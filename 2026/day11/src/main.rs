use std::fs;

enum Value {
    Acc,
    Int(i64),
}

struct Guard {
    c: i64,
    op: u8,
}

struct Instruction {
    a: Value,
    b: Value,
    op: u8,
    guard: Option<Guard>,
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // parse
    let instructions = input
        .lines()
        .map(|l| {
            let mut parts = l.split_ascii_whitespace().skip(2);
            let a = parts.next().unwrap();
            let op = parts.next().unwrap().as_bytes()[0];
            let b = parts.next().unwrap();

            let a = if a == "acc" {
                Value::Acc
            } else {
                Value::Int(a.parse().unwrap())
            };

            let b = if b == "acc" {
                Value::Acc
            } else {
                Value::Int(b.parse().unwrap())
            };

            let guard = if parts.next().is_some() {
                parts.next().unwrap();
                let cop = parts.next().unwrap().as_bytes()[0];
                let c = parts.next().unwrap().parse::<i64>().unwrap();
                Some(Guard { c, op: cop })
            } else {
                None
            };

            Instruction { a, b, op, guard }
        })
        .collect::<Vec<_>>();

    // part 1
    let mut acc = 2026;
    for instr in &instructions {
        let a = match instr.a {
            Value::Acc => acc,
            Value::Int(i) => i,
        };

        let mut b = match instr.b {
            Value::Acc => acc,
            Value::Int(i) => i,
        };

        if instr.op == b'-' {
            b = -b;
        }

        if let Some(g) = &instr.guard {
            if (g.op == b'>' && acc > g.c) || (g.op == b'<' && acc < g.c) {
                acc = a + b;
            }
        } else {
            acc = a + b;
        }
    }
    println!("{acc}");

    // part 2 - Perform instructions backwards and maintain a list of ranges
    // that would have led to the item number 2026
    let mut ranges = vec![(2026, 2027)]; // ranges are half open
    for instr in instructions.into_iter().rev() {
        let mut new_ranges = Vec::new();
        for v in ranges {
            // apply operation
            let mut r = match (&instr.a, &instr.b) {
                (Value::Acc, Value::Int(b)) => {
                    if instr.op == b'-' {
                        (v.0 + b, v.1 + b)
                    } else {
                        (v.0 - b, v.1 - b)
                    }
                }
                (Value::Int(a), Value::Acc) => {
                    if instr.op == b'-' {
                        (a - v.0, a - v.1)
                    } else {
                        (v.0 - a, v.1 - a)
                    }
                }
                _ => unreachable!(),
            };

            // fix range if it's reversed
            if r.1 < r.0 {
                r = (r.1 + 1, r.0 + 1);
            }

            if let Some(g) = &instr.guard {
                if g.op == b'>' {
                    // check if we need to let the existing range or parts of it
                    // through
                    if v.1 - 1 <= g.c {
                        // The whole range is smaller than g.c. Let it through.
                        new_ranges.push(v);
                    } else if v.0 <= g.c {
                        // The range's start is less than or equal to c. Let the
                        // beginning of it through.
                        new_ranges.push((v.0, g.c + 1));
                    }

                    // check if the need to let the result of the operation
                    // through
                    if r.0 > g.c {
                        // The whole range is greater than g.c. Let it through.
                        new_ranges.push(r);
                    } else if r.1 - 1 > g.c {
                        // The range ends after g.c. Let the end of it through.
                        new_ranges.push((g.c + 1, r.1));
                    }
                } else {
                    if v.0 >= g.c {
                        new_ranges.push(v);
                    } else if v.1 > g.c {
                        new_ranges.push((g.c, v.1));
                    }

                    if r.1 - 1 < g.c {
                        new_ranges.push(r);
                    } else if r.0 < g.c {
                        new_ranges.push((r.0, g.c));
                    }
                }
            } else {
                // let the whole range through
                new_ranges.push(r);
            }
        }

        // sort and merge consecutive ranges
        new_ranges.sort_unstable_by_key(|r| r.0);
        ranges = new_ranges
            .chunk_by(|a, b| a.1 == b.0)
            .map(|c| (c[0].0, c[c.len() - 1].1))
            .collect();
    }
    println!("{}", ranges.iter().map(|r| r.1 - r.0).sum::<i64>());
}
