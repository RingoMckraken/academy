// Copy of book/ch14-extra-mile/drills/tests/d02_layers.rs, run against the solution crate.
use ch14_drills_solution::d02_layers::{
    Config, ConfigError, Partial, from_args, from_env, from_file, resolve,
};

fn host(h: &str) -> Partial {
    Partial {
        host: Some(h.to_string()),
        ..Partial::default()
    }
}

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        vars.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

#[test]
fn the_upper_layer_wins_where_it_has_an_opinion() {
    let base = Partial {
        host: Some("file".to_string()),
        port: Some(1),
        verbose: Some(true),
    };
    let over = Partial {
        port: Some(2),
        ..Partial::default()
    };
    assert_eq!(
        base.merge(over),
        Partial {
            host: Some("file".to_string()),
            port: Some(2),
            verbose: Some(true),
        }
    );
}

#[test]
fn an_empty_layer_changes_nothing() {
    let base = Partial {
        host: Some("h".to_string()),
        port: Some(1),
        verbose: Some(false),
    };
    assert_eq!(base.clone().merge(Partial::default()), base);
    assert_eq!(Partial::default().merge(base.clone()), base);
}

#[test]
fn finish_fills_in_defaults() {
    assert_eq!(
        host("h").finish(),
        Ok(Config {
            host: "h".to_string(),
            port: 8080,
            verbose: false,
        })
    );
}

#[test]
fn finish_needs_a_host() {
    assert_eq!(
        Partial::default().finish(),
        Err(ConfigError::Missing("host"))
    );
}

#[test]
fn resolve_layers_lowest_first() {
    let config = resolve([
        host("defaults"),
        Partial {
            port: Some(1),
            ..Partial::default()
        },
        host("cli"),
    ])
    .unwrap();
    assert_eq!(config.host, "cli");
    assert_eq!(config.port, 1);
}

#[test]
fn resolve_with_no_layers_is_missing_the_host() {
    assert_eq!(resolve([]), Err(ConfigError::Missing("host")));
}

#[test]
fn the_environment_uses_the_prefix() {
    let vars = [
        ("APP_HOST", "example"),
        ("APP_PORT", "9000"),
        ("APP_VERBOSE", "1"),
        ("OTHER_HOST", "nope"),
    ];
    assert_eq!(
        from_env("APP", env(&vars)),
        Ok(Partial {
            host: Some("example".to_string()),
            port: Some(9000),
            verbose: Some(true),
        })
    );
}

#[test]
fn empty_variables_are_unset() {
    let vars = [("APP_HOST", ""), ("APP_PORT", "")];
    assert_eq!(from_env("APP", env(&vars)), Ok(Partial::default()));
}

#[test]
fn a_bad_variable_names_itself_and_its_value() {
    let vars = [("APP_PORT", "lots")];
    assert_eq!(
        from_env("APP", env(&vars)),
        Err(ConfigError::Invalid {
            setting: "APP_PORT".to_string(),
            value: "lots".to_string(),
        })
    );
    let vars = [("APP_VERBOSE", "yes please")];
    assert!(matches!(
        from_env("APP", env(&vars)),
        Err(ConfigError::Invalid { setting, .. }) if setting == "APP_VERBOSE"
    ));
}

#[test]
fn arguments_by_hand() {
    assert_eq!(
        from_args(&["--port", "1", "--verbose", "--host", "h"]),
        Ok(Partial {
            host: Some("h".to_string()),
            port: Some(1),
            verbose: Some(true),
        })
    );
    assert_eq!(from_args(&[]), Ok(Partial::default()));
}

#[test]
fn argument_mistakes() {
    assert_eq!(
        from_args(&["--colour"]),
        Err(ConfigError::Unknown("--colour".to_string()))
    );
    assert!(matches!(
        from_args(&["--port"]),
        Err(ConfigError::Invalid { setting, .. }) if setting == "--port"
    ));
    assert!(matches!(
        from_args(&["--port", "x"]),
        Err(ConfigError::Invalid { value, .. }) if value == "x"
    ));
}

#[test]
fn a_simple_file() {
    let text = "# my settings\nhost = example\n\nport= 99\n";
    assert_eq!(
        from_file(text),
        Ok(Partial {
            host: Some("example".to_string()),
            port: Some(99),
            verbose: None,
        })
    );
}

#[test]
fn file_mistakes() {
    assert_eq!(
        from_file("colour = red"),
        Err(ConfigError::Unknown("colour".to_string()))
    );
    assert!(from_file("just some words").is_err());
    assert!(from_file("port = big").is_err());
}

#[test]
fn all_three_together() {
    let file = from_file("host = file\nport = 1\nverbose = true").unwrap();
    let vars = [("APP_PORT", "2")];
    let environment = from_env("APP", env(&vars)).unwrap();
    let args = from_args(&["--host", "cli"]).unwrap();
    assert_eq!(
        resolve([file, environment, args]),
        Ok(Config {
            host: "cli".to_string(),
            port: 2,
            verbose: true,
        })
    );
}
