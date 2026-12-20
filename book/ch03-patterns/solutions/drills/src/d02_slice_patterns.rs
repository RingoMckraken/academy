//! # Drill 2: slice patterns (reference solution)

// let-else with a slice pattern: if the shape is wrong, bail out. `?` on the
// Options from `.ok()` handles the parse failures.
pub fn parse_coords(tokens: &[&str]) -> Option<(i32, i32)> {
    let [x, y] = tokens else {
        return None;
    };
    Some((x.parse().ok()?, y.parse().ok()?))
}

pub fn route_summary(stops: &[&str]) -> String {
    match stops {
        [] => "nowhere".to_string(),
        [only] => format!("stay at {only}"),
        [from, to] => format!("{from} to {to}"),
        [from, middle @ .., to] => {
            let n = middle.len();
            let unit = if n == 1 { "stop" } else { "stops" };
            format!("{from} to {to} via {n} {unit}")
        }
    }
}

// `[.., a, b, c]` only matches slices with at least 3 elements, so no
// length check is needed.
pub fn ends_in_spike(prices: &[u32]) -> bool {
    match prices {
        [.., a, b, c] => b > a && b > c,
        _ => false,
    }
}

pub fn sum_recursive(values: &[u32]) -> u64 {
    match values {
        [] => 0,
        [first, rest @ ..] => u64::from(*first) + sum_recursive(rest),
    }
}

pub fn scanner(words: &[&str]) -> String {
    match words {
        [] => "no command".to_string(),
        ["ping"] => "pong".to_string(),
        ["scan"] => "scanning all sectors".to_string(),
        ["scan", sector] => format!("scanning sector {sector}"),
        ["scan", ..] => "scan takes at most one sector".to_string(),
        [other, ..] => format!("unknown: {other}"),
    }
}
