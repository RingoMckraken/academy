//! Chapter 9 acceptance tests: lane graphs, route planning, multi-hop travel.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//! The chapter asks you to build the lane graph twice: `route_with_pointers`
//! and `route_with_indices` should call the two versions. Every planning
//! test runs against both, and they must agree.

mod adapter {
    use drift::domain::{ShipId, SystemId, World};

    /// A planned route, flattened for the tests.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Route {
        /// Every system from start to finish, both included.
        pub systems: Vec<SystemId>,
        /// The sum of the lane lengths, each the distance between its ends
        /// rounded **up** to a whole number.
        pub distance: u32,
    }

    fn convert(route: drift::routing::Route) -> Route {
        Route {
            systems: route.systems,
            distance: route.distance,
        }
    }

    /// Plan with your `Rc`/`RefCell`-based graph.
    pub fn route_with_pointers(world: &World, from: SystemId, to: SystemId) -> Option<Route> {
        drift::routing::RcGraph::from_world(world)
            .route(from, to)
            .map(convert)
    }

    /// Plan with your index-based graph.
    pub fn route_with_indices(world: &World, from: SystemId, to: SystemId) -> Option<Route> {
        drift::routing::IndexGraph::from_world(world)
            .route(from, to)
            .map(convert)
    }

    /// Plan through the `World`: whichever graph you kept, including any
    /// caching you do.
    pub fn route_in_world(world: &World, from: SystemId, to: SystemId) -> Option<Route> {
        world.route(from, to).map(convert)
    }

    /// Start a docked ship on its way to `to`, following lanes. Returns the
    /// planned route. The error text is only used in failure messages.
    pub fn travel(world: &mut World, ship: ShipId, to: SystemId) -> Result<Route, String> {
        world
            .travel(ship, to)
            .map(|journey| convert(journey.route))
            .map_err(|e| e.to_string())
    }

    /// The stops a ship still has to make **after** its current hop.
    pub fn remaining_stops(world: &World, ship: ShipId) -> Vec<SystemId> {
        world
            .ship(ship)
            .map(|s| s.route.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Save the world with your Chapter 8 store (in memory) and load it back.
    pub fn save_and_reload(world: &World) -> World {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let store = drift::store::Store::in_memory().await.unwrap();
            store.save(world, &[]).await.unwrap();
            store.load().await.unwrap().unwrap()
        })
    }
}

use adapter::{
    Route, remaining_stops, route_in_world, route_with_indices, route_with_pointers,
    save_and_reload, travel,
};
use drift::app::{Action, App};
use drift::domain::{
    Coord, Economy, Location, Ship, ShipClass, ShipId, StarSystem, SystemId, World,
};

const ALPHA: SystemId = SystemId(1);
const BRAVO: SystemId = SystemId(2);
const CHARLIE: SystemId = SystemId(3);
const DELTA: SystemId = SystemId(4);
const ECHO: SystemId = SystemId(5);
const SHIP: ShipId = ShipId(1);

/// ```text
///            Delta (6,8)
///           /     \
///        5 /       \ 8
///         /         \
///   Bravo (3,4)    |       Echo (20,20), no lanes
///     /     \      |
///  5 /     5 \     |
///   /         \    |
/// Alpha --6-- Charlie (6,0)
/// (0,0)
/// ```
fn chart() -> World {
    let mut w = World::new();
    for (id, name, x, y) in [
        (ALPHA, "Alpha", 0, 0),
        (BRAVO, "Bravo", 3, 4),
        (CHARLIE, "Charlie", 6, 0),
        (DELTA, "Delta", 6, 8),
        (ECHO, "Echo", 20, 20),
    ] {
        w.add_system(StarSystem::new(
            id,
            name,
            Coord::new(x, y),
            Economy::Frontier,
        ));
    }
    for (a, b) in [
        (ALPHA, BRAVO),
        (BRAVO, CHARLIE),
        (ALPHA, CHARLIE),
        (CHARLIE, DELTA),
        (BRAVO, DELTA),
    ] {
        assert!(w.add_lane(a, b));
    }
    w.add_ship(Ship::new(SHIP, "Kestrel", ShipClass::Freighter, ALPHA));
    w
}

