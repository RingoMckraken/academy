//! # Drill 4: `Result`, `?`, and error enums (reference solution)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoordError {
    WrongShape(String),
    NotANumber(String),
    OutOfRange(i64),
}

pub fn parse_coord(text: &str) -> Result<(i32, i32), CoordError> {
    let Some((x, y)) = text.split_once(',') else {
        return Err(CoordError::WrongShape(text.to_string()));
    };
    if y.contains(',') {
        return Err(CoordError::WrongShape(text.to_string()));
    }
    Ok((parse_axis(x)?, parse_axis(y)?))
}

// A small helper keeps parse_coord readable, and each step's error is
// explicit: map_err for the parse, then a guard for the range.
fn parse_axis(part: &str) -> Result<i32, CoordError> {
    let part = part.trim();
    let value: i64 = part
        .parse()
        .map_err(|_| CoordError::NotANumber(part.to_string()))?;
    if !(-1000..=1000).contains(&value) {
        return Err(CoordError::OutOfRange(value));
    }
    // In range, so this can't fail. `expect` documents why.
    Ok(i32::try_from(value).expect("range-checked above"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    MissingAt,
    EmptyName,
    Coord(CoordError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartError {
    pub line: usize,
    pub error: LineError,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waypoint {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

// `.ok_or(...)?` turns "no @" into an error. `map_err(LineError::Coord)`
// works because a tuple variant is also a function: CoordError -> LineError.
pub fn parse_line(line: &str) -> Result<Waypoint, LineError> {
    let (name, coord) = line.split_once('@').ok_or(LineError::MissingAt)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(LineError::EmptyName);
    }
    let (x, y) = parse_coord(coord).map_err(LineError::Coord)?;
    Ok(Waypoint {
        name: name.to_string(),
        x,
        y,
    })
}

pub fn parse_chart(text: &str) -> Result<Vec<Waypoint>, ChartError> {
    let mut waypoints = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let waypoint = parse_line(trimmed).map_err(|error| ChartError {
            line: index + 1,
            error,
        })?;
        waypoints.push(waypoint);
    }
    Ok(waypoints)
}
