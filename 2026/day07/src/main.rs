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

    /// Return `self` but with absolute numerator and denominator
    fn abs(&self) -> Fraction {
        Fraction::from(self.n.abs(), self.d.abs())
    }

    /// Test if this fraction equals 0, i.e. if its numerator is 0
    fn is_zero(&self) -> bool {
        self.n == 0
    }
}

impl Div for Fraction {
    type Output = Fraction;

    fn div(self, rhs: Self) -> Self::Output {
        Fraction::from(self.n * rhs.d, self.d * rhs.n)
    }
}

impl Mul for Fraction {
    type Output = Fraction;

    fn mul(self, rhs: Self) -> Self::Output {
        Fraction::from(self.n * rhs.n, self.d * rhs.d)
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, rhs: Self) -> Fraction {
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
fn gauss(matrix: &mut [Vec<Fraction>]) {
    let mut h = 0; // pivot row
    let mut k = 0; // pivot column

    while h < matrix.len() && k < matrix[0].len() {
        // find the k-th pivot
        let i_max = matrix
            .iter()
            .enumerate()
            .skip(h)
            .max_by_key(|(_, row)| row[k].abs())
            .unwrap()
            .0;

        if matrix[i_max][k].is_zero() {
            // No pivot in this column. Pass to next column.
            k += 1;
        } else {
            // swap rows
            matrix.swap(h, i_max);

            // for all rows below pivot ...
            for i in h + 1..matrix.len() {
                let f = matrix[i][k] / matrix[h][k];

                // fill with zeros the lower part of pivot column
                matrix[i][k] = Fraction::ZERO;

                // for all remaining elements in current row ...
                for j in k + 1..matrix[0].len() {
                    matrix[i][j] = matrix[i][j] - matrix[h][j] * f;
                }
            }

            // increase pivot row and column
            h += 1;
            k += 1;
        }
    }
}

/// Perform back substitution on the given matrix after Gaussian elimination has
/// been applied.
fn back_substitution(matrix: &[Vec<Fraction>]) -> Vec<Fraction> {
    let mut vars = vec![Fraction::ZERO; matrix[0].len()];
    for row in matrix.iter().rev() {
        let i = row.iter().position(|v| !v.is_zero()).unwrap();
        let mut sum = row[row.len() - 1];
        for j in i + 1..row.len() - 1 {
            if !row[j].is_zero() {
                sum = sum - (vars[j] * row[j]);
            }
        }
        vars[i] = sum / row[i];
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
    // it is the first variable and will thus be selected as pivot first. This
    // make the Gaussian elimination deterministic. The equation system is
    // determined for variable `SHOVEL`, so we don't need to move it.
    all.retain(|a| *a != "X");
    all.insert(0, "X");

    // save column number of each variable
    let indexes = all
        .iter()
        .enumerate()
        .map(|(i, a)| (*a, i))
        .collect::<HashMap<_, _>>();

    // parse input again and build two matrices for the x and y variables
    let mut matrix_x = vec![vec![Fraction::ZERO; all.len() + 1]; lines.len()];
    let mut matrix_y = vec![vec![Fraction::ZERO; all.len() + 1]; lines.len()];

    for (i, l) in lines.iter().enumerate() {
        let parts = l.split_ascii_whitespace().collect::<Vec<_>>();
        if l.contains("between") {
            let i0 = indexes[parts[0]];
            let i3 = indexes[parts[3]];
            let i5 = indexes[parts[5]];

            // parts[0].x = (parts[3].x + parts[5].x) / 2
            // => parts[0].x - 1/2*parts[3].x - 1/2*parts[5].x = 0
            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][i3] = Fraction::from(-1, 2);
            matrix_x[i][i5] = Fraction::from(-1, 2);

            // parts[0].y = (parts[3].y + parts[5].y) / 2
            // => parts[0].y - 1/2*parts[3].y - 1/2*parts[5].y = 0
            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][i3] = Fraction::from(-1, 2);
            matrix_y[i][i5] = Fraction::from(-1, 2);
        } else if l.contains("from") {
            let (x, y) = parts[2].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            let i0 = indexes[parts[0]];
            let i4 = indexes[parts[4]];

            // parts[0].x = parts[4].x + x
            // => parts[0].x - parts[4].x = x
            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][i4] = Fraction::from_i64(-1);
            matrix_x[i][all.len()] = Fraction::from_i64(x);

            // parts[0].y = parts[4].y + y
            // => parts[0].y - parts[4].y = y
            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][i4] = Fraction::from_i64(-1);
            matrix_y[i][all.len()] = Fraction::from_i64(y);
        } else {
            let (x, y) = parts[3].split_once(',').unwrap();
            let x = x.trim_prefix("+").parse::<i64>().unwrap();
            let y = y.trim_prefix("+").parse::<i64>().unwrap();

            let i0 = indexes[parts[0]];

            matrix_x[i][i0] = Fraction::from_i64(1);
            matrix_x[i][all.len()] = Fraction::from_i64(x);

            matrix_y[i][i0] = Fraction::from_i64(1);
            matrix_y[i][all.len()] = Fraction::from_i64(y);
        }
    }

    gauss(&mut matrix_x);
    let vars_x = back_substitution(&matrix_x);

    gauss(&mut matrix_y);
    let vars_y = back_substitution(&matrix_y);

    // part 1
    println!(
        "{},{}",
        vars_x[indexes["SHOVEL"]].n, vars_y[indexes["SHOVEL"]].n
    );

    // part 2
    println!("{},{}", vars_x[indexes["X"]].n, vars_y[indexes["X"]].n);
}
