use std::fs;

enum Button {
    Digit(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

/// Convert a decimal number to octal
fn to_oct(mut value: usize) -> usize {
    let mut result = 0;
    let mut multiplier = 1;
    while value > 0 {
        result += (value % 8) * multiplier;
        value /= 8;
        multiplier *= 10;
    }
    result
}

/// Replace all digits `a` in the given number with `b`
fn replace(mut value: usize, a: usize, b: usize) -> usize {
    if value == 0 {
        if a == 0 { b } else { value }
    } else {
        let mut result = 0;
        let mut multiplier = 1;
        while value > 0 {
            let d = value % 10;
            result += (if d == a { b } else { d }) * multiplier;
            value /= 10;
            multiplier *= 10;
        }
        result
    }
}

impl Button {
    /// Press a button and compute the new value
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Digit(d) => value * 10 + d,
            Button::Mul(d) => value * d,
            Button::Div(d) => value / d,
            Button::Replace(a, b) => replace(value, *a, *b),
            Button::Oct => to_oct(value),
            Button::Bksp => value / 10,
        }
    }
}

impl From<&str> for Button {
    /// Parse a button from a string
    fn from(button: &str) -> Self {
        let button = &button[1..button.len() - 1];
        if button == "oct" {
            Button::Oct
        } else if button == "bksp" {
            Button::Bksp
        } else if let Some(d) = button.strip_prefix("*") {
            Button::Mul(d.parse().unwrap())
        } else if let Some(d) = button.strip_prefix("/") {
            Button::Div(d.parse().unwrap())
        } else if button.contains("->") {
            let (a, b) = button.split_once("->").unwrap();
            Button::Replace(a.parse().unwrap(), b.parse().unwrap())
        } else {
            Button::Digit(button.parse().unwrap())
        }
    }
}

/// Recursion for part 1 - Try all buttons until we've pressed three
fn recurse1(value: usize, count: usize, buttons: &[Button], result: &mut [bool]) {
    if count == 3 {
        result[value] = true;
        return;
    }

    for b in buttons {
        recurse1(b.apply(value), count + 1, buttons, result);
    }
}

/// Recursion for part 2 - Try all buttons but make sure the value never exceeds
/// 9999. Stop early if we already know the current value.
fn recurse2(value: usize, buttons: &[Button], result: &mut [bool]) {
    if result[value] {
        return;
    }
    result[value] = true;

    for b in buttons {
        let new_value = b.apply(value);
        if new_value < 10000 {
            recurse2(new_value, buttons, result);
        }
    }
}

fn sum(result: Vec<bool>) -> usize {
    result
        .into_iter()
        .enumerate()
        .filter(|b| b.1)
        .map(|(n, _)| n)
        .sum()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    let buttons = input
        .trim()
        .split_ascii_whitespace()
        .map(Button::from)
        .collect::<Vec<_>>();

    // part 1
    let mut result = vec![false; 1000];
    recurse1(0, 0, &buttons, &mut result);
    println!("{}", sum(result));

    // part 2
    let mut result = vec![false; 10000];
    recurse2(0, &buttons, &mut result);
    println!("{}", sum(result));
}
