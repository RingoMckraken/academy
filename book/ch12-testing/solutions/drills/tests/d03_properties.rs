// Copy of book/ch12-testing/drills/tests/d03_properties.rs, run against the solution crate.
use ch12_drills_solution::d03_properties::*;
use proptest::prelude::*;

// --- Example tests first: they pin down what the properties can't --------

#[test]
fn encode_examples() {
    assert_eq!(encode(""), []);
    assert_eq!(encode("aaab"), [('a', 3), ('b', 1)]);
    assert_eq!(encode("abba"), [('a', 1), ('b', 2), ('a', 1)]);
    assert_eq!(encode("ééé"), [('é', 3)]);
}

#[test]
fn wrap_examples() {
    assert_eq!(wrap("the quick brown fox", 10), ["the quick", "brown fox"]);
    assert_eq!(wrap("  spaced   out  ", 20), ["spaced out"]);
    assert_eq!(wrap("a hyperspace jump", 5), ["a", "hyperspace", "jump"]);
    assert_eq!(wrap("", 5), Vec::<String>::new());
    assert_eq!(wrap("   ", 5), Vec::<String>::new());
    assert_eq!(wrap("über café", 5), ["über", "café"], "counts chars");
}

#[test]
fn average_examples() {
    assert_eq!(average_price(&[]), None);
    assert_eq!(average_price(&[10, 20]), Some(15));
    assert_eq!(average_price(&[1, 2]), Some(1));
}

// --- Properties --------------------------------------------------------------

proptest! {
    // Part A

    #[test]
    fn decode_undoes_encode(text in ".*") {
        prop_assert_eq!(decode(&encode(&text)), text);
    }

    #[test]
    fn decode_undoes_encode_on_runny_text(text in runny_text()) {
        prop_assert_eq!(decode(&encode(&text)), text);
    }

    #[test]
    fn runs_are_maximal(text in runny_text()) {
        let runs = encode(&text);
        prop_assert!(runs.iter().all(|&(_, n)| n > 0));
        for pair in runs.windows(2) {
            prop_assert_ne!(pair[0].0, pair[1].0, "runs {:?}", runs);
        }
    }

    // Part B

    #[test]
    fn wrapped_lines_fit(text in sentence(), width in 1usize..30) {
        for line in wrap(&text, width) {
            let len = line.chars().count();
            // Only a single long word may exceed the width.
            prop_assert!(len <= width || !line.contains(' '), "{:?} at {}", line, width);
        }
    }

    #[test]
    fn wrapping_keeps_every_word_in_order(text in sentence(), width in 1usize..30) {
        let before: Vec<&str> = text.split_whitespace().collect();
        let lines = wrap(&text, width);
        let after: Vec<&str> = lines.iter().flat_map(|l| l.split(' ')).collect();
        prop_assert_eq!(after, before);
    }

    /// Greedy: the first word of each line wouldn't have fit on the one
    /// before. Without this, one word per line would pass the other tests.
    #[test]
    fn lines_are_as_full_as_possible(text in sentence(), width in 1usize..30) {
        let lines = wrap(&text, width);
        for pair in lines.windows(2) {
            let first_word = pair[1].split(' ').next().unwrap();
            let joined = pair[0].chars().count() + 1 + first_word.chars().count();
            prop_assert!(joined > width, "{:?} could take {:?}", pair[0], first_word);
        }
    }

    // Part C: the strategies must generate what they promise.

    #[test]
    fn runny_text_uses_only_a_b_c(text in runny_text()) {
        prop_assert!(text.chars().all(|c| "abc".contains(c)), "{:?}", text);
    }

    #[test]
    fn sentences_are_lowercase_words_and_spaces(text in sentence()) {
        prop_assert!(text.chars().all(|c| c == ' ' || c.is_ascii_lowercase()), "{:?}", text);
        prop_assert!(text.split_whitespace().all(|w| w.len() <= 12));
        prop_assert!(text.split_whitespace().count() <= 20);
    }

    #[test]
    fn manifest_lines_round_trip(line in manifest_line()) {
        prop_assert_eq!(ManifestLine::parse(&line.to_text()), Some(line.clone()));
    }

    // Part D

    #[test]
    fn average_is_between_the_extremes(prices in prop::collection::vec(any::<u32>(), 1..20)) {
        let average = average_price(&prices).unwrap();
        prop_assert!(*prices.iter().min().unwrap() <= average);
        prop_assert!(average <= *prices.iter().max().unwrap());
    }
}

/// Strategies must cover their whole range, not just pass. Sample many
/// values and check the edges turn up.
#[test]
fn the_strategies_reach_their_edges() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    let mut runner = TestRunner::deterministic();
    let mut saw_repeat = false;
    let mut saw_two_word_commodity = false;
    let mut saw_padding = false;
    for _ in 0..500 {
        let text = runny_text().new_tree(&mut runner).unwrap().current();
        saw_repeat |= text.as_bytes().windows(2).any(|w| w[0] == w[1]);
        let line = manifest_line().new_tree(&mut runner).unwrap().current();
        saw_two_word_commodity |= line.commodity.contains(' ');
        let s = sentence().new_tree(&mut runner).unwrap().current();
        saw_padding |= s.starts_with(' ') || s.contains("  ");
    }
    assert!(saw_repeat, "runny_text never repeats a letter");
    assert!(
        saw_two_word_commodity,
        "manifest_line never makes two-word names"
    );
    assert!(saw_padding, "sentence never has extra spaces");
}
