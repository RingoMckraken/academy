// Copy of book/ch05-traits/drills/tests/d03_dyn.rs, run against the solution crate.
use ch05_drills_solution::d03_dyn::*;

fn hull() -> Hull {
    let mut hull = Hull::default();
    hull.fit(Shield { level: 3 });
    hull.fit(Engine { running: true });
    hull.fit(SolarPanel { ticks_in_sun: 0 });
    hull
}

#[test]
fn a_mixed_collection() {
    let hull = hull();
    assert_eq!(hull.module_names(), ["shield", "engine", "solar panel"]);
    assert_eq!(hull.total_power(), 30 + 25 + 5);
}

#[test]
fn engines_draw_only_when_running() {
    assert_eq!(Engine { running: false }.power_draw(), 0);
}

#[test]
fn tick_reaches_every_module() {
    let mut hull = hull();
    hull.tick();
    hull.tick();
    // The test can't read SolarPanel's field through `dyn Module`, because the
    // concrete type is erased. It can only observe what the trait exposes.
    assert_eq!(hull.total_power(), 30 + 25 + 3);
    for _ in 0..10 {
        hull.tick();
    }
    assert_eq!(hull.total_power(), 30 + 25, "never below 0");
}

#[test]
fn borrowed_trait_objects() {
    assert_eq!(describe(&Shield { level: 2 }), "shield (20 MW)");
    let hull = hull();
    let lines: Vec<String> = hull.modules.iter().map(|m| describe(m.as_ref())).collect();
    assert_eq!(
        lines,
        ["shield (30 MW)", "engine (25 MW)", "solar panel (5 MW)"]
    );
}

#[test]
fn generic_version_needs_one_type() {
    let shields = [Shield { level: 1 }, Shield { level: 4 }];
    assert_eq!(total_power_of(&shields), 50);
    // This would not compile: an array's elements must all be one type.
    // let mixed = [Shield { level: 1 }, Engine { running: true }];
}
