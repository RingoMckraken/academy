//! Export a world as JSON, and import it back.
//!
//! The domain types (`World`, `Ship`, `Commodity`...) don't derive
//! `Serialize`. Instead this module has its own **file types**
//! (`WorldFile`, `ShipFile`...), plain data shaped like the file, and
//! converts between the two. That's more code than sprinkling
//! `#[derive(Serialize)]` on the domain, and it's worth it:
//!
//! - **The file format is a promise to other people** (players' exports,
//!   tools that read them). It can't change every time an internal type
//!   does, like `World`'s storage did in Chapter 13.
//! - **Import is validation.** A file can say anything: a ship docked at a
//!   system that doesn't exist, cargo that doesn't fit. Converting a
//!   `WorldFile` into a `World` goes through the domain's own
//!   constructors, which check those rules, instead of trusting the file.
//! - The domain doesn't depend on `serde` at all.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::domain::{
    Commodity, Coord, Credits, Economy, FixedPricing, Location, Player, ScarcityPricing, Ship,
    ShipClass, ShipId, StarSystem, SystemId, World,
};

/// The format version this build writes and reads. Bump it when the
/// format changes in a way older builds can't read.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorldFile {
    version: u32,
    tick: u64,
    player: PlayerFile,
    pricing: String,
    systems: Vec<SystemFile>,
    lanes: Vec<(u32, u32)>,
    ships: Vec<ShipFile>,
    price_history: Vec<HistoryFile>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerFile {
    name: String,
    credits: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SystemFile {
    id: u32,
    name: String,
    x: i32,
    y: i32,
    economy: String,
    /// Commodity name to quantity, only for what's in stock. A map, so
    /// the file reads `"Water": 120`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    stock: BTreeMap<String, u32>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShipFile {
    id: u32,
    name: String,
    class: String,
    location: LocationFile,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    route: Vec<u32>,
    /// A list, not a map: a hold keeps its stacks in loading order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    cargo: Vec<CargoFile>,
}

/// An enum in the file. Serde's default "externally tagged" form writes
/// `{"docked": {"at": 3}}` or `{"in_transit": {"from": 1, ...}}`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum LocationFile {
    Docked {
        at: u32,
    },
    InTransit {
        from: u32,
        to: u32,
        ticks_remaining: u32,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CargoFile {
    commodity: String,
    quantity: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryFile {
    system: u32,
    commodity: String,
    /// Oldest first.
    prices: Vec<u64>,
}

/// Why an import failed.
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    /// Not JSON, or not the shape of an export. serde_json's error, the
    /// source, says where ("missing field `tick` at line 1 column 120").
    /// Chapter 4's rule: say it in the message *or* make it the source,
    /// never both, or every report prints it twice.
    #[error("not a Drift export")]
    Format(#[from] serde_json::Error),
    #[error("this export is format version {found}; this build reads version {FORMAT_VERSION}")]
    Version { found: u32 },
    /// Valid JSON of the right shape, but it describes an impossible world.
    #[error("invalid export: {0}")]
    Invalid(String),
}

/// The world as pretty-printed JSON, ending in a newline.
pub fn export(world: &World) -> String {
    let file = to_file(world);
    let mut text = serde_json::to_string_pretty(&file).expect("plain data always serializes");
    text.push('\n');
    text
}

/// Rebuild a world from an export.
pub fn import(text: &str) -> Result<World, ImportError> {
    // Read just the version first, ignoring everything else, so a file
    // from a newer build fails with "newer version" rather than with
    // whatever field it added.
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let VersionOnly { version } = serde_json::from_str(text)?;
    if version != FORMAT_VERSION {
        return Err(ImportError::Version { found: version });
    }
    let file: WorldFile = serde_json::from_str(text)?;
    from_file(file).map_err(ImportError::Invalid)
}

fn to_file(world: &World) -> WorldFile {
    let systems = world
        .systems()
        .map(|s| SystemFile {
            id: s.id.0,
            name: s.name.clone(),
            x: s.position.x,
            y: s.position.y,
            economy: s.economy.name().to_string(),
            stock: Commodity::ALL
                .into_iter()
                .filter(|&c| s.market.stock_of(c) > 0)
                .map(|c| (c.name().to_string(), s.market.stock_of(c)))
                .collect(),
        })
        .collect();
    let ships = world
        .ships()
        .map(|ship| ShipFile {
            id: ship.id.0,
            name: ship.name.clone(),
            class: ship.class.name().to_string(),
            location: match ship.location {
                Location::Docked(at) => LocationFile::Docked { at: at.0 },
                Location::InTransit {
                    from,
                    to,
                    ticks_remaining,
                } => LocationFile::InTransit {
                    from: from.0,
                    to: to.0,
                    ticks_remaining,
                },
            },
            route: ship.route.iter().map(|id| id.0).collect(),
            cargo: ship
                .cargo
                .stacks()
                .iter()
                .map(|stack| CargoFile {
                    commodity: stack.commodity.name().to_string(),
                    quantity: stack.quantity,
                })
                .collect(),
        })
        .collect();
    let mut price_history = Vec::new();
    for system in world.systems() {
        for commodity in Commodity::ALL {
            if let Some(history) = world.price_history(system.id, commodity) {
                price_history.push(HistoryFile {
                    system: system.id.0,
                    commodity: commodity.name().to_string(),
                    prices: history.iter().map(|p| p.amount()).collect(),
                });
            }
        }
    }
    WorldFile {
        version: FORMAT_VERSION,
        tick: world.current_tick(),
        player: PlayerFile {
            name: world.player().name().to_string(),
            credits: world.player().credits().amount(),
        },
        pricing: world.pricing().name().to_string(),
        systems,
        lanes: world.lanes().map(|(a, b)| (a.0, b.0)).collect(),
        ships,
        price_history,
    }
}

/// Every check that can fail says what and where, so a hand-edited file
/// can be fixed.
fn from_file(file: WorldFile) -> Result<World, String> {
    let mut world = World::new();
    world.set_tick(file.tick);
    *world.player_mut() = Player::new(file.player.name, Credits::new(file.player.credits));
    match file.pricing.as_str() {
        "scarcity" => world.set_pricing(ScarcityPricing::default()),
        "fixed" => world.set_pricing(FixedPricing),
        other => return Err(format!("unknown pricing model {other:?}")),
    }

    let commodity = |name: &str| {
        Commodity::from_name(name).ok_or_else(|| format!("unknown commodity {name:?}"))
    };

    let mut system_ids = HashSet::new();
    for s in file.systems {
        if !system_ids.insert(s.id) {
            return Err(format!("two systems have id {}", s.id));
        }
        let economy = Economy::from_name(&s.economy)
            .ok_or_else(|| format!("system {}: unknown economy {:?}", s.id, s.economy))?;
        let mut system = StarSystem::new(SystemId(s.id), s.name, Coord::new(s.x, s.y), economy);
        for (name, quantity) in &s.stock {
            system.market.add_stock(commodity(name)?, *quantity);
        }
        world.add_system(system);
    }
    let known = |id: u32, what: &str| {
        if system_ids.contains(&id) {
            Ok(SystemId(id))
        } else {
            Err(format!("{what} refers to unknown system {id}"))
        }
    };

    for (a, b) in file.lanes {
        let (a, b) = (known(a, "a lane")?, known(b, "a lane")?);
        if !world.add_lane(a, b) {
            return Err(format!("invalid lane {} - {}", a.0, b.0));
        }
    }

    let mut ship_ids = HashSet::new();
    for s in file.ships {
        if !ship_ids.insert(s.id) {
            return Err(format!("two ships have id {}", s.id));
        }
        let what = format!("ship {}", s.id);
        let class = ShipClass::from_name(&s.class)
            .ok_or_else(|| format!("{what}: unknown class {:?}", s.class))?;
        let location = match s.location {
            LocationFile::Docked { at } => Location::Docked(known(at, &what)?),
            LocationFile::InTransit {
                from,
                to,
                ticks_remaining,
            } => Location::InTransit {
                from: known(from, &what)?,
                to: known(to, &what)?,
                ticks_remaining,
            },
        };
        let home = match location {
            Location::Docked(at) => at,
            Location::InTransit { from, .. } => from,
        };
        let mut ship = Ship::new(ShipId(s.id), s.name, class, home);
        ship.location = location;
        for stop in s.route {
            ship.route.push_back(known(stop, &what)?);
        }
        for c in s.cargo {
            ship.cargo
                .load(commodity(&c.commodity)?, c.quantity)
                .map_err(|e| format!("{what}: {e}"))?;
        }
        world.add_ship(ship);
    }

    for h in file.price_history {
        let system = known(h.system, "price history")?;
        let c = commodity(&h.commodity)?;
        for price in h.prices {
            world.record_price(system, c, Credits::new(price));
        }
    }
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::starter_world;

    #[test]
    fn round_trip() {
        let mut world = starter_world(5);
        for _ in 0..40 {
            world.advance();
        }
        let back = import(&export(&world)).unwrap();
        assert_eq!(back.dump(), world.dump());
    }

    #[test]
    fn a_newer_version_is_refused_by_name() {
        let text = export(&starter_world(1)).replace("\"version\": 1", "\"version\": 7");
        let err = import(&text).unwrap_err();
        assert!(matches!(err, ImportError::Version { found: 7 }), "{err}");
    }

    #[test]
    fn a_ship_at_an_unknown_system_is_refused() {
        let text = export(&starter_world(1)).replacen("\"at\": 1", "\"at\": 99", 1);
        let err = import(&text).unwrap_err().to_string();
        assert!(err.contains("unknown system 99"), "{err}");
    }
}
