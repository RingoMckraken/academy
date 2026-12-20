// Copy of book/ch11-tui/drills/tests/d03_elm.rs, run against the solution crate.
use ch11_drills_solution::d03_elm::*;

fn arrive(name: &str) -> Msg {
    Msg::Arrive(name.to_string())
}

fn queue_of(names: &[&str]) -> Model {
    let mut model = Model::default();
    for name in names {
        update(&mut model, arrive(name));
    }
    model
}

#[test]
fn arriving_joins_the_queue_and_saves() {
    let mut model = Model::default();
    let effects = update(&mut model, arrive("Kestrel"));
    assert_eq!(model.queue, ["Kestrel"]);
    assert_eq!(model.status, "Kestrel joined the queue");
    assert_eq!(effects, [Effect::Save(vec!["Kestrel".to_string()])]);
}

#[test]
fn arriving_twice_is_refused() {
    let mut model = queue_of(&["Kestrel"]);
    let effects = update(&mut model, arrive("Kestrel"));
    assert!(effects.is_empty());
    assert_eq!(model.queue.len(), 1);
    assert_eq!(model.status, "Kestrel is already waiting");
}

#[test]
fn moving_stops_at_the_ends() {
    let mut model = queue_of(&["A", "B", "C"]);
    assert!(update(&mut model, Msg::Up).is_empty());
    assert_eq!(model.selected, 0);
    for _ in 0..5 {
        update(&mut model, Msg::Down);
    }
    assert_eq!(model.selected, 2);
    let mut empty = Model::default();
    update(&mut empty, Msg::Down);
    assert_eq!(empty.selected, 0);
}

#[test]
fn docking_notifies_then_saves() {
    let mut model = queue_of(&["A", "B", "C"]);
    update(&mut model, Msg::Down);
    let effects = update(&mut model, Msg::Dock);
    assert_eq!(
        effects,
        [
            Effect::Notify {
                ship: "B".to_string(),
                text: "cleared to dock".to_string()
            },
            Effect::Save(vec!["A".to_string(), "C".to_string()]),
        ]
    );
    assert_eq!(model.status, "Docking B");
    assert_eq!(model.selected, 1, "now on C");
}

#[test]
fn docking_the_last_ship_moves_the_highlight_up() {
    let mut model = queue_of(&["A", "B"]);
    update(&mut model, Msg::Down);
    update(&mut model, Msg::Dock);
    assert_eq!(model.selected, 0);
    update(&mut model, Msg::Dock);
    assert!(model.queue.is_empty());
    assert!(update(&mut model, Msg::Dock).is_empty());
    assert_eq!(model.status, "Nobody is waiting");
}

#[test]
fn save_results_become_status() {
    let mut model = Model::default();
    update(&mut model, Msg::Saved(Ok(())));
    assert_eq!(model.status, "Saved");
    update(&mut model, Msg::Saved(Err("disk full".to_string())));
    assert_eq!(model.status, "Save failed: disk full");
}

#[test]
fn view_draws_the_model() {
    let mut model = queue_of(&["A", "B"]);
    update(&mut model, Msg::Down);
    assert_eq!(
        view(&model),
        ["Waiting: 2", "  A", "> B", "B joined the queue"]
    );
    assert_eq!(view(&Model::default()), ["Waiting: 0"]);
}

#[test]
fn same_messages_same_model() {
    // Pure update means replay: the model is a function of the messages.
    let msgs = vec![arrive("A"), arrive("B"), Msg::Down, Msg::Dock, arrive("C")];
    let replay = |msgs: &[Msg]| {
        let mut model = Model::default();
        for msg in msgs {
            update(&mut model, msg.clone());
        }
        model
    };
    assert_eq!(replay(&msgs), replay(&msgs));
}

/// A fake: records every save, and fails when told to.
#[derive(Default)]
struct FakeStorage {
    saves: Vec<Vec<String>>,
    fail: bool,
}

impl Storage for FakeStorage {
    fn save(&mut self, queue: &[String]) -> Result<(), String> {
        self.saves.push(queue.to_vec());
        if self.fail {
            Err("disk full".to_string())
        } else {
            Ok(())
        }
    }
}

#[test]
fn the_runtime_performs_effects_and_feeds_results_back() {
    let mut model = Model::default();
    let mut storage = FakeStorage::default();
    let mut outbox = Vec::new();
    run(
        &mut model,
        vec![arrive("A"), arrive("B"), Msg::Dock],
        &mut storage,
        &mut outbox,
    );
    assert_eq!(model.queue, ["B"]);
    assert_eq!(storage.saves, [vec!["A"], vec!["A", "B"], vec!["B"]]);
    assert_eq!(outbox, ["A: cleared to dock"]);
    assert_eq!(model.status, "Saved", "the last Saved came back in");
}

#[test]
fn a_failed_save_is_reported_before_the_next_message() {
    let mut model = Model::default();
    let mut storage = FakeStorage {
        fail: true,
        ..FakeStorage::default()
    };
    let mut outbox = Vec::new();
    run(&mut model, vec![arrive("A")], &mut storage, &mut outbox);
    assert_eq!(model.status, "Save failed: disk full");
    // The result comes back *before* the next input: "A joined" would
    // otherwise be overwritten by "B joined" and the failure lost.
    run(
        &mut model,
        vec![arrive("B"), Msg::Up],
        &mut storage,
        &mut outbox,
    );
    assert_eq!(model.status, "Save failed: disk full");
}
