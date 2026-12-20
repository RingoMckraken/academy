//! Chapter 10 acceptance tests: the simulation on its own task.
//!
//! **Behavioral spec.** Rewrite the `adapter` bodies to call your code.
//!
//! These tests run on tokio's paused clock (`start_paused = true`): time
//! stands still until every task is waiting, then jumps to the next timer.
//! "Sleep 3.5 seconds" finishes instantly, and exactly 3 one-second ticks
//! have happened. That needs tokio's `test-util` feature in your
//! `[dev-dependencies]` (the milestone README shows how).

mod adapter {
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Duration;

    use drift::app::App;
    use drift::command::{Command, parse_command};
    use drift::domain::{ShipId, SystemId, World};
    use drift::sim::{Request, SimConfig, SimEvent, SimHandle};
    use drift::store::Store;

    pub type Handle = SimHandle;
    pub type Events = tokio::sync::broadcast::Receiver<SimEvent>;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Speed {
        Paused,
        /// One tick per tick period.
        Normal,
        /// Four ticks per tick period.
        Fast,
    }

    fn speed(s: Speed) -> drift::sim::Speed {
        match s {
            Speed::Paused => drift::sim::Speed::Paused,
            Speed::Normal => drift::sim::Speed::Normal,
            Speed::Fast => drift::sim::Speed::Fast,
        }
    }

    /// Events, flattened for the tests. Map anything else to `Other`.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Event {
        /// A tick finished; the new tick number.
        Ticked(u64),
        /// A ship docked at the end of its trip.
        Arrived {
            ship: ShipId,
            system: SystemId,
        },
        /// The outcome of an order: the message for the log, or the error.
        Replied(Result<String, String>),
        /// The world as of this tick was written to the store.
        Saved(u64),
        Other,
    }

    /// Start a simulation with no store. Must be called inside a runtime.
    pub fn spawn(world: World, tick: Duration, initial: Speed) -> Handle {
        let config = SimConfig {
            tick,
            speed: speed(initial),
            autosave_every: 10,
        };
        SimHandle::spawn(world, config, None)
    }

    /// Start a simulation that saves to `store`, at least every 10 ticks.
    pub fn spawn_saving(world: World, tick: Duration, initial: Speed, store: Store) -> Handle {
        let config = SimConfig {
            tick,
            speed: speed(initial),
            autosave_every: 10,
        };
        SimHandle::spawn(world, config, Some(store))
    }

    pub async fn open_store(path: &Path) -> Store {
        Store::open(path.to_str().unwrap()).await.unwrap()
    }

    /// Ask for a world-changing command, typed as the player would.
    pub fn order(handle: &Handle, ship: ShipId, line: &str) {
        let command = parse_command(line).unwrap();
        handle.send(Request::Order { ship, command });
    }

    pub fn set_speed(handle: &Handle, s: Speed) {
        handle.send(Request::SetSpeed(speed(s)));
    }

    /// The latest world the simulation published.
    pub fn snapshot(handle: &Handle) -> Arc<World> {
        handle.snapshot()
    }

    pub fn subscribe(handle: &Handle) -> Events {
        handle.subscribe()
    }

    /// Wait for the next event.
    pub async fn next_event(events: &mut Events) -> Event {
        match events
            .recv()
            .await
            .expect("the simulation is still running")
        {
            SimEvent::Ticked(tick) => Event::Ticked(tick),
            SimEvent::Arrived { ship, system } => Event::Arrived { ship, system },
            SimEvent::Replied { outcome, .. } => Event::Replied(outcome),
            SimEvent::Saved { tick } => Event::Saved(tick),
            _ => Event::Other,
        }
    }

    /// Stop the simulation, wait until its final save is written, and
    /// return the final world.
    pub async fn shutdown(handle: Handle) -> World {
        handle.shutdown().await.expect("it was running")
    }

    // --- The app in "remote" mode: its world lives in the simulation. ---

    /// What a remote app asked the simulation to do.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Sent {
        Order(Command),
        Speed(Speed),
    }

    /// An app showing `world` (a snapshot), whose world-changing commands
    /// are sent to a simulation instead of run.
    pub fn remote_app(world: Arc<World>, ship: ShipId) -> App {
        App::remote(world, ship, drift::sim::Speed::Paused)
    }

    /// Take what the app wants sent, since the last call.
    pub fn take_sent(app: &mut App) -> Vec<Sent> {
        app.take_requests()
            .into_iter()
            .map(|request| match request {
                Request::Order { command, .. } => Sent::Order(command),
                Request::SetSpeed(s) => Sent::Speed(match s {
                    drift::sim::Speed::Paused => Speed::Paused,
                    drift::sim::Speed::Normal => Speed::Normal,
                    drift::sim::Speed::Fast => Speed::Fast,
                }),
            })
            .collect()
    }

    /// Deliver the outcome of an order to the app, as the simulation would.
    pub fn deliver_reply(app: &mut App, ship: ShipId, outcome: Result<&str, &str>) {
        let outcome = outcome.map(String::from).map_err(String::from);
        app.on_event(&SimEvent::Replied { ship, outcome });
    }

    /// Show a newer snapshot.
    pub fn show(app: &mut App, world: Arc<World>) {
        app.set_world(world);
    }
}

