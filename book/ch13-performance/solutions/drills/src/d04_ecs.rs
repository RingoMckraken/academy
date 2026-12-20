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
        if let Some(index) = self.free.pop() {
            let i = index as usize;
            self.alive[i] = true;
            return Entity {
                index,
                generation: self.generations[i],
            };
        }
        let index = self.generations.len() as u32;
        self.generations.push(0);
        self.alive.push(true);
        self.positions.push(None);
        self.velocities.push(None);
        self.fuel.push(None);
        Entity {
            index,
            generation: 0,
        }
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        let i = entity.index as usize;
        self.alive.get(i) == Some(&true) && self.generations[i] == entity.generation
    }

    /// Remove an entity and all its components. Returns `false` (and does
    /// nothing) for an entity that's already gone.
    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        let i = entity.index as usize;
        self.alive[i] = false;
        self.generations[i] += 1;
        self.positions[i] = None;
        self.velocities[i] = None;
        self.fuel[i] = None;
        self.free.push(entity.index);
        true
    }

    /// How many entities are alive.
    pub fn len(&self) -> usize {
        self.alive.iter().filter(|&&a| a).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // Component access. Each setter returns `false` for a dead entity.

    pub fn set_position(&mut self, entity: Entity, position: Position) -> bool {
        self.is_alive(entity) && {
            self.positions[entity.index as usize] = Some(position);
            true
        }
    }

    pub fn set_velocity(&mut self, entity: Entity, velocity: Velocity) -> bool {
        self.is_alive(entity) && {
            self.velocities[entity.index as usize] = Some(velocity);
            true
        }
    }

    pub fn set_fuel(&mut self, entity: Entity, fuel: Fuel) -> bool {
        self.is_alive(entity) && {
            self.fuel[entity.index as usize] = Some(fuel);
            true
        }
    }

    /// Detach the velocity. Returns it, if there was one.
    pub fn remove_velocity(&mut self, entity: Entity) -> Option<Velocity> {
        if !self.is_alive(entity) {
            return None;
        }
        self.velocities[entity.index as usize].take()
    }

    pub fn position(&self, entity: Entity) -> Option<Position> {
        self.positions[entity.index as usize].filter(|_| self.is_alive(entity))
    }

    pub fn velocity(&self, entity: Entity) -> Option<Velocity> {
        self.velocities[entity.index as usize].filter(|_| self.is_alive(entity))
    }

    pub fn fuel(&self, entity: Entity) -> Option<Fuel> {
        self.fuel[entity.index as usize].filter(|_| self.is_alive(entity))
    }

    /// Every live entity with both a position and a velocity, with the
    /// position mutable. This is a **query**.
    ///
    /// Two columns are borrowed at once, one mutably and one shared.
    /// That's fine: they're different fields (Chapter 2). Dead slots have
    /// no components (despawn clears them), so they never match.
    pub fn movers(&mut self) -> impl Iterator<Item = (Entity, &mut Position, &Velocity)> {
        let generations = &self.generations;
        self.positions
            .iter_mut()
            .zip(&self.velocities)
            .enumerate()
            .filter_map(move |(i, (position, velocity))| {
                let entity = Entity {
                    index: i as u32,
                    generation: generations[i],
                };
                Some((entity, position.as_mut()?, velocity.as_ref()?))
            })
    }
}

/// System: everything with a position and a velocity moves by
/// `velocity * dt`.
pub fn movement(world: &mut World, dt: f32) {
    for (_, position, velocity) in world.movers() {
        position.x += velocity.x * dt;
        position.y += velocity.y * dt;
    }
}

/// System: everything with a velocity *and* fuel burns
/// `|vx| + |vy|` times `dt` fuel. When the tank reaches 0 (it never goes
/// below), the velocity component is removed: the entity drifts to a
/// stop. Entities with a velocity but no fuel component are unpowered
/// (asteroids, say) and are left alone.
///
/// Returns the entities that ran dry this call.
pub fn burn_fuel(world: &mut World, dt: f32) -> Vec<Entity> {
    let mut stranded = Vec::new();
    for i in 0..world.generations.len() {
        let (Some(velocity), Some(Fuel(fuel))) = (world.velocities[i], &mut world.fuel[i]) else {
            continue;
        };
        *fuel = (*fuel - (velocity.x.abs() + velocity.y.abs()) * dt).max(0.0);
        if *fuel == 0.0 {
            world.velocities[i] = None;
            stranded.push(Entity {
                index: i as u32,
                generation: world.generations[i],
            });
        }
    }
    stranded
}
