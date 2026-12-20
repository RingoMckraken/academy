// Copy of book/ch12-testing/drills/tests/d02_fakes.rs, run against the solution crate.
use ch12_drills_solution::d02_fakes::*;

fn sent_to(notifier: &RecordingNotifier) -> Vec<String> {
    notifier.sent().into_iter().map(|(to, _)| to).collect()
}

#[test]
fn the_fake_clock_moves_only_when_told() {
    let clock = FakeClock::new();
    assert_eq!(clock.now(), 0);
    clock.advance(30);
    clock.advance(5);
    assert_eq!(clock.now(), 35);
}

#[test]
fn the_recording_notifier_records_and_fails_on_demand() {
    let notifier = RecordingNotifier::new();
    notifier.send("Wren", "hello").unwrap();
    notifier.fail_with("no signal");
    assert_eq!(notifier.send("Wren", "again"), Err("no signal".to_string()));
    notifier.recover();
    notifier.send("Kestrel", "hi").unwrap();
    assert_eq!(
        notifier.sent(),
        [
            ("Wren".to_string(), "hello".to_string()),
            ("Kestrel".to_string(), "hi".to_string())
        ]
    );
}

#[test]
fn healthy_fuel_sends_nothing() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    assert_eq!(monitor.report("Wren", 20), Alert::None);
    assert!(notifier.sent().is_empty());
}

#[test]
fn low_fuel_alerts_with_the_level() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    assert_eq!(monitor.report("Wren", 7), Alert::Sent);
    assert_eq!(
        notifier.sent(),
        [("Wren".to_string(), "Wren: fuel low (7)".to_string())]
    );
}

#[test]
fn repeat_alerts_wait_for_the_cooldown() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    monitor.report("Wren", 7);
    clock.advance(59);
    assert_eq!(monitor.report("Wren", 6), Alert::Suppressed);
    clock.advance(1);
    assert_eq!(monitor.report("Wren", 5), Alert::Sent);
    assert_eq!(sent_to(&notifier), ["Wren", "Wren"]);
}

#[test]
fn cooldowns_are_per_ship() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    monitor.report("Wren", 7);
    assert_eq!(monitor.report("Kestrel", 3), Alert::Sent);
    assert_eq!(sent_to(&notifier), ["Wren", "Kestrel"]);
}

#[test]
fn refuelling_resets_the_cooldown() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    monitor.report("Wren", 7);
    assert_eq!(monitor.report("Wren", 50), Alert::None);
    assert_eq!(monitor.report("Wren", 4), Alert::Sent, "a new drop");
}

#[test]
fn a_failed_send_is_retried_next_time() {
    let (clock, notifier) = (FakeClock::new(), RecordingNotifier::new());
    let mut monitor = FuelMonitor::new(&clock, &notifier, 20, 60);
    notifier.fail_with("no signal");
    assert_eq!(
        monitor.report("Wren", 7),
        Alert::Failed("no signal".to_string())
    );
    notifier.recover();
    assert_eq!(
        monitor.report("Wren", 7),
        Alert::Sent,
        "no cooldown after a failure"
    );
}

#[test]
fn the_monitor_also_works_with_owned_fakes_and_trait_objects() {
    // Generic over `C: Clock`: an owned fake works, and so does a
    // `&dyn Clock`, thanks to the blanket impl for references.
    let clock: Box<dyn Clock> = Box::new(FakeClock::new());
    let mut monitor = FuelMonitor::new(&*clock, RecordingNotifier::new(), 20, 60);
    assert_eq!(monitor.report("Wren", 1), Alert::Sent);
}
