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
fn join_ranges(a: Vec<(i64, i64)>, b: &[(i64, i64)]) -> Vec<(i64, i64)> {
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

fn apply(v: (i64, i64), a: &Value, b: &Value, op: u8) -> (i64, i64) {
    match (a, b) {
        (Value::Acc, Value::Int(b)) => {
            if op == b'-' {
                (v.0 + b, v.1 + b)
            } else {
                (v.0 - b, v.1 - b)
            }
        }
        (Value::Int(a), Value::Acc) => {
            if op == b'-' {
                (a - v.1 + 1, a - v.0 + 1)
            } else {
                (v.1 - a + 1, v.0 - a + 1)
            }
        }
        _ => unreachable!(),
    }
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
        if let Some(g) = instr.guard {
            // apply operation to selected ranges
            let mut new_ranges_r = if g.op == b'>' {
                let i = ranges.partition_point(|v| {
                    let v = apply(*v, &instr.a, &instr.b, instr.op);
                    v.1 - 1 <= g.c
                });
                let mut r2 = ranges
                    .iter()
                    .skip(i)
                    .map(|v| apply(*v, &instr.a, &instr.b, instr.op))
                    .collect::<Vec<_>>();
                if !r2.is_empty() {
                    // trim first range if necessary
                    r2[0].0 = r2[0].0.max(g.c + 1);
                }
                r2
            } else {
                let i = ranges.partition_point(|v| {
                    let v = apply(*v, &instr.a, &instr.b, instr.op);
                    v.0 < g.c
                });
                let mut r2 = ranges
                    .iter()
                    .take(i)
                    .map(|v| apply(*v, &instr.a, &instr.b, instr.op))
                    .collect::<Vec<_>>();
                if !r2.is_empty() {
                    // trim last range if necessary
                    r2[i - 1].1 = r2[i - 1].1.min(g.c);
                }
                r2
            };

            // decide which ranges to copy verbatim
            let new_ranges_v = if g.op == b'>' {
                let i = ranges.partition_point(|v| v.0 <= g.c);
                if i > 0 {
                    // trim last range if necessary
                    ranges[i - 1].1 = ranges[i - 1].1.min(g.c + 1);
                }
                &ranges[..i]
            } else {
                let i = ranges.partition_point(|v| v.1 < g.c);
                if i < ranges.len() {
                    // trim first range if necessary
                    ranges[i].0 = ranges[i].0.max(g.c);
                }
                &ranges[i..]
            };

            if instr.b == Value::Acc {
                new_ranges_r.reverse();
            }

            // join new ranges depending on the comparison operator
            ranges = if g.op == b'<' {
                join_ranges(new_ranges_r, new_ranges_v)
            } else {
                join_ranges(new_ranges_v.to_vec(), &new_ranges_r)
            };
        } else {
            match (&instr.a, &instr.b) {
                (Value::Acc, Value::Int(b)) => {
                    for v in &mut ranges {
                        *v = if instr.op == b'-' {
                            (v.0 + b, v.1 + b)
                        } else {
                            (v.0 - b, v.1 - b)
                        };
                    }
                }

                (Value::Int(a), Value::Acc) => {
                    let mut new_ranges = vec![(0, 0); ranges.len()];
                    for (u, v) in ranges.iter().zip(new_ranges.iter_mut().rev()) {
                        *v = if instr.op == b'-' {
                            (a - u.1 + 1, a - u.0 + 1)
                        } else {
                            (u.1 - a + 1, u.0 - a + 1)
                        };
                    }
                    ranges = new_ranges;
                }

                _ => unreachable!(),
            }
        }
    }
    println!("{}", ranges.iter().map(|r| r.1 - r.0).sum::<i64>());
}
