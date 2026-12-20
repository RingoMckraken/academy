//! Chapter 13 acceptance tests: the generated enum API, storage that
//! doesn't depend on how ids are chosen, and a tick that doesn't allocate.
//!
//! **Mixed spec.** The enum tests use names fixed by the macro's job
//! (`ALL`, `COUNT`, `index`, `name`, `from_name`, `Display`) directly.
//! Everything else goes through the `adapter` module; rewrite its bodies
//! to call your code.
//!
//! This file installs a **counting global allocator** for its own test
//! binary. It only affects these tests.

mod adapter {
    use drift::domain::{ScarcityPricing, ShipId, SystemId, World};
    use drift::scenario;

    pub fn dump(world: &World) -> String {
        world.dump()
    }

    pub fn generate(seed: u64, systems: usize, ships: usize) -> World {
        scenario::generate(seed, systems, ships)
    }

    /// Switch to the pricing model the game plays with.
    pub fn use_scarcity_pricing(world: &mut World) {
        world.set_pricing(ScarcityPricing::default());
    }

    /// Send a ship towards a system along lanes. Failure is fine: some
    /// ships are already there.
    pub fn send(world: &mut World, ship: ShipId, to: SystemId) {
        let _ = world.travel(ship, to);
    }
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use adapter::*;
use drift::domain::{
    Commodity, Coord, Economy, Ship, ShipClass, ShipId, StarSystem, SystemId, World,
};

// --- A counting allocator ----------------------------------------------------

/// Forwards to the system allocator, counting allocations made by the
/// current thread. Per thread, because tests run in parallel: a global
/// count would include other tests' allocations.
struct Counting;

thread_local! {
    // `const` initialization: no lazy setup, so using it inside the
    // allocator can't itself allocate.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

fn count_one() {
    // `try_with`: during thread shutdown the slot may already be gone.
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

// SAFETY: every method forwards to `System`, which upholds the
// `GlobalAlloc` contract. Counting doesn't touch the memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_one();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count_one();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_one();
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// How many heap allocations `f` made on this thread.
fn allocations_during(f: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    f();
    ALLOCATIONS.with(Cell::get) - before
}

#[test]
fn the_counter_counts() {
    assert_eq!(allocations_during(|| {}), 0);
    let n = allocations_during(|| {
        let v = std::hint::black_box(vec![1u8, 2, 3]);
        drop(v);
    });
    assert_eq!(n, 1);
}

// --- The generated enum API ---------------------------------------------------

/// The same checks for every enum the macro generates.
macro_rules! check_enum {
    ($name:ident) => {{
        assert_eq!($name::COUNT, $name::ALL.len(), "COUNT");
        assert!($name::COUNT > 0);
        // `COUNT` is a constant: usable as an array length.
        let counts = [0u8; $name::COUNT];
        assert_eq!(counts.len(), $name::ALL.len());
        for (i, value) in $name::ALL.into_iter().enumerate() {
            assert_eq!(value.index(), i, "{value:?}.index()");
            let name = value.name();
            assert_eq!(value.to_string(), name, "Display prints the name");
            assert_eq!(format!("{value:<20}|").len(), 21, "Display pads");
            assert_eq!($name::from_name(name), Some(value));
            assert_eq!($name::from_name(&name.to_uppercase()), Some(value));
            assert_eq!($name::from_name(&format!("  {name} ")), Some(value));
        }
        assert_eq!($name::from_name("no such thing"), None);
        let mut names: Vec<&str> = $name::ALL.iter().map(|v| v.name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), $name::COUNT, "names are unique");
    }};
}

mod generated_enums {
    use super::*;

    #[test]
    fn commodity() {
        check_enum!(Commodity);
        assert_eq!(Commodity::COUNT, 8);
        assert_eq!(Commodity::ALL[0], Commodity::Food, "declaration order");
    }

    #[test]
    fn economy() {
        check_enum!(Economy);
        assert_eq!(Economy::COUNT, 5);
    }

    #[test]
    fn ship_class() {
        check_enum!(ShipClass);
        assert_eq!(ShipClass::COUNT, 3);
    }

    #[test]
    fn saved_names_have_not_changed() {
        // These strings are in players' save files and galaxy files.
        assert_eq!(Economy::HighTech.name(), "HighTech");
        assert_eq!(ShipClass::Hauler.name(), "Hauler");
        assert_eq!(Commodity::Electronics.name(), "Electronics");
    }
}

// --- Storage ---------------------------------------------------------------------

mod storage {
    use super::*;

    fn system(id: u32, name: &str, x: i32) -> StarSystem {
        StarSystem::new(SystemId(id), name, Coord::new(x, 0), Economy::Mining)
    }

    fn ship(id: u32, at: u32) -> Ship {
        Ship::new(
            ShipId(id),
            format!("S{id}"),
            ShipClass::Shuttle,
            SystemId(at),
        )
    }

    /// Ids come from galaxy files and saved games: any `u32`, in any
    /// order, with gaps.
    fn sparse_world(order: &[usize]) -> World {
        let systems = [
            system(40, "Far", 30),
            system(2, "Near", 0),
            system(u32::MAX - 1, "Edge", 60),
            system(9, "Mid", 10),
        ];
        let ships = [ship(1000, 2), ship(3, 9), ship(u32::MAX, 40), ship(77, 2)];
        let mut world = World::new();
        for &i in order {
            world.add_system(systems[i].clone());
        }
        for &i in order {
            world.add_ship(ships[i].clone());
        }
        world.add_lane(SystemId(2), SystemId(9));
        world.add_lane(SystemId(9), SystemId(40));
        world.add_lane(SystemId(40), SystemId(u32::MAX - 1));
        world
    }

    #[test]
    fn any_ids_in_any_order() {
        let world = sparse_world(&[0, 1, 2, 3]);
        assert_eq!(world.system(SystemId(u32::MAX - 1)).unwrap().name, "Edge");
        assert_eq!(world.ship(ShipId(u32::MAX)).unwrap().name, "S4294967295");
        assert!(world.system(SystemId(10)).is_none());
        assert!(world.ship(ShipId(4)).is_none());
        let system_ids: Vec<u32> = world.systems().map(|s| s.id.0).collect();
        assert_eq!(system_ids, [2, 9, 40, u32::MAX - 1], "systems in id order");
        let ship_ids: Vec<u32> = world.ships().map(|s| s.id.0).collect();
        assert_eq!(ship_ids, [3, 77, 1000, u32::MAX], "ships in id order");
    }

    #[test]
    fn insertion_order_does_not_matter() {
        let mut a = sparse_world(&[0, 1, 2, 3]);
        let mut b = sparse_world(&[3, 2, 1, 0]);
        assert_eq!(dump(&a), dump(&b));
        for _ in 0..5 {
            a.advance();
            b.advance();
        }
        assert_eq!(dump(&a), dump(&b), "and they stay the same as they tick");
    }

    #[test]
    fn trading_and_travel_work_with_sparse_ids() {
        let mut world = sparse_world(&[2, 0, 3, 1]);
        world
            .system_mut(SystemId(2))
            .unwrap()
            .market
            .add_stock(Commodity::Ore, 50);
        world
            .player_mut()
            .earn(drift::domain::Credits::new(1_000))
            .unwrap();
        world.buy(ShipId(77), Commodity::Ore, 2).unwrap();
        assert_eq!(
            world
                .ship(ShipId(77))
                .unwrap()
                .cargo
                .quantity_of(Commodity::Ore),
            2
        );
        send(&mut world, ShipId(77), SystemId(u32::MAX - 1));
        for _ in 0..200 {
            world.advance();
        }
        assert_eq!(
            world.ship(ShipId(77)).unwrap().docked_at(),
            Some(SystemId(u32::MAX - 1))
        );
    }

    #[test]
    fn price_history_follows_its_system() {
        // Systems added out of order, so a new one lands *between* old
        // ones. Each system's history must stay its own.
        let mut world = sparse_world(&[0]);
        world
            .system_mut(SystemId(40))
            .unwrap()
            .market
            .add_stock(Commodity::Ore, 7);
        world.advance();
        world.add_system(system(5, "Late", 3));
        world.advance();
        let far = world.price_history(SystemId(40), Commodity::Ore).unwrap();
        assert_eq!(far.len(), 2, "Far has two ticks of history");
        let late = world.price_history(SystemId(5), Commodity::Ore).unwrap();
        assert_eq!(late.len(), 1, "Late has one");
    }

    #[test]
    fn a_large_galaxy_works() {
        let mut world = generate(11, 500, 50_000);
        for i in 0..50_000u32 {
            send(&mut world, ShipId(i + 1), SystemId(i % 500 + 1));
        }
        for _ in 0..20 {
            world.advance();
        }
        assert_eq!(world.ships().count(), 50_000);
        assert_eq!(world.current_tick(), 20);
    }
}

// --- Allocation ---------------------------------------------------------------------

mod allocation {
    use super::*;

    /// A big, busy world: most ships mid-route, so ticks do real work.
    fn busy_world() -> World {
        let mut world = generate(3, 200, 10_000);
        use_scarcity_pricing(&mut world);
        for i in 0..10_000u32 {
            send(&mut world, ShipId(i + 1), SystemId(i * 7 % 200 + 1));
        }
        world
    }

    #[test]
    fn a_steady_state_tick_does_not_allocate() {
        let mut world = busy_world();
        // Warm up: let history buffers fill and caches build.
        for _ in 0..40 {
            world.advance();
        }
        let n = allocations_during(|| {
            for _ in 0..10 {
                world.advance();
            }
        });
        assert_eq!(n, 0, "10 ticks of 10,000 ships allocated {n} times");
    }

    #[test]
    fn reading_prices_does_not_allocate() {
        let mut world = busy_world();
        world.advance();
        let n = allocations_during(|| {
            for system in world.systems() {
                for commodity in Commodity::ALL {
                    std::hint::black_box(world.quote(system.id, commodity));
                    std::hint::black_box(world.price_history(system.id, commodity));
                }
            }
        });
        assert_eq!(n, 0);
    }
}
