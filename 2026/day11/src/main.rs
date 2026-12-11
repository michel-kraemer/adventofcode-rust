use std::fs;

#[derive(PartialEq, Eq)]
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

/// Join two Vecs of ranges and merge the last range of `a` with the first one
/// of `b` if they're consecutive
fn join_ranges(a: Vec<(i64, i64)>, b: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    let mut result = a;
    let l = result.len();
    if !result.is_empty() && !b.is_empty() && result[l - 1].1 == b[0].0 {
        result[l - 1].1 = b[0].1;
        result.extend(&b[1..]);
    } else {
        result.extend(b);
    }
    result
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
        let mut new_ranges_v = Vec::new();
        let mut new_ranges_r = Vec::with_capacity(ranges.len());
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
                    // check if the need to let the result of the operation
                    // through
                    if r.0 > g.c {
                        // The whole range is greater than `g.c`. Let it
                        // through.
                        new_ranges_r.push(r);
                    } else if r.1 - 1 > g.c {
                        // The range ends after `g.c`. Let the end of it
                        // through.
                        new_ranges_r.push((g.c + 1, r.1));
                    }

                    // check if we need to let the existing range or parts of it
                    // through
                    if v.1 - 1 <= g.c {
                        // The whole range is smaller than `g.c`. Let it
                        // through.
                        new_ranges_v.push(v);
                    } else if v.0 <= g.c {
                        // The range's start is less than or equal to `c`. Let
                        // the beginning of it through.
                        new_ranges_v.push((v.0, g.c + 1));
                    }
                } else {
                    if r.1 - 1 < g.c {
                        new_ranges_r.push(r);
                    } else if r.0 < g.c {
                        new_ranges_r.push((r.0, g.c));
                    }

                    if v.0 >= g.c {
                        new_ranges_v.push(v);
                    } else if v.1 > g.c {
                        new_ranges_v.push((g.c, v.1));
                    }
                }
            } else {
                // let the whole range through
                new_ranges_r.push(r);
            }
        }

        // sort and merge ranges by swapping and reversing
        if let Some(g) = instr.guard {
            // Ranges in `new_ranges_r` are the results from applying the
            // operation. The original ranges were already sorted, we just need
            // to reverse `new_ranges_r` if the operands were reversed too (see
            // `fix range ...` block above)
            if instr.b == Value::Acc {
                new_ranges_r.reverse();
            }

            // join new ranges depending on the comparison operator
            ranges = if g.op == b'<' {
                join_ranges(new_ranges_r, new_ranges_v)
            } else {
                join_ranges(new_ranges_v, new_ranges_r)
            };
        } else {
            if instr.b == Value::Acc {
                new_ranges_r.reverse();
            }
            ranges = new_ranges_r;
        }
    }
    println!("{}", ranges.iter().map(|r| r.1 - r.0).sum::<i64>());
}
