use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    fs,
    ops::{Div, Mul, Sub},
};

/// Compute the greatest common divisor of `a` and `b`
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Compute the least common multiple of `a` and `b`
fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

/// A fraction with a numerator and a denominator
#[derive(Clone, Copy, PartialEq, Eq)]
struct Fraction {
    n: i64,
    d: i64,
}

impl Fraction {
    const ZERO: Fraction = Fraction::from_i64(0);

    /// Create a new fraction from an integer
    const fn from_i64(v: i64) -> Fraction {
        Self { n: v, d: 1 }
    }

    /// Create a new fraction from a numerator and a denominator
    fn from(n: i64, d: i64) -> Fraction {
        if n == 0 {
            Self { n: 0, d: 1 }
        } else {
            // reduce the fraction
            let gcd = gcd(n, d);
            let mut n = n / gcd;
            let mut d = d / gcd;
            if d < 0 {
                n = -n;
                d = -d;
            }
            Self { n, d }
        }
    }

    /// Test if this fraction equals 0, i.e. if its numerator is 0
    fn is_zero(&self) -> bool {
        self.n == 0
    }
}

impl Div for Fraction {
    type Output = Fraction;

    fn div(self, rhs: Self) -> Self::Output {
        if self.is_zero() {
            return self;
        }
        Fraction::from(self.n * rhs.d, self.d * rhs.n)
    }
}

