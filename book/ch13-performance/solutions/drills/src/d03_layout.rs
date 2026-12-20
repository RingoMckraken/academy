//! Drill 3: the same fleet stored two ways.
//!
//! **Array of structs (AoS):** `Vec<ShipRecord>`, one struct per ship with
//! everything about it. The natural object-oriented layout.
//!
//! **Struct of arrays (SoA):** `Fleet`, one `Vec` per field. Ship `i` is
//! index `i` in every column.
//!
//! The movement step reads and writes only position, velocity and fuel:
//! 20 bytes of each ship. With AoS, the CPU still loads whole
//! `ShipRecord`s into cache, more than 100 bytes each, because memory
//! arrives in 64-byte cache lines. With SoA, each cache line it loads is
//! entirely data the step uses. `cargo bench -p ch13-drills` measures the
//! difference.

/// Everything about one ship. The hot fields (used every step) sit next
/// to cold ones (a name, a cargo manifest, a log) used rarely.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipRecord {
    pub id: u32,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub fuel: f32,
    pub cargo: [u32; 8],
    pub log: Vec<String>,
}

/// Fuel burned per unit of distance flown.
pub const BURN_RATE: f32 = 0.5;

/// Move one ship for `dt` seconds, the same rule for both layouts:
///
/// - a ship with no fuel doesn't move;
/// - otherwise it moves by `velocity * dt` and burns
///   `BURN_RATE * speed * dt` fuel, where speed is `|vx| + |vy|`
///   (Manhattan, to keep the arithmetic cheap and exact to compare);
/// - fuel never goes below 0. A ship whose fuel runs out mid-step still
///   completes that step.
#[inline]
fn step_one(x: &mut f32, y: &mut f32, vx: f32, vy: f32, fuel: &mut f32, dt: f32) {
    if *fuel <= 0.0 {
        return;
    }
    *x += vx * dt;
    *y += vy * dt;
    *fuel = (*fuel - BURN_RATE * (vx.abs() + vy.abs()) * dt).max(0.0);
}

/// Step every ship, AoS.
pub fn step_aos(ships: &mut [ShipRecord], dt: f32) {
    for s in ships {
        step_one(&mut s.x, &mut s.y, s.vx, s.vy, &mut s.fuel, dt);
    }
}

/// Total fuel across the fleet, AoS.
pub fn total_fuel_aos(ships: &[ShipRecord]) -> f32 {
    ships.iter().map(|s| s.fuel).sum()
}

/// The cold part of a ship: kept, but out of the hot loop's way.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShipCold {
    pub id: u32,
    pub name: String,
    pub cargo: [u32; 8],
    pub log: Vec<String>,
}

/// The same fleet, SoA: one column per hot field, plus one column of
/// everything cold. Every column has the same length.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fleet {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub fuel: Vec<f32>,
    pub cold: Vec<ShipCold>,
}

impl Fleet {
    /// Split records into columns, in the same order.
    pub fn from_records(records: &[ShipRecord]) -> Fleet {
        let mut fleet = Fleet::default();
        for r in records {
            fleet.x.push(r.x);
            fleet.y.push(r.y);
            fleet.vx.push(r.vx);
            fleet.vy.push(r.vy);
            fleet.fuel.push(r.fuel);
            fleet.cold.push(ShipCold {
                id: r.id,
                name: r.name.clone(),
                cargo: r.cargo,
                log: r.log.clone(),
            });
        }
        fleet
    }

    pub fn len(&self) -> usize {
        self.x.len()
    }

    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }

    /// Put ship `i` back together. `None` past the end.
    pub fn record(&self, i: usize) -> Option<ShipRecord> {
        let cold = self.cold.get(i)?;
        Some(ShipRecord {
            id: cold.id,
            name: cold.name.clone(),
            x: self.x[i],
            y: self.y[i],
            vx: self.vx[i],
            vy: self.vy[i],
            fuel: self.fuel[i],
            cargo: cold.cargo,
            log: cold.log.clone(),
        })
    }

    /// Step every ship, SoA. Same rule as `step_aos`, so the results are
    /// bit-for-bit equal.
    ///
    /// Zipping the columns (rather than indexing `self.x[i]` in a loop)
    /// lets the compiler skip bounds checks: the iterators already know
    /// where each column ends.
    pub fn step(&mut self, dt: f32) {
        let columns = self
            .x
            .iter_mut()
            .zip(&mut self.y)
            .zip(&self.vx)
            .zip(&self.vy)
            .zip(&mut self.fuel);
        for ((((x, y), &vx), &vy), fuel) in columns {
            step_one(x, y, vx, vy, fuel, dt);
        }
    }

    /// Total fuel. Reads one column: 4 bytes per ship.
    pub fn total_fuel(&self) -> f32 {
        self.fuel.iter().sum()
    }
}

/// A deterministic test fleet of `n` ships with varied speeds and fuel,
/// some already empty. Used by the tests and the benchmark.
pub fn sample_fleet(n: usize) -> Vec<ShipRecord> {
    (0..n)
        .map(|i| {
            let f = i as f32;
            ShipRecord {
                id: i as u32,
                name: format!("Ship {i}"),
                x: f,
                y: -f,
                vx: (i % 7) as f32 - 3.0,
                vy: (i % 5) as f32 - 2.0,
                fuel: if i % 11 == 0 {
                    0.0
                } else {
                    (i % 50) as f32 + 1.0
                },
                cargo: [i as u32 % 3; 8],
                log: vec![format!("built #{i}")],
            }
        })
        .collect()
}
