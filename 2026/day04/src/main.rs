use std::fs;

/// Try successively longer lists of instructions until we find one that
/// matches.
///
/// We produce each list of instructions by taking the first l characters (where
/// 1<=l<=input.len()) and then matching it with the input at positions l, l*2,
/// l*3, etc. Whenever our list of instructions contains a `?` character and the
/// input contains a real character at the corresponding position, we replace
/// the question mark with the real character. This way, we successively fill in
/// the blanks in the list of instructions. If we get to the end of the input
/// without finding any non-matching characters, we have found the fewest number
/// of instructions.
fn decrypt(input: &[u8]) -> usize {
    'outer: for l in 1..=input.len() {
        let mut instructions = input[0..l].to_vec();
        for i in (l..input.len()).step_by(l) {
            for j in 0..instructions.len() {
                if i + j >= input.len() {
                    // we got to the end
                    break;
                }

                if input[i + j] == b'?' {
                    // The input contains a question mark. We can skip this
                    // position as it does not matter.
                    continue;
                }

                if instructions[j] == b'?' {
                    // The list of instructions contains a question mark but the
                    // input has a real character. Replace the question mark
                    // with the real character, i.e. fill in the blank.
                    instructions[j] = input[i + j];
                } else if instructions[j] != input[i + j] {
                    // The list of instructions and the input did not match.
                    // Continue with the next length.
                    continue 'outer;
                }
            }
        }
        return instructions.len();
    }

    unreachable!("All input strings are decodable");
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Could not read file");

    // part 1
    println!(
        "{}",
        input.lines().map(|l| decrypt(l.as_bytes())).sum::<usize>()
    );

    // part 2
    println!("{}", decrypt(input.trim().replace("\n", "").as_bytes()));
}
