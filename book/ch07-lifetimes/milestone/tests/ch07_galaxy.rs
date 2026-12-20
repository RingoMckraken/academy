//! Chapter 7 acceptance tests: loading the galaxy from a file.
//!
//! **This chapter's spec is behavioral: you design the API.** These tests
//! never call your code directly. They go through the `adapter` module
//! below, and *that's the part you edit*. Make each function's body call
//! whatever you built. Keep the signatures (the tests depend on them), and
//! leave the tests themselves alone.
//!
//! If an adapter function is awkward to write, that's design feedback
//! worth bringing to our review.

mod adapter {
    use drift::domain::World;

    /// A parse or validation error, flattened for the tests.
    pub struct Diagnostic {
        /// 1-based line of the problem.
        pub line: usize,
        /// 1-based column, counted in characters (not bytes).
        pub col: usize,
        /// Your error's `Display` output, exactly as a user would see it.
        pub display: String,
    }

    /// Parse and build a world from galaxy source text. No stock jitter:
    /// stock levels must be exactly as written.
    pub fn load(src: &str) -> Result<World, Diagnostic> {
        drift::galaxy::load(src).map_err(|e| Diagnostic {
            line: e.line,
            col: e.col,
            display: e.to_string(),
        })
    }

    /// The built-in galaxy that Drift ships with, without jitter.
    pub fn default_world() -> World {
        load(drift::galaxy::DEFAULT_GALAXY).unwrap_or_else(|d| panic!("{}", d.display))
    }

    /// The source text of each token, in order (strings with their quotes).
    /// Assumes the source lexes without errors.
    ///
    /// The return type borrows from `src`. Only a lexer whose tokens borrow
    /// the source (or carry spans into it) can implement this without
    /// leaking memory.
    pub fn token_texts(src: &str) -> Vec<&str> {
        drift::galaxy::Lexer::new(src)
            .map(|token| {
                let span = token.expect("the test source lexes").span;
                &src[span.start..span.end]
            })
            .collect()
    }

    /// Every lane once, as pairs of system names, in any order.
    pub fn lanes(world: &World) -> Vec<(String, String)> {
        let name = |id| {
            world
                .system(id)
                .expect("lanes join known systems")
                .name
                .clone()
        };
        world.lanes().map(|(a, b)| (name(a), name(b))).collect()
    }
}

use adapter::{Diagnostic, default_world, lanes, load, token_texts};
use drift::domain::{Commodity, Coord, Credits, Economy, Location, ShipClass, World};

const SAMPLE: &str = r#"# A small test galaxy
system Sol {
    at 0 0
    economy Industrial
    stock Machinery 60
    stock Water 200
}

system "Barnard's Star" {
    at 9 -5
    economy Mining
    stock Ore 400
}

lane Sol "Barnard's Star"

ship Kestrel {
    class Freighter
    docked Sol
}
ship "Long Haul" { class Hauler docked "barnard's star" }

player "Ada Vance" credits 2500
"#;

fn ok(src: &str) -> World {
    match load(src) {
        Ok(world) => world,
        Err(d) => panic!("expected the galaxy to load, got: {}", d.display),
    }
}

fn err(src: &str) -> Diagnostic {
    match load(src) {
        Ok(_) => panic!("expected an error for:\n{src}"),
        Err(d) => d,
    }
}

/// The diagnostic is at `line`:`col`, its message says so, and the message
/// contains every fragment.
fn assert_error(src: &str, line: usize, col: usize, fragments: &[&str]) {
    let d = err(src);
    assert_eq!(
        (d.line, d.col),
        (line, col),
        "wrong position for: {}",
        d.display
    );
    let prefix = format!("line {line}, col {col}");
    assert!(
        d.display.starts_with(&prefix),
        "{:?} should start with {prefix:?}",
        d.display
    );
    for fragment in fragments {
        assert!(
            d.display.contains(fragment),
            "{:?} should mention {fragment:?}",
            d.display
        );
    }
}

fn system<'w>(world: &'w World, name: &str) -> &'w drift::domain::StarSystem {
    world
        .system_by_name(name)
        .unwrap_or_else(|| panic!("no system {name}"))
}

fn sorted(mut pairs: Vec<(String, String)>) -> Vec<(String, String)> {
    for pair in &mut pairs {
        if pair.0 > pair.1 {
            std::mem::swap(&mut pair.0, &mut pair.1);
        }
    }
    pairs.sort();
    pairs
}

mod loading {
    use super::*;