impl Mul for Fraction {
    type Output = Fraction;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.is_zero() || rhs.is_zero() {
            return Self::ZERO;
        }
        Fraction::from(self.n * rhs.n, self.d * rhs.d)
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, rhs: Self) -> Fraction {
        if rhs.is_zero() {
            return self;
        }
        let lcm = lcm(self.d, rhs.d);
        let self_n = self.n * (lcm / self.d);
        let rhs_n = rhs.n * (lcm / rhs.d);
        let n = self_n - rhs_n;
        Fraction::from(n, lcm)
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Fraction {
    fn cmp(&self, other: &Self) -> Ordering {
        let lcm = lcm(self.d, other.d);
        let self_n = self.n * (lcm / self.d);
        let other_n = other.n * (lcm / other.d);
        self_n.cmp(&other_n)
    }
}

/// Perform Gaussian elimination. This is based on the pseudo code from:
/// https://en.wikipedia.org/wiki/Gaussian_elimination
fn gauss(matrix: &mut [Vec<Fraction>], right_side: &mut [(Fraction, Fraction)]) {
    let mut h = 0; // pivot row
    let mut k = 0; // pivot column

    while h < matrix.len() && k < matrix[0].len() {
        // Find the k-th pivot. Since we're using numerically stable fractions
        // instead of floating point numbers, we can just select the first
        // non-zero one instead of finding the maximum.
        let Some(i_max) = matrix
            .iter()
            .enumerate()
            .skip(h)
            .find_map(|(i, row)| if !row[k].is_zero() { Some(i) } else { None })
        else {
            // No pivot in this column. Pass to next column.
            k += 1;
            continue;
        };

        // swap rows
        matrix.swap(h, i_max);
        right_side.swap(h, i_max);

        // for all rows below pivot ...
        for i in h + 1..matrix.len() {
            if matrix[i][k].is_zero() {
                // Nothing to do. This is a huge speed up since our matrix is
                // mostly empty!
                continue;
            }

            let f = matrix[i][k] / matrix[h][k];

            // fill with zeros the lower part of pivot column
            matrix[i][k] = Fraction::ZERO;

            // for all remaining elements in current row ...
            for j in k + 1..matrix[0].len() {
                matrix[i][j] = matrix[i][j] - matrix[h][j] * f;
            }
            right_side[i].0 = right_side[i].0 - right_side[h].0 * f;
            right_side[i].1 = right_side[i].1 - right_side[h].1 * f;
        }

        // increase pivot row and column
        h += 1;
        k += 1;
    }
}

/// Perform back substitution on the given matrix after Gaussian elimination has
/// been applied.
fn back_substitution(
    matrix: &[Vec<Fraction>],
    right_side: &[(Fraction, Fraction)],
) -> Vec<(Fraction, Fraction)> {
    let mut vars = vec![(Fraction::ZERO, Fraction::ZERO); matrix[0].len()];
    for (i, row) in matrix.iter().enumerate().rev() {
        let j = row.iter().position(|v| !v.is_zero()).unwrap();
        let mut sum_x = right_side[i].0;
        let mut sum_y = right_side[i].1;
        for k in j + 1..row.len() {
            if !row[k].is_zero() {
                sum_x = sum_x - (vars[k].0 * row[k]);
                sum_y = sum_y - (vars[k].1 * row[k]);
            }
        }
        vars[j].0 = sum_x / row[j];
        vars[j].1 = sum_y / row[j];
    }
    vars
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");
    let lines = input.lines().collect::<Vec<_>>();

    // parse lines and collect all unique variable names
    let mut all = HashSet::new();
    for l in &lines {
        let parts = l.split_ascii_whitespace().collect::<Vec<_>>();
        if l.contains("between") {
            all.insert(parts[0]);
            all.insert(parts[3]);
            all.insert(parts[5]);
        } else if l.contains("from") {
            all.insert(parts[0]);
            all.insert(parts[4]);
        } else {
            all.insert(parts[0]);
        }
    }

    // convert HashSet into a Vec
    let mut all = all.into_iter().collect::<Vec<_>>();

    // Since the equation system for variable `X` is underdetermined, make sure
    // it is the first variable. Since there is only one equation involving X,
    // it will be selected as pivot first and thus be the last variable to be
    // resolved during back substitution. This make the Gaussian elimination
    // deterministic. The equation system is determined for variable `SHOVEL`,
    // so we don't need to move it.
    all.retain(|a| *a != "X");
    all.insert(0, "X");

    // save column number of each variable
    let indexes = all
        .iter()
        .enumerate()
        .map(|(i, a)| (*a, i))
        .collect::<HashMap<_, _>>();

    // parse input again and build system of equations
    let mut matrix = vec![vec![Fraction::ZERO; all.len()]; lines.len()];
    let mut right_side = vec![(Fraction::ZERO, Fraction::ZERO); lines.len()];

    for (i, l) in lines.iter().enumerate() {
        let parts = l.split_ascii_whitespace().collect::<Vec<_>>();
        if l.contains("between") {
            // parts[0] = (parts[3] + parts[5]) / 2
            // => parts[0] - 1/2*parts[3] - 1/2*parts[5] = (0,0)
            matrix[i][indexes[parts[0]]] = Fraction::from_i64(1);
            matrix[i][indexes[parts[3]]] = Fraction::from(-1, 2);
            matrix[i][indexes[parts[5]]] = Fraction::from(-1, 2);
        } else if l.contains("from") {
            let (x, y) = parts[2].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            // parts[0] = parts[4] + (x,y)
            // => parts[0] - parts[4] = (x,y)
            matrix[i][indexes[parts[0]]] = Fraction::from_i64(1);
            matrix[i][indexes[parts[4]]] = Fraction::from_i64(-1);
            right_side[i] = (Fraction::from_i64(x), Fraction::from_i64(y));
        } else {
            // ... is at ...

            let (x, y) = parts[3].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            matrix[i][indexes[parts[0]]] = Fraction::from_i64(1);
            right_side[i] = (Fraction::from_i64(x), Fraction::from_i64(y));
        }
    }

    gauss(&mut matrix, &mut right_side);
    let vars = back_substitution(&matrix, &right_side);

    // part 1
    println!(
        "{},{}",
        vars[indexes["SHOVEL"]].0.n, vars[indexes["SHOVEL"]].1.n
    );

    // part 2
    println!("{},{}", vars[indexes["X"]].0.n, vars[indexes["X"]].1.n);
}
