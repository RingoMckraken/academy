// Copy of book/ch11-tui/drills/tests/d04_focus.rs, run against the solution crate.
use ch11_drills_solution::d04_focus::*;

fn press(form: &mut Form, keys: &str) -> Option<Vec<(String, String)>> {
    let mut last = None;
    for c in keys.chars() {
        last = form.handle(Key::Char(c));
    }
    last
}

fn charter() -> Form {
    Form::new(vec![
        Box::new(TextField::new("Ship")),
        Box::new(Stepper::new("Crew", 1, 4)),
        Box::new(TextField::new("Destination")),
    ])
    .unwrap()
}

#[test]
fn text_field_edits() {
    let mut field = TextField::new("Name");
    for key in [
        Key::Char('a'),
        Key::Char('b'),
        Key::Backspace,
        Key::Char('c'),
    ] {
        assert_eq!(field.handle(key), None);
    }
    assert_eq!(field.handle(Key::Enter), Some("ac".to_string()));
    field.handle(Key::Backspace);
    field.handle(Key::Backspace);
    field.handle(Key::Backspace);
    assert_eq!(field.value(), "", "backspace on empty is harmless");
}

#[test]
fn stepper_stays_in_range() {
    let mut crew = Stepper::new("Crew", 1, 3);
    crew.handle(Key::Char('-'));
    assert_eq!(crew.value, 1);
    for _ in 0..5 {
        crew.handle(Key::Char('+'));
    }
    assert_eq!(crew.value, 3);
    assert_eq!(crew.handle(Key::Char('x')), None);
    assert_eq!(crew.handle(Key::Enter), Some("3".to_string()));
}

#[test]
fn ring_wraps_both_ways() {
    let mut ring = FocusRing::new(vec!['a', 'b', 'c']).unwrap();
    ring.prev();
    assert_eq!(*ring.focused(), 'c');
    ring.next();
    ring.next();
    assert_eq!(*ring.focused(), 'b');
    let marks: Vec<bool> = ring.iter().map(|(focused, _)| focused).collect();
    assert_eq!(marks, [false, true, false]);
}

#[test]
fn an_empty_ring_cannot_exist() {
    assert!(FocusRing::<u8>::new(Vec::new()).is_none());
    assert!(Form::new(Vec::new()).is_none());
}

#[test]
fn keys_go_only_to_the_focused_field() {
    let mut form = charter();
    press(&mut form, "Wren");
    form.handle(Key::Tab);
    press(&mut form, "++x");
    assert_eq!(
        form.render(),
        ["  Ship: Wren", "▸ Crew: 3", "  Destination: "]
    );
}

#[test]
fn enter_moves_to_the_next_field_and_completes_on_the_last() {
    let mut form = charter();
    press(&mut form, "Kestrel");
    assert_eq!(form.handle(Key::Enter), None);
    press(&mut form, "+");
    assert_eq!(form.handle(Key::Enter), None);
    press(&mut form, "Vega");
    let done = form.handle(Key::Enter).expect("the form is complete");
    assert_eq!(
        done,
        [
            ("Ship".to_string(), "Kestrel".to_string()),
            ("Crew".to_string(), "2".to_string()),
            ("Destination".to_string(), "Vega".to_string()),
        ]
    );
}

#[test]
fn backtab_goes_back() {
    let mut form = charter();
    form.handle(Key::BackTab);
    press(&mut form, "Tau");
    assert_eq!(form.render()[2], "▸ Destination: Tau");
}

#[test]
fn fields_are_trait_objects() {
    // Any type implementing Field can join a form, including one the form
    // has never heard of.
    struct Always;
    impl Field for Always {
        fn label(&self) -> &str {
            "Ok?"
        }
        fn value(&self) -> String {
            "yes".to_string()
        }
        fn handle(&mut self, key: Key) -> Option<String> {
            (key == Key::Enter).then(|| self.value())
        }
    }
    let mut form = Form::new(vec![Box::new(Always)]).unwrap();
    assert_eq!(
        form.handle(Key::Enter),
        Some(vec![("Ok?".to_string(), "yes".to_string())])
    );
}
