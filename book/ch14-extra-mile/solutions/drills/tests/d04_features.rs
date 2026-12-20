// Copy of book/ch14-extra-mile/drills/tests/d04_features.rs, run against the solution crate.
//! Run twice:
//!
//! ```text
//! cargo test -p ch14-drills --test d04_features
//! cargo test -p ch14-drills --test d04_features --features metric
//! ```
//!
//! Each run compiles only one of the two modules below. In RustRover, the
//! one that's switched off is greyed out.

use ch14_drills_solution::d04_features::{
    BuildInfo, build_info, distance_unit, format_distance, version_line,
};

#[test]
fn build_info_knows_the_version_and_profile() {
    let info = build_info();
    assert_eq!(info.version, "0.1.0", "from Cargo.toml");
    // `cargo test` builds with debug assertions on.
    assert!(info.debug);
}

#[test]
fn version_lines() {
    let debug = BuildInfo {
        version: "1.2.3",
        debug: true,
        features: vec!["metric", "sync"],
    };
    assert_eq!(
        version_line("freight", &debug),
        "freight 1.2.3 (debug, features: metric, sync)"
    );
    let release = BuildInfo {
        version: "1.2.3",
        debug: false,
        features: vec![],
    };
    assert_eq!(
        version_line("freight", &release),
        "freight 1.2.3 (release, no features)"
    );
}

#[cfg(not(feature = "metric"))]
mod without_metric {
    use super::*;

    #[test]
    fn distances_are_in_light_years() {
        assert_eq!(distance_unit(), "ly");
        assert_eq!(format_distance(4.2), "4.2 ly");
        assert_eq!(format_distance(10.0), "10.0 ly");
    }

    #[test]
    fn no_features_are_listed() {
        assert_eq!(build_info().features, Vec::<&str>::new());
    }
}

#[cfg(feature = "metric")]
mod with_metric {
    use super::*;
    use ch14_drills_solution::d04_features::KM_PER_LY;

    #[test]
    fn distances_are_in_kilometres() {
        assert_eq!(distance_unit(), "km");
        assert_eq!(format_distance(4.2), "3.973e13 km");
        assert_eq!(format_distance(1.0), format!("{KM_PER_LY:.3e} km"));
    }

    #[test]
    fn metric_is_listed() {
        assert_eq!(build_info().features, vec!["metric"]);
    }
}