fn route(systems: &[SystemId], distance: u32) -> Option<Route> {
    Some(Route {
        systems: systems.to_vec(),
        distance,
    })
}

type Planner = fn(&World, SystemId, SystemId) -> Option<Route>;

const PLANNERS: [(&str, Planner); 3] = [
    ("pointers", route_with_pointers),
    ("indices", route_with_indices),
    ("world", route_in_world),
];

mod planning {
    use super::*;

    #[test]
    fn the_shortest_route_wins() {
        let w = chart();
        for (name, plan) in PLANNERS {
            // Alpha → Delta: via Bravo is 10, via Charlie is 14.
            assert_eq!(
                plan(&w, ALPHA, DELTA),
                route(&[ALPHA, BRAVO, DELTA], 10),
                "{name}"
            );
            // The direct lane (6) beats the detour through Bravo (10).
            assert_eq!(
                plan(&w, ALPHA, CHARLIE),
                route(&[ALPHA, CHARLIE], 6),
                "{name}"
            );
            // Lanes go both ways.
            assert_eq!(
                plan(&w, DELTA, ALPHA),
                route(&[DELTA, BRAVO, ALPHA], 10),
                "{name}"
            );
        }
    }

    #[test]
    fn edge_cases() {
        let w = chart();
        for (name, plan) in PLANNERS {
            assert_eq!(
                plan(&w, ALPHA, ALPHA),
                route(&[ALPHA], 0),
                "{name}: already there"
            );
            assert_eq!(plan(&w, ALPHA, ECHO), None, "{name}: no lanes reach Echo");
            assert_eq!(plan(&w, ALPHA, SystemId(99)), None, "{name}: unknown");
            assert_eq!(plan(&w, SystemId(99), ALPHA), None, "{name}: unknown");
        }
        let empty = World::new();
        for (name, plan) in PLANNERS {
            assert_eq!(plan(&empty, ALPHA, BRAVO), None, "{name}");
        }
    }

    #[test]
    fn lane_lengths_round_up() {
        let mut w = World::new();
        w.add_system(StarSystem::new(
            ALPHA,
            "A",
            Coord::new(0, 0),
            Economy::Mining,
        ));
        w.add_system(StarSystem::new(
            BRAVO,
            "B",
            Coord::new(1, 1),
            Economy::Mining,
        ));
        w.add_lane(ALPHA, BRAVO);
        for (name, plan) in PLANNERS {
            // √2 ≈ 1.41, rounded up to 2.
            assert_eq!(plan(&w, ALPHA, BRAVO), route(&[ALPHA, BRAVO], 2), "{name}");
        }
    }

    /// Every pair in the built-in galaxy: all planners give the same
    /// distance, and every route is a real path along lanes.
    #[test]
    fn the_planners_agree_on_the_default_galaxy() {
        let w = drift::scenario::starter_world(1);
        let ids: Vec<SystemId> = w.systems().map(|s| s.id).collect();
        assert!(
            ids.len() >= 5,
            "Chapter 9 adds systems to the default galaxy"
        );
        for &from in &ids {
            for &to in &ids {
                let routes: Vec<Option<Route>> =
                    PLANNERS.iter().map(|(_, p)| p(&w, from, to)).collect();
                let distances: Vec<Option<u32>> = routes
                    .iter()
                    .map(|r| r.as_ref().map(|r| r.distance))
                    .collect();
                assert!(
                    distances.windows(2).all(|d| d[0] == d[1]),
                    "{from} → {to}: {distances:?}"
                );
                let r = routes[0].as_ref().expect("the default galaxy is connected");
                assert_eq!(r.systems.first(), Some(&from));
                assert_eq!(r.systems.last(), Some(&to));
                let mut total = 0;
                for hop in r.systems.windows(2) {
                    assert!(w.has_lane(hop[0], hop[1]), "{hop:?} isn't a lane");
                    let (a, b) = (w.system(hop[0]).unwrap(), w.system(hop[1]).unwrap());
                    total += a.position.distance_to(b.position).ceil() as u32;
                }
                assert_eq!(total, r.distance, "{from} → {to}");
            }
        }
    }

