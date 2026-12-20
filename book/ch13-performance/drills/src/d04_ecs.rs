//! Drill 4: a tiny entity-component system.
//!
//! - An **entity** is just an id. It has no data and no behavior.
//! - A **component** is plain data attached to an entity: a position, a
//!   velocity, a fuel tank. Each kind lives in its own column.
//! - A **system** is a function that runs over every entity having a
//!   certain set of components: "everything with a position and a
//!   velocity moves".
//!
//! (ECS "systems" have nothing to do with Drift's star systems. The name
//! clash is unfortunate and universal.)
//!
//! Ids here are **generational indices**. An entity is a slot index plus
//! the slot's generation. Despawning bumps the generation, so an old
//! `Entity` pointing at a reused slot no longer matches, and lookups with
//! it fail instead of silently reaching the new occupant. Bevy, and most
//! game engines, do the same.

/// A handle to an entity. Copy it freely; it's two integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    index: u32,
    generation: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fuel(pub f32);

/// The world: slot bookkeeping plus one column per component type.
/// `positions[i]` is the position of whichever entity is in slot `i`, if
/// it has one.
#[derive(Debug, Default)]
pub struct World {
    generations: Vec<u32>,
    alive: Vec<bool>,
    /// Slots freed by `despawn`, reused before new ones are made.
    free: Vec<u32>,
    positions: Vec<Option<Position>>,
    velocities: Vec<Option<Velocity>>,
    fuel: Vec<Option<Fuel>>,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// A new entity with no components. Reuses a freed slot if there is
    /// one, with a new generation.
    pub fn spawn(&mut self) -> Entity {
        todo!()
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        todo!()
    }

    /// Remove an entity and all its components. Returns `false` (and does
    /// nothing) for an entity that's already gone.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        todo!()
    }

    /// How many entities are alive.
    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // Component access. Each setter returns `false` for a dead entity.

    pub fn set_position(&mut self, entity: Entity, position: Position) -> bool {
        todo!()
    }

    pub fn set_velocity(&mut self, entity: Entity, velocity: Velocity) -> bool {
        todo!()
    }

    pub fn set_fuel(&mut self, entity: Entity, fuel: Fuel) -> bool {
        todo!()
    }

    /// Detach the velocity. Returns it, if there was one.
    pub fn remove_velocity(&mut self, entity: Entity) -> Option<Velocity> {
        todo!()
    }

    pub fn position(&self, entity: Entity) -> Option<Position> {
        todo!()
    }

    pub fn velocity(&self, entity: Entity) -> Option<Velocity> {
        todo!()
    }

    pub fn fuel(&self, entity: Entity) -> Option<Fuel> {
        todo!()
    }

    /// Every live entity with both a position and a velocity, with the
    /// position mutable. This is a **query**.
    ///
    pub fn movers(&mut self) -> impl Iterator<Item = (Entity, &mut Position, &Velocity)> {
        std::iter::from_fn(|| todo!())
    }
}

/// System: everything with a position and a velocity moves by
/// `velocity * dt`.
pub fn movement(world: &mut World, dt: f32) {
    todo!()
}

/// System: everything with a velocity *and* fuel burns
/// `|vx| + |vy|` times `dt` fuel. When the tank reaches 0 (it never goes
/// below), the velocity component is removed: the entity drifts to a
/// stop. Entities with a velocity but no fuel component are unpowered
/// (asteroids, say) and are left alone.
///
/// Returns the entities that ran dry this call.
pub fn burn_fuel(world: &mut World, dt: f32) -> Vec<Entity> {
    todo!()
}
