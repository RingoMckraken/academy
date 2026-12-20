// Copy of book/ch14-extra-mile/drills/tests/d01_serde.rs, run against the solution crate.
use std::time::Duration;

use ch14_drills_solution::d01_serde::{
    Credits, Item, Manifest, ShipEvent, Timer, manifest_from_json, manifest_from_toml,
};
use serde_json::{Value, json};

fn manifest() -> Manifest {
    Manifest {
        ship_name: "Kestrel".to_string(),
        max_tonnes: 40,
        captain: None,
        items: vec![Item {
            name: "Water".to_string(),
            qty: 5,
        }],
        is_priority: true,
    }
}

#[test]
fn keys_are_camel_case() {
    let value = serde_json::to_value(manifest()).unwrap();
    assert_eq!(value["shipName"], "Kestrel", "{value}");
    assert_eq!(value["maxTonnes"], 40, "{value}");
}

#[test]
fn a_field_can_be_renamed_on_its_own() {
    let value = serde_json::to_value(manifest()).unwrap();
    assert_eq!(value["priority"], true, "{value}");
    assert!(value.get("isPriority").is_none(), "{value}");
}

#[test]
fn a_missing_option_is_left_out_not_written_as_null() {
    let value = serde_json::to_value(manifest()).unwrap();
    assert!(value.get("captain").is_none(), "{value}");

    let mut with_captain = manifest();
    with_captain.captain = Some("Ada".to_string());
    let value = serde_json::to_value(with_captain).unwrap();
    assert_eq!(value["captain"], "Ada");
}

#[test]
fn the_whole_manifest_is_exactly_this() {
    assert_eq!(
        serde_json::to_value(manifest()).unwrap(),
        json!({
            "shipName": "Kestrel",
            "maxTonnes": 40,
            "items": [{ "name": "Water", "qty": 5 }],
            "priority": true,
        })
    );
}

#[test]
fn optional_fields_may_be_missing_from_the_input() {
    let m =
        manifest_from_json(r#"{"shipName": "Wren", "maxTonnes": 10, "priority": false}"#).unwrap();
    assert_eq!(m.captain, None);
    assert_eq!(m.items, vec![], "missing items means none");
}

#[test]
fn required_fields_may_not() {
    let e = manifest_from_json(r#"{"shipName": "Wren", "priority": false}"#).unwrap_err();
    assert!(e.contains("maxTonnes"), "{e}");
}

#[test]
fn an_unknown_key_is_an_error_naming_it() {
    let e = manifest_from_json(
        r#"{"shipName": "Wren", "maxTonnes": 10, "priority": false, "colour": "red"}"#,
    )
    .unwrap_err();
    assert!(e.contains("colour"), "{e}");
}

#[test]
fn the_same_type_reads_toml() {
    let m = manifest_from_toml(
        r#"
shipName = "Kestrel"
maxTonnes = 40
priority = true

[[items]]
name = "Water"
qty = 5
"#,
    )
    .unwrap();
    assert_eq!(m, manifest());
}

#[test]
fn enums_carry_their_tag_inside_the_object() {
    let cases = [
        (
            ShipEvent::Docked { at: 3 },
            json!({"type": "docked", "at": 3}),
        ),
        (
            ShipEvent::Departed { from: 1, to: 2 },
            json!({"type": "departed", "from": 1, "to": 2}),
        ),
        (ShipEvent::Destroyed, json!({"type": "destroyed"})),
    ];
    for (event, expected) in cases {
        assert_eq!(serde_json::to_value(&event).unwrap(), expected, "{event:?}");
        let back: ShipEvent = serde_json::from_value(expected).unwrap();
        assert_eq!(back, event);
    }
}

#[test]
fn a_newtype_is_just_its_number() {
    assert_eq!(
        serde_json::to_value(Credits { amount: 120 }).unwrap(),
        json!(120)
    );
    let back: Credits = serde_json::from_str("120").unwrap();
    assert_eq!(back, Credits { amount: 120 });
}

#[test]
fn a_duration_is_written_as_milliseconds() {
    let timer = Timer {
        name: "autosave".to_string(),
        every: Duration::from_millis(1500),
    };
    let value = serde_json::to_value(&timer).unwrap();
    assert_eq!(value, json!({"name": "autosave", "every": 1500}));
    let back: Timer = serde_json::from_value(value).unwrap();
    assert_eq!(back, timer);
}

#[test]
fn the_duration_format_works_in_toml_too() {
    let timer: Timer = toml::from_str("name = \"tick\"\nevery = 250\n").unwrap();
    assert_eq!(timer.every, Duration::from_millis(250));
}

#[test]
fn a_duration_too_long_to_write_is_an_error_not_a_wrong_number() {
    let timer = Timer {
        name: "forever".to_string(),
        every: Duration::MAX,
    };
    assert!(serde_json::to_value(&timer).is_err());
}

#[test]
fn values_round_trip() {
    let m = manifest();
    let text = serde_json::to_string(&m).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert!(value.is_object());
    assert_eq!(manifest_from_json(&text).unwrap(), m);
}