    #[test]
    fn changes_to_the_lanes_are_seen() {
        let mut w = chart();
        assert_eq!(route_in_world(&w, ALPHA, ECHO), None);
        w.add_lane(DELTA, ECHO); // any cache must notice
        let r = route_in_world(&w, ALPHA, ECHO).expect("Echo is reachable now");
        assert_eq!(r.systems, [ALPHA, BRAVO, DELTA, ECHO]);
    }

    #[test]
    fn the_world_can_still_cross_threads() {
        // Whatever you cache in World must keep it Send + Sync (Chapter 8).
        fn send_and_sync<T: Send + Sync>() {}
        send_and_sync::<World>();
    }
}

mod travel {
    use super::*;

    fn location(w: &World) -> Location {
        w.ship(SHIP).unwrap().location
    }

    #[test]
    fn ships_follow_the_route_hop_by_hop() {
        let mut w = chart();
        let planned = travel(&mut w, SHIP, DELTA).unwrap();
        assert_eq!(planned.systems, [ALPHA, BRAVO, DELTA]);
        assert!(
            matches!(
                location(&w),
                Location::InTransit {
                    from: ALPHA,
                    to: BRAVO,
                    ..
                }
            ),
            "the first hop starts at once: {:?}",
            location(&w)
        );
        assert_eq!(remaining_stops(&w, SHIP), [DELTA]);

        // Freighter speed 2: Alpha→Bravo is 5 → 3 ticks, Bravo→Delta is 5 → 3 ticks.
        let mut seen_second_hop = false;
        let mut ticks = 0;
        while location(&w) != Location::Docked(DELTA) {
            w.advance();
            ticks += 1;
            assert!(ticks <= 6, "should have arrived by now: {:?}", location(&w));
            if matches!(
                location(&w),
                Location::InTransit {
                    from: BRAVO,
                    to: DELTA,
                    ..
                }
            ) {
                seen_second_hop = true;
            }
        }
        assert!(seen_second_hop, "went through Bravo");
        assert_eq!(ticks, 6);
        assert!(remaining_stops(&w, SHIP).is_empty());
    }

    #[test]
    fn no_route_means_no_departure() {
        let mut w = chart();
        assert!(travel(&mut w, SHIP, ECHO).is_err());
        assert_eq!(location(&w), Location::Docked(ALPHA), "still docked");
        assert!(travel(&mut w, SHIP, ALPHA).is_err(), "already there");
    }

    #[test]
    fn open_space_still_flies_direct() {
        // A world with no lanes at all, like the hand-built worlds in the
        // earlier chapters' tests.
        let mut w = World::new();
        w.add_system(StarSystem::new(
            ALPHA,
            "A",
            Coord::new(0, 0),
            Economy::Mining,
        ));
        w.add_system(StarSystem::new(
            DELTA,
            "D",
            Coord::new(6, 8),
            Economy::Mining,
        ));
        w.add_ship(Ship::new(SHIP, "Kestrel", ShipClass::Freighter, ALPHA));
        let r = travel(&mut w, SHIP, DELTA).unwrap();
        assert_eq!(r.systems, [ALPHA, DELTA]);
        assert!(matches!(
            location(&w),
            Location::InTransit { to: DELTA, .. }
        ));
    }

    #[test]
    fn a_route_survives_saving_mid_journey() {
        let mut w = chart();
        travel(&mut w, SHIP, DELTA).unwrap();
        w.advance();
        let mut loaded = save_and_reload(&w);
        assert_eq!(remaining_stops(&loaded, SHIP), [DELTA]);
        for _ in 0..5 {
            w.advance();
            loaded.advance();
        }
        assert_eq!(location(&w), Location::Docked(DELTA));
        assert_eq!(
            location(&loaded),
            Location::Docked(DELTA),
            "the reload finished the trip too"
        );
    }

    #[test]
    fn the_go_command_plans_a_route() {
        let mut app = App::new(chart(), SHIP);
        for c in "go delta".chars() {
            app.update(Action::Input(c));
        }
        app.update(Action::Submit);
        let message = app.log().last().unwrap();
        assert!(!message.starts_with("Error"), "{message}");
        assert!(message.contains("Delta"), "{message}");
        assert!(
            matches!(
                app.world().ship(SHIP).unwrap().location,
                Location::InTransit { to: BRAVO, .. }
            ),
            "heading for the first stop"
        );
    }
}
