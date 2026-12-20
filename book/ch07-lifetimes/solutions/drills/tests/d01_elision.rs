//! # Drill 1: lifetime puzzles (reference solution)
//!
//! Each fix comes with the error you should have seen and the rule behind
//! it. The error messages are worth reading in full: the compiler usually
//! suggests a fix, and for lifetimes its first suggestion is often *not*
//! the right one (puzzles 2 and 5).

// Puzzle 1: E0106, "missing lifetime specifier".
// Two reference inputs, so elision rule 2 ("one input → output gets its
// lifetime") doesn't apply, and there's no `&self` for rule 3. The compiler
// can't guess whether the result borrows `a` or `b`. Here it can be either,
// so both inputs share `'a`. That means "the result is valid while *both*
// are", and the caller gets the shorter of the two.
#[test]
fn puzzle_1_longest() {
    fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
        if b.len() > a.len() { b } else { a }
    }
    let sol = String::from("Sol");
    let barnard = String::from("Barnard");
    assert_eq!(longest(&sol, &barnard), "Barnard");
}

// Puzzle 2: E0106 again. The compiler suggests giving everything `'a`.
// Do that and the *function* compiles, but the test fails with E0597
// "`separators` does not live long enough": you promised the result might
// borrow `separators`, so `separators` must outlive `word`.
//
// The result only ever borrows `text`. Say exactly that: only `text` and
// the output share a lifetime, and `separators` gets its own (elided).
// Annotate what the result actually borrows, nothing more.
#[test]
fn puzzle_2_output_tied_to_the_right_input() {
    fn first_word<'t>(text: &'t str, separators: &[char]) -> &'t str {
        text.split(separators).next().unwrap_or("")
    }
    let line = String::from("Vega,HighTech");
    let word = {
        let separators = vec![',', ' '];
        first_word(&line, &separators)
    };
    assert_eq!(word, "Vega");
}

// Puzzle 3: E0106 on the field. A struct holding a reference must name the
// reference's lifetime as a parameter: `Cursor<'a>` reads "a Cursor that
// borrows something for 'a". The struct can't outlive what it borrows.
// Java and Go never ask this because the GC keeps the target alive.
#[test]
fn puzzle_3_struct_with_a_reference() {
    struct Cursor<'a> {
        text: &'a str,
        pos: usize,
    }
    let src = String::from("system Sol");
    let cursor = Cursor { text: &src, pos: 7 };
    assert_eq!(&cursor.text[cursor.pos..], "Sol");
}

// Puzzle 4: E0597, "`cursor` does not live long enough".
// Elision rule 3: with `&self`, the output gets `self`'s lifetime. So
// `rest(&self) -> &str` means "borrows the *cursor*", which dies at the end
// of the block. But the text came from `src`, which lives longer. Returning
// `&'a str` says "borrows what the cursor borrows", and that's true:
// `self.text` is a `&'a str`.
//
// This is the most common lifetime bug in parsers. A lexer's tokens must
// say `'src`, not borrow the lexer.
#[test]
fn puzzle_4_return_the_longer_lifetime() {
    struct Cursor<'a> {
        text: &'a str,
        pos: usize,
    }
    impl<'a> Cursor<'a> {
        fn rest(&self) -> &'a str {
            &self.text[self.pos..]
        }
    }
    let src = String::from("system Sol");
    let rest = {
        let cursor = Cursor { text: &src, pos: 7 };
        cursor.rest()
    };
    assert_eq!(rest, "Sol");
}

// Puzzle 5: E0106, and the compiler suggests `&'static str`. Take the
// suggestion and you get E0515, "cannot return reference to local
// variable". No annotation can help: `text` is dropped when `label`
// returns, so any reference to it would dangle. Lifetimes *describe*
// how long things live, they don't *extend* it.
//
// The fix is to return the owned `String`. When a function creates the
// data, it should hand over ownership. Stop fighting and own it.
#[test]
fn puzzle_5_returning_a_reference_to_a_local() {
    fn label(id: u32) -> String {
        format!("system #{id}")
    }
    assert_eq!(label(7), "system #7");
}

// Puzzle 6: "lifetime may not live long enough". Elided, the signature is
// `fn remember<'v, 'n, 'x>(names: &'v mut Vec<&'x str>, name: &'n str)`.
// Pushing a `&'n str` into a Vec of `&'x str` requires `'n: 'x` (name
// outlives the Vec's contents), and nothing says so. Naming one lifetime
// for both says "the name lives as long as the Vec's elements". The `&mut`
// on the Vec itself can keep its own short lifetime.
#[test]
fn puzzle_6_storing_a_borrow() {
    fn remember<'a>(names: &mut Vec<&'a str>, name: &'a str) {
        names.push(name);
    }
    let src = String::from("Sol Vega");
    let mut names = Vec::new();
    for word in src.split(' ') {
        remember(&mut names, word);
    }
    assert_eq!(names, ["Sol", "Vega"]);
}

// Puzzle 7: E0373, "closure may outlive the current function".
// `thread::spawn` requires `F: 'static`: the closure may run after this
// function returns, so it can't borrow anything local. `move` gives the
// closure ownership of `name`. An owned `String` is `'static` (it
// borrows nothing), even though it's dropped as soon as the thread ends.
// `T: 'static` means "doesn't borrow anything short-lived", not "lives
// forever". Drill 4 has more.
#[test]
fn puzzle_7_threads_need_static() {
    let name = String::from("Barnard");
    let handle = std::thread::spawn(move || name.len());
    assert_eq!(handle.join().unwrap(), 7);
}