use std::sync::Arc;
use std::time::Duration;

use adapter::{
    Event, Sent, Speed, deliver_reply, next_event, open_store, order, remote_app, set_speed, show,
    shutdown, snapshot, spawn, spawn_saving, subscribe, take_sent,
};
use drift::app::{Action, App};
use drift::command::{Command, Quantity};
use drift::domain::{
    Commodity, Coord, Credits, Economy, Location, Player, Ship, ShipClass, ShipId, StarSystem,
    SystemId, World,
};
use tokio::time::{sleep, timeout};

const SOL: SystemId = SystemId(1);
const VEGA: SystemId = SystemId(2);
const KESTREL: ShipId = ShipId(1);
const SECOND: Duration = Duration::from_secs(1);

/// Sol and Vega, 10 apart, joined by a lane. A Freighter (speed 2) at Sol,
/// 1000 credits, and Water for sale.
fn world() -> World {
    let mut w = World::new();
    let mut sol = StarSystem::new(SOL, "Sol", Coord::new(0, 0), Economy::Agricultural);
    sol.market.add_stock(Commodity::Water, 100);
    w.add_system(sol);
    w.add_system(StarSystem::new(
        VEGA,
        "Vega",
        Coord::new(6, 8),
        Economy::Industrial,
    ));
    w.add_lane(SOL, VEGA);
    w.add_ship(Ship::new(KESTREL, "Kestrel", ShipClass::Freighter, SOL));
    *w.player_mut() = Player::new("Captain", Credits::new(1000));
    w
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Wait for the first event that `pick` accepts, skipping others. Paused
/// time makes the timeout instant if it never comes.
async fn wait_for(events: &mut adapter::Events, pick: impl Fn(&Event) -> bool) -> Event {
    timeout(Duration::from_secs(600), async {
        loop {
            let event = next_event(events).await;
            if pick(&event) {
                return event;
            }
        }
    })
    .await
    .expect("the event never came")
}

fn water_in_hold(w: &World) -> u32 {
    w.ship(KESTREL).unwrap().cargo.quantity_of(Commodity::Water)
}

mod ticking {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn paused_means_no_ticks() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        sleep(Duration::from_secs(60)).await;
        assert_eq!(snapshot(&sim).current_tick(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn normal_speed_ticks_once_per_period() {
        let sim = spawn(world(), SECOND, Speed::Normal);
        sleep(ms(3_500)).await;
        assert_eq!(snapshot(&sim).current_tick(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn fast_is_four_times_normal() {
        let sim = spawn(world(), SECOND, Speed::Fast);
        sleep(ms(3_100)).await;
        assert_eq!(snapshot(&sim).current_tick(), 12);
    }

    #[tokio::test(start_paused = true)]
    async fn speed_can_change_while_running() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        sleep(ms(5_000)).await;
        set_speed(&sim, Speed::Normal);
        sleep(ms(2_500)).await;
        assert_eq!(snapshot(&sim).current_tick(), 2);
        set_speed(&sim, Speed::Paused);
        sleep(ms(10_000)).await;
        assert_eq!(snapshot(&sim).current_tick(), 2, "paused again");
    }

    #[tokio::test(start_paused = true)]
    async fn every_tick_is_announced_in_order() {
        let sim = spawn(world(), SECOND, Speed::Normal);
        let mut events = subscribe(&sim);
        for expected in 1..=5 {
            let event = wait_for(&mut events, |e| matches!(e, Event::Ticked(_))).await;
            assert_eq!(event, Event::Ticked(expected));
        }
    }
}

mod orders {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn an_order_changes_the_world_and_replies() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        let mut events = subscribe(&sim);
        order(&sim, KESTREL, "buy 5 water");
        let reply = wait_for(&mut events, |e| matches!(e, Event::Replied(_))).await;
        let Event::Replied(Ok(message)) = reply else {
            panic!("expected success, got {reply:?}");
        };
        assert!(message.contains('5'), "{message}");
        assert_eq!(
            water_in_hold(&snapshot(&sim)),
            5,
            "the snapshot was republished"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_order_replies_with_the_error() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        let mut events = subscribe(&sim);
        order(&sim, KESTREL, "buy 500 water");
        let reply = wait_for(&mut events, |e| matches!(e, Event::Replied(_))).await;
        let Event::Replied(Err(error)) = reply else {
            panic!("expected an error, got {reply:?}");
        };
        assert!(error.contains("500"), "{error}");
        assert!(!error.contains('{'), "no Debug output: {error}");
        assert_eq!(water_in_hold(&snapshot(&sim)), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn orders_run_in_the_order_sent() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        let mut events = subscribe(&sim);
        order(&sim, KESTREL, "buy 10 water");
        order(&sim, KESTREL, "sell 4 water");
        order(&sim, KESTREL, "buy 1 water");
        for _ in 0..3 {
            let reply = wait_for(&mut events, |e| matches!(e, Event::Replied(_))).await;
            assert!(matches!(reply, Event::Replied(Ok(_))), "{reply:?}");
        }
        assert_eq!(water_in_hold(&snapshot(&sim)), 7);
    }

    #[tokio::test(start_paused = true)]
    async fn ships_travel_in_real_time_and_announce_arrival() {
        let sim = spawn(world(), SECOND, Speed::Normal);
        let mut events = subscribe(&sim);
        order(&sim, KESTREL, "go vega"); // distance 10, speed 2: 5 ticks
        let arrival = wait_for(&mut events, |e| matches!(e, Event::Arrived { .. })).await;
        assert_eq!(
            arrival,
            Event::Arrived {
                ship: KESTREL,
                system: VEGA
            }
        );
        let w = snapshot(&sim);
        assert_eq!(w.ship(KESTREL).unwrap().location, Location::Docked(VEGA));
        assert!(
            (5..=6).contains(&w.current_tick()),
            "tick {}",
            w.current_tick()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn wait_runs_ticks_immediately_even_when_paused() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        let mut events = subscribe(&sim);
        order(&sim, KESTREL, "go vega");
        order(&sim, KESTREL, "wait 5");
        let arrival = wait_for(&mut events, |e| matches!(e, Event::Arrived { .. })).await;
        assert!(matches!(arrival, Event::Arrived { system: VEGA, .. }));
        assert_eq!(snapshot(&sim).current_tick(), 5);
    }

    #[tokio::test(start_paused = true)]
    async fn shutdown_returns_the_final_world() {
        let sim = spawn(world(), SECOND, Speed::Normal);
        order(&sim, KESTREL, "buy 3 water");
        sleep(ms(2_500)).await;
        let last = shutdown(sim).await;
        assert_eq!(water_in_hold(&last), 3);
        assert_eq!(last.current_tick(), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn many_handles_one_simulation() {
        let sim = spawn(world(), SECOND, Speed::Paused);
        let tasks: Vec<_> = (0..10)
            .map(|_| {
                let sim = sim.clone();
                tokio::spawn(async move { order(&sim, KESTREL, "buy 1 water") })
            })
            .collect();
        for t in tasks {
            t.await.unwrap();
        }
        let last = shutdown(sim).await;
        assert_eq!(water_in_hold(&last), 10);
    }
}

mod persistence {
    use super::*;

    fn temp_db(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("drift-ch10-{}-{name}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[tokio::test(start_paused = true)]
    async fn the_game_is_saved_while_it_runs() {
        let path = temp_db("autosave");
        let sim = spawn_saving(world(), SECOND, Speed::Normal, open_store(&path).await);
        let mut events = subscribe(&sim);
        // Autosave at least every 10 ticks: by tick 25 there's been one at
        // tick 15 or later.
        let saved = wait_for(&mut events, |e| matches!(e, Event::Saved(t) if *t >= 15)).await;
        assert!(matches!(saved, Event::Saved(t) if t <= 25), "{saved:?}");

        // A second connection to the same file sees it.
        let reader = open_store(&path).await;
        let on_disk = reader.load().await.unwrap().expect("a saved game");
        assert!(on_disk.current_tick() >= 15);
        drop(reader);

        shutdown(sim).await;
        let _ = std::fs::remove_file(&path);
    }

    /// Like `main`: shut down, then drop the runtime, which cancels any task
    /// still running. If `shutdown` returned before the save was written,
    /// the save is lost here.
    #[test]
    fn shutdown_waits_for_the_last_save() {
        let path = temp_db("shutdown");
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let last = runtime.block_on(async {
            let sim = spawn_saving(world(), SECOND, Speed::Paused, open_store(&path).await);
            // Paused, and fewer ticks than the autosave interval: only
            // the shutdown itself saves.
            order(&sim, KESTREL, "wait 3");
            shutdown(sim).await
        });
        drop(runtime);

        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let store = open_store(&path).await;
            let on_disk = store.load().await.unwrap().expect("a saved game");
            assert_eq!(on_disk.current_tick(), 3);
            assert_eq!(on_disk.current_tick(), last.current_tick());
        });
        let _ = std::fs::remove_file(&path);
    }
}

mod remote_app {
    use super::*;

    fn type_line(app: &mut App, line: &str) {
        for c in line.chars() {
            app.update(Action::Input(c));
        }
        app.update(Action::Submit);
    }

    #[test]
    fn world_changing_commands_are_sent_not_run() {
        let snapshot = Arc::new(world());
        let mut app = remote_app(Arc::clone(&snapshot), KESTREL);
        type_line(&mut app, "buy 5 water");
        assert_eq!(
            take_sent(&mut app),
            [Sent::Order(Command::Buy {
                quantity: Quantity::Exactly(5),
                commodity: Commodity::Water
            })]
        );
        assert_eq!(water_in_hold(app.world()), 0, "nothing ran locally");
        assert!(take_sent(&mut app).is_empty(), "taking empties the queue");
    }

    #[test]
    fn local_commands_still_run_locally() {
        let mut app = remote_app(Arc::new(world()), KESTREL);
        type_line(&mut app, "help");
        type_line(&mut app, "bogus");
        assert!(take_sent(&mut app).is_empty());
        assert!(app.log().last().unwrap().starts_with("Error"));
    }

    #[test]
    fn speed_commands_are_sent() {
        let mut app = remote_app(Arc::new(world()), KESTREL);
        type_line(&mut app, "speed 4");
        type_line(&mut app, "pause");
        type_line(&mut app, "resume");
        assert_eq!(
            take_sent(&mut app),
            [
                Sent::Speed(Speed::Fast),
                Sent::Speed(Speed::Paused),
                Sent::Speed(Speed::Normal)
            ]
        );
    }

    #[test]
    fn replies_and_snapshots_reach_the_screen() {
        let mut app = remote_app(Arc::new(world()), KESTREL);
        type_line(&mut app, "buy 5 water");
        deliver_reply(&mut app, KESTREL, Ok("Bought 5 Water for 40 cr"));
        assert_eq!(app.log().last().unwrap(), "Bought 5 Water for 40 cr");
        deliver_reply(&mut app, KESTREL, Err("could not buy 500 Water"));
        assert!(
            app.log()
                .last()
                .unwrap()
                .contains("could not buy 500 Water")
        );

        let mut newer = world();
        newer.advance();
        show(&mut app, Arc::new(newer));
        assert_eq!(app.world().current_tick(), 1);
    }
}

#[test]
fn the_handle_can_be_shared_across_threads() {
    fn shareable<T: Clone + Send + Sync + 'static>() {}
    shareable::<adapter::Handle>();
}