    #[test]
    fn systems_with_positions_economies_and_stock() {
        let world = ok(SAMPLE);
        assert_eq!(world.systems().len(), 2);
        let sol = system(&world, "Sol");
        assert_eq!(sol.position, Coord::new(0, 0));
        assert_eq!(sol.economy, Economy::Industrial);
        assert_eq!(sol.market.stock_of(Commodity::Machinery), 60);
        assert_eq!(sol.market.stock_of(Commodity::Water), 200);
        assert_eq!(sol.market.stock_of(Commodity::Food), 0);

        let barnard = system(&world, "Barnard's Star");
        assert_eq!(barnard.position, Coord::new(9, -5), "negative numbers");
        assert_eq!(barnard.economy, Economy::Mining);
        assert_eq!(barnard.market.stock_of(Commodity::Ore), 400);
    }

    #[test]
    fn ships_dock_at_named_systems() {
        let world = ok(SAMPLE);
        assert_eq!(world.ships().len(), 2);
        let kestrel = world.ships().find(|s| s.name == "Kestrel").unwrap();
        assert_eq!(kestrel.class, ShipClass::Freighter);
        assert_eq!(kestrel.location, Location::Docked(system(&world, "Sol").id));
        let hauler = world.ships().find(|s| s.name == "Long Haul").unwrap();
        assert_eq!(hauler.class, ShipClass::Hauler);
        assert_eq!(
            hauler.location,
            Location::Docked(system(&world, "Barnard's Star").id),
            "system names are matched ignoring case"
        );
    }

    #[test]
    fn player_and_lanes() {
        let world = ok(SAMPLE);
        assert_eq!(world.player().name(), "Ada Vance");
        assert_eq!(world.player().credits(), Credits::new(2_500));
        assert_eq!(
            sorted(lanes(&world)),
            [("Barnard's Star".to_string(), "Sol".to_string())]
        );
    }

    #[test]
    fn ids_are_unique_and_follow_file_order() {
        let world = ok(SAMPLE);
        let sol = system(&world, "Sol").id;
        let barnard = system(&world, "Barnard's Star").id;
        assert!(sol < barnard, "earlier in the file, lower id");
    }

    #[test]
    fn order_doesnt_matter() {
        let world = ok(r#"
            lane Vega Sol
            ship Wren { docked Vega class Shuttle }
            system Vega { economy HighTech at 6 8 }
            system Sol { at 0 0 economy Industrial }
        "#);
        assert_eq!(world.systems().len(), 2);
        assert_eq!(lanes(&world).len(), 1);
        assert_eq!(world.ships().len(), 1);
    }

    #[test]
    fn layout_comments_and_escapes() {
        let world = ok(
            "system \"The \\\"Rim\\\"\"{at 1 2 economy Frontier}# trailing comment\n\
                        system Sol{at 0 0 economy Industrial stock food 5 stock FOOD 5}",
        );
        assert!(
            world.system_by_name("The \"Rim\"").is_some(),
            "escaped quotes"
        );
        assert_eq!(
            system(&world, "Sol").market.stock_of(Commodity::Food),
            10,
            "commodity names ignore case, and repeated stock adds up"
        );
    }

    #[test]
    fn an_empty_galaxy_is_valid() {
        let world = ok("# nothing here yet\n");
        assert_eq!(world.systems().len(), 0);
    }

    #[test]
    fn the_default_galaxy() {
        let world = default_world();
        let names: Vec<&str> = world.systems().map(|s| s.name.as_str()).collect();
        for expected in ["Sol", "Kepler", "Vega", "Barnard"] {
            assert!(names.contains(&expected), "{expected} missing: {names:?}");
        }
        assert!(world.ships().len() >= 2);
        assert!(lanes(&world).len() >= 3);
        assert!(world.player().credits() > Credits::ZERO);
    }

    #[test]
    fn the_seeded_starter_world_still_uses_it() {
        let seeded = drift::scenario::starter_world(7);
        let plain = default_world();
        let names = |w: &World| w.systems().map(|s| s.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&seeded), names(&plain));
        assert_eq!(seeded.ships().len(), plain.ships().len());
    }
}

mod lexing {
    use super::*;

    #[test]
    fn token_boundaries() {
        let src = "system \"Barnard's Star\" {at -3 4} # comment\nlane Sol Vega";
        assert_eq!(
            token_texts(src),
            [
                "system",
                "\"Barnard's Star\"",
                "{",
                "at",
                "-3",
                "4",
                "}",
                "lane",
                "Sol",
                "Vega"
            ]
        );
    }

