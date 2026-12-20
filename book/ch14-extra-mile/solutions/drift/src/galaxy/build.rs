use std::collections::HashMap;

use super::diagnostics::suggest;
use super::error::{GalaxyError, GalaxyErrorKind};
use super::parser::{Doc, Name};
use crate::domain::{Credits, Player, ScarcityPricing, Ship, ShipId, StarSystem, SystemId, World};

/// Turn a parsed `Doc` into a `World`: check what the grammar can't (names
/// exist, nothing is defined twice, required attributes are present) and
/// copy every name into an owned `String`.
///
/// This is where the borrowing ends. The `World` owns its data and has no
/// lifetime parameter, so it can outlive the source text.
pub fn build(doc: &Doc<'_>, src: &str) -> Result<World, GalaxyError> {
    let error = |span, kind| GalaxyError::new(src, span, kind);
    let mut world = World::new();
    world.set_pricing(ScarcityPricing::default());

    // Lowercased name → id, so lookups ignore case like the rest of Drift.
    let mut ids: HashMap<String, SystemId> = HashMap::new();
    for (i, decl) in doc.systems.iter().enumerate() {
        let name = &decl.name;
        let id = SystemId(i as u32 + 1);
        if ids.insert(name.text.to_lowercase(), id).is_some() {
            return Err(error(
                name.span,
                GalaxyErrorKind::Duplicate {
                    what: "system",
                    name: name.text.to_string(),
                },
            ));
        }
        let missing = |what| {
            error(
                name.span,
                GalaxyErrorKind::Missing {
                    item: "system",
                    name: name.text.to_string(),
                    what,
                },
            )
        };
        let position = decl
            .position
            .ok_or_else(|| missing("position (\"at x y\")"))?;
        let economy = decl.economy.ok_or_else(|| missing("economy"))?;
        let mut system = StarSystem::new(id, name.text.as_ref(), position, economy);
        for &(commodity, amount) in &decl.stock {
            system.market.add_stock(commodity, amount);
        }
        world.add_system(system);
    }

    let system_names: Vec<&str> = doc.systems.iter().map(|s| s.name.text.as_ref()).collect();
    let resolve = |name: &Name<'_>| -> Result<SystemId, GalaxyError> {
        ids.get(&name.text.to_lowercase()).copied().ok_or_else(|| {
            error(
                name.span,
                GalaxyErrorKind::Unknown {
                    what: "system",
                    found: name.text.to_string(),
                    suggestion: suggest(&name.text, &system_names).map(str::to_string),
                },
            )
        })
    };

    for lane in &doc.lanes {
        let (a, b) = (resolve(&lane.a)?, resolve(&lane.b)?);
        if a == b {
            return Err(error(
                lane.b.span,
                GalaxyErrorKind::SelfLane(lane.a.text.to_string()),
            ));
        }
        if !world.add_lane(a, b) {
            return Err(error(
                lane.span,
                GalaxyErrorKind::DuplicateLane(lane.a.text.to_string(), lane.b.text.to_string()),
            ));
        }
    }

    let mut ship_names: HashMap<String, ()> = HashMap::new();
    for (i, decl) in doc.ships.iter().enumerate() {
        let name = &decl.name;
        if ship_names.insert(name.text.to_lowercase(), ()).is_some() {
            return Err(error(
                name.span,
                GalaxyErrorKind::Duplicate {
                    what: "ship",
                    name: name.text.to_string(),
                },
            ));
        }
        let missing = |what| {
            error(
                name.span,
                GalaxyErrorKind::Missing {
                    item: "ship",
                    name: name.text.to_string(),
                    what,
                },
            )
        };
        let class = decl.class.ok_or_else(|| missing("class"))?;
        let docked = decl
            .docked
            .as_ref()
            .ok_or_else(|| missing("\"docked\" system"))?;
        let at = resolve(docked)?;
        world.add_ship(Ship::new(
            ShipId(i as u32 + 1),
            name.text.as_ref(),
            class,
            at,
        ));
    }

    if let Some(player) = &doc.player {
        *world.player_mut() = Player::new(player.name.text.as_ref(), Credits::new(player.credits));
    }
    Ok(world)
}
