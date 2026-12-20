//! # Drill 1: lifetime puzzles
//!
//! Seven small pieces of code that don't compile because of lifetimes.
//! Like Chapter 2's borrow puzzles, each puzzle's code is **commented out**,
//! so this file compiles as delivered. For each puzzle:
//!
//! 1. Uncomment its code: select the lines and press Cmd+/ in RustRover.
//!    Delete the `todo!()` line too.
//! 2. **Predict** what the compiler will say, and which elision rule
//!    (README section 3) is involved. Then run
//!    `cargo test -p ch07-drills --test d01_elision` and read the *whole* error.
//! 3. Fix it.
//!
//! Rules:
//! - Fix **signatures and types**, not the test logic. Every assert must
//!   keep checking the same value, and the code that drops or scopes things
//!   early must stay: it's there to prove your lifetimes are right.
//! - No `.clone()`, `.to_string()` or `.to_owned()` in fixes, **except**
//!   puzzle 5, where owning the data *is* the answer.
//!
//! Until you start, each puzzle fails with its `todo!()` message. That's expected.

// ---------------------------------------------------------------------------
// Puzzle 1: the longer of two names.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_1_longest() {
    // fn longest(a: &str, b: &str) -> &str {
    //     if b.len() > a.len() { b } else { a }
    // }
    // let sol = String::from("Sol");
    // let barnard = String::from("Barnard");
    // assert_eq!(longest(&sol, &barnard), "Barnard");
    todo!("puzzle 1: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 2: the first word, with the separators thrown away early.
// Hint: the obvious fix compiles the function but not the test.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_2_output_tied_to_the_right_input() {
    // fn first_word(text: &str, separators: &[char]) -> &str {
    //     text.split(separators).next().unwrap_or("")
    // }
    // let line = String::from("Vega,HighTech");
    // let word = {
    //     let separators = vec![',', ' '];
    //     first_word(&line, &separators)
    // }; // `separators` is dropped here, but `word` lives on
    // assert_eq!(word, "Vega");
    todo!("puzzle 2: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 3: a struct that holds a borrowed `&str`.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_3_struct_with_a_reference() {
    // struct Cursor {
    //     text: &str,
    //     pos: usize,
    // }
    // let src = String::from("system Sol");
    // let cursor = Cursor { text: &src, pos: 7 };
    // assert_eq!(&cursor.text[cursor.pos..], "Sol");
    todo!("puzzle 3: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 4: the cursor is temporary, but the text it points into isn't.
// The struct compiles. The test doesn't. Change one signature.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_4_return_the_longer_lifetime() {
    // struct Cursor<'a> {
    //     text: &'a str,
    //     pos: usize,
    // }
    // impl<'a> Cursor<'a> {
    //     fn rest(&self) -> &str {
    //         &self.text[self.pos..]
    //     }
    // }
    // let src = String::from("system Sol");
    // let rest = {
    //     let cursor = Cursor { text: &src, pos: 7 };
    //     cursor.rest()
    // }; // the cursor is gone; `src` is still here
    // assert_eq!(rest, "Sol");
    todo!("puzzle 4: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 5: no lifetime annotation can fix this one.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_5_returning_a_reference_to_a_local() {
    // fn label(id: u32) -> &str {
    //     let text = format!("system #{id}");
    //     &text
    // }
    // assert_eq!(label(7), "system #7");
    todo!("puzzle 5: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 6: collecting borrowed names into a Vec.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_6_storing_a_borrow() {
    // fn remember(names: &mut Vec<&str>, name: &str) {
    //     names.push(name);
    // }
    // let src = String::from("Sol Vega");
    // let mut names = Vec::new();
    // for word in src.split(' ') {
    //     remember(&mut names, word);
    // }
    // assert_eq!(names, ["Sol", "Vega"]);
    todo!("puzzle 6: uncomment the code above and make it compile");
}

// ---------------------------------------------------------------------------
// Puzzle 7: counting a name's letters on another thread.
// ---------------------------------------------------------------------------
#[test]
fn puzzle_7_threads_need_static() {
    // let name = String::from("Barnard");
    // let handle = std::thread::spawn(|| name.len());
    // assert_eq!(handle.join().unwrap(), 7);
    todo!("puzzle 7: uncomment the code above and make it compile");
}
