// Copy of book/ch05-traits/drills/tests/d01_traits.rs, run against the solution crate.
use ch05_drills_solution::d01_traits::*;

#[test]
fn names_and_readings() {
    let mut t = Thermometer { celsius: 21.5 };
    assert_eq!(t.name(), "thermometer");
    assert_eq!(t.read(), 21.5);

    let mut c = Counter { count: 0 };
    assert_eq!(c.name(), "counter");
    assert_eq!(c.read(), 1.0);
    assert_eq!(c.read(), 2.0);
    assert_eq!(c.count, 2);

    let mut f = Faulty { id: 3 };
    assert_eq!(f.name(), "faulty 3");
    assert!(f.read().is_nan());
}

#[test]
fn default_average() {
    assert_eq!(Thermometer { celsius: 10.0 }.average(4), Some(10.0));
    // 1, 2, 3, 4 -> 2.5
    assert_eq!(Counter { count: 0 }.average(4), Some(2.5));
    assert_eq!(Counter { count: 0 }.average(0), None);
}

#[test]
fn overridden_average() {
    assert_eq!(Faulty { id: 1 }.average(10), None);
}

#[test]
fn blanket_summary() {
    assert_eq!(
        Thermometer { celsius: 21.46 }.summary(),
        "thermometer: 21.5"
    );
    assert_eq!(Counter { count: 9 }.summary(), "counter: 10.0");
}

#[test]
fn hottest_of_one_type() {
    let mut temps = [
        Thermometer { celsius: 5.0 },
        Thermometer { celsius: 30.0 },
        Thermometer { celsius: 30.0 },
        Thermometer { celsius: -2.0 },
    ];
    assert_eq!(hottest(&mut temps), Some(1));
    assert_eq!(hottest::<Thermometer>(&mut []), None);
}

#[test]
fn nan_never_wins() {
    let mut broken = [Faulty { id: 1 }, Faulty { id: 2 }];
    assert_eq!(hottest(&mut broken), None);
}

#[test]
fn hottest_reads_each_once() {
    let mut counters = [Counter { count: 5 }, Counter { count: 1 }];
    assert_eq!(hottest(&mut counters), Some(0));
    assert_eq!(counters[0].count, 6);
    assert_eq!(counters[1].count, 2);
}