    #[test]
    fn tokens_point_into_the_source() {
        let src = String::from("ship Kestrel { class Freighter }");
        let range = src.as_ptr() as usize..src.as_ptr() as usize + src.len();
        for text in token_texts(&src) {
            assert!(
                range.contains(&(text.as_ptr() as usize)),
                "{text:?} isn't a slice of the source"
            );
        }
    }

    #[test]
    fn comments_and_whitespace_produce_nothing() {
        assert!(token_texts("  # only a comment\n\t\n").is_empty());
    }
}

mod errors {
    use super::*;

    #[test]
    fn misspelled_economy_suggests_the_right_one() {
        assert_error(
            "system Kepler {\n    at 0 0\n    economy Agricultral\n}",
            3,
            13,
            &["Agricultral", "did you mean \"Agricultural\""],
        );
    }

    #[test]
    fn misspelled_commodity_and_class() {
        assert_error(
            "system Sol { at 0 0 economy Mining stock Machinary 5 }",
            1,
            42,
            &["Machinary", "\"Machinery\""],
        );
        assert_error(
            "system Sol { at 0 0 economy Mining }\nship Kestrel { class Fregiter docked Sol }",
            2,
            22,
            &["Fregiter", "\"Freighter\""],
        );
    }

    #[test]
    fn misspelled_keyword() {
        assert_error(
            "\n\nsystme Sol { at 0 0 economy Mining }",
            3,
            1,
            &["systme", "\"system\""],
        );
        assert_error(
            "system Sol { at 0 0 econmy Mining }",
            1,
            21,
            &["econmy", "\"economy\""],
        );
    }

    #[test]
    fn nothing_close_means_no_suggestion() {
        let d = err("system Sol { at 0 0 economy Bananas }");
        assert!(d.display.contains("Bananas"), "{}", d.display);
        assert!(!d.display.contains("did you mean"), "{}", d.display);
    }

    #[test]
    fn unknown_system_in_a_lane_counts_columns_in_characters() {
        assert_error(
            "system \"Café\" { at 0 0 economy Frontier }\nsystem Vega { at 1 1 economy HighTech }\nlane \"Café\" Vgea",
            3,
            13,
            &["Vgea", "\"Vega\""],
        );
    }

    #[test]
    fn ship_docked_at_an_unknown_system() {
        assert_error(
            "ship Wren { class Shuttle docked Nowhere }",
            1,
            34,
            &["Nowhere"],
        );
    }

    #[test]
    fn unterminated_string_points_at_the_opening_quote() {
        assert_error(
            "system Sol { at 0 0 economy Mining }\nship \"Kestrel { class Shuttle docked Sol }",
            2,
            6,
            &["unterminated"],
        );
    }

    #[test]
    fn unexpected_character() {
        assert_error("system Sol { at 0 0 @ }", 1, 21, &["'@'"]);
    }

    #[test]
    fn expected_a_number() {
        assert_error(
            "system Sol { at zero 0 economy Mining }",
            1,
            17,
            &["expected", "\"zero\""],
        );
    }

    #[test]
    fn missing_brace_reports_end_of_file() {
        let src = "system Sol {\n    at 0 0\n    economy Mining\n";
        assert_error(src, 4, 1, &["end of file"]);
    }

    #[test]
    fn negative_stock_is_out_of_range() {
        assert_error(
            "system Sol { at 0 0 economy Mining stock Ore -5 }",
            1,
            46,
            &["-5"],
        );
    }

    #[test]
    fn duplicates() {
        assert_error(
            "system Sol { at 0 0 economy Mining }\nsystem sol { at 1 1 economy Mining }",
            2,
            8,
            &["sol", "twice"],
        );
        assert_error(
            "system A { at 0 0 economy Mining }\nsystem B { at 1 1 economy Mining }\nlane A B\nlane B A",
            4,
            1,
            &["twice"],
        );
    }

    #[test]
    fn missing_required_attributes() {
        assert_error("system Sol {\n  at 0 0\n}", 1, 8, &["Sol", "economy"]);
        assert_error("system Sol { economy Mining }", 1, 8, &["Sol", "position"]);
        assert_error(
            "system Sol { at 0 0 economy Mining }\nship Wren { docked Sol }",
            2,
            6,
            &["Wren", "class"],
        );
    }

    #[test]
    fn a_lane_to_itself() {
        assert_error(
            "system Sol { at 0 0 economy Mining }\nlane Sol sol",
            2,
            10,
            &["itself"],
        );
    }

    #[test]
    fn errors_dont_leak_debug_formatting() {
        let d = err("system Sol { at 0 0 economy Agricultral }");
        for debug in ["Unknown {", "Some(", "Span", "kind:"] {
            assert!(!d.display.contains(debug), "{:?}", d.display);
        }
    }
}
