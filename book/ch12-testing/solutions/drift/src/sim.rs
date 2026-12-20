//! The simulation, running on its own task.
//!
//! ```text
//!                 Request (mpsc)                    SaveJob (mpsc)
//!   UI thread ──────────────────▶  sim task  ──────────────────▶  persist task ──▶ Store
//!       ▲  ▲                         │    │                              │
//!       │  └──── Arc<World> (watch) ─┘    │                              │
//!       └─────── SimEvent (broadcast) ────┴──────────────────────────────┘
//! ```
//!
//! The sim task is an **actor**: it owns the `World` outright and is the
//! only code that changes it. Nobody else needs a lock, because nobody
//! else can reach it. The UI sends [`Request`]s, sees the latest world
//! through a `watch` channel (a fresh `Arc<World>` after every change), and
//! hears about things that happened through a `broadcast` channel.
//!
//! The persist task does the database work, so a slow disk never delays
//! a tick. See `persist.rs`.

mod persist;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

use crate::command::Command;
use crate::domain::{ShipId, SystemId, TradeRecord, World};
use crate::error::report;
use crate::orders;
use crate::store::Store;
use persist::SaveJob;

/// How fast game time runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Speed {
    #[default]
    Paused,
    /// One tick per `SimConfig::tick`.
    Normal,
    /// Four ticks per `SimConfig::tick`.
    Fast,
}

impl Speed {
    pub fn ticks_per_period(self) -> u32 {
        match self {
            Speed::Paused => 0,
            Speed::Normal => 1,
            Speed::Fast => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Speed::Paused => "paused",
            Speed::Normal => "1×",
            Speed::Fast => "4×",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimConfig {
    /// Real time per tick at `Speed::Normal`.
    pub tick: Duration,
    pub speed: Speed,
    /// Save at least this often, in ticks of game time. Orders that change
    /// the world are also saved straight away.
    pub autosave_every: u64,
}

impl Default for SimConfig {
    fn default() -> SimConfig {
        SimConfig {
            tick: Duration::from_secs(1),
            speed: Speed::Normal,
            autosave_every: 10,
        }
    }
}

/// What the UI can ask the simulation to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Run a world-changing command (`Command::changes_world`) for `ship`.
    Order {
        ship: ShipId,
        command: Command,
    },
    SetSpeed(Speed),
}

/// Something that happened in the simulation.
///
/// `broadcast` hands every receiver its own copy, so events must be
/// `Clone`. That's why errors travel as text: `AppError` isn't `Clone`
/// (its sources aren't all `Clone`), and the UI only shows them anyway.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimEvent {
    Ticked(u64),
    /// A ship docked at the end of its trip.
    Arrived {
        ship: ShipId,
        system: SystemId,
    },
    /// The result of an `Order`.
    Replied {
        ship: ShipId,
        outcome: Result<String, String>,
    },
    SpeedChanged(Speed),
    Saved {
        tick: u64,
    },
    SaveFailed(String),
}

/// The internal message type: requests, plus shutdown, which only the
/// handle's `shutdown` method can send.
enum Message {
    Request(Request),
    Shutdown(oneshot::Sender<World>),
}

/// A handle to the running simulation. Cheap to clone; every clone talks
/// to the same task.
#[derive(Debug, Clone)]
pub struct SimHandle {
    messages: mpsc::UnboundedSender<Message>,
    snapshots: watch::Receiver<Arc<World>>,
    events: broadcast::Sender<SimEvent>,
}

impl SimHandle {
    /// Start the simulation (and, with a store, the persist task). Must be
    /// called inside a tokio runtime.
    ///
    /// The task stops when it's told to `shutdown`, or when every handle
    /// has been dropped. Either way it saves one last time first.
    pub fn spawn(world: World, config: SimConfig, store: Option<Store>) -> SimHandle {
        let (messages, inbox) = mpsc::unbounded_channel();
        let (snapshot_tx, snapshots) = watch::channel(Arc::new(world.clone()));
        let (events, _) = broadcast::channel(256);

        let (saves, persister) = match store {
            Some(store) => {
                let (tx, rx) = mpsc::unbounded_channel();
                let task = tokio::spawn(persist::run(store, rx, events.clone()));
                (Some(tx), Some(task))
            }
            None => (None, None),
        };

        let sim = Sim {
            last_saved_tick: world.current_tick(),
            world,
            config,
            speed: config.speed,
            snapshots: snapshot_tx,
            events: events.clone(),
            saves,
            persister,
            unsaved_trades: Vec::new(),
        };
        tokio::spawn(sim.run(inbox));

        SimHandle {
            messages,
            snapshots,
            events,
        }
    }

    /// Send a request. Fire and forget: the outcome comes back as an event.
    /// Requests sent after the simulation has stopped are dropped.
    pub fn send(&self, request: Request) {
        let _ = self.messages.send(Message::Request(request));
    }

    /// The latest published world. Cheap: an `Arc` clone, not a world clone.
    pub fn snapshot(&self) -> Arc<World> {
        Arc::clone(&self.snapshots.borrow())
    }

    /// A receiver of snapshots, to wait for changes (`changed().await`) or
    /// check for them (`has_changed()`).
    pub fn snapshots(&self) -> watch::Receiver<Arc<World>> {
        self.snapshots.clone()
    }

    /// Events from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<SimEvent> {
        self.events.subscribe()
    }

    /// Stop the simulation, wait for the final save, and get the world
    /// back. `None` if it had already stopped.
    pub async fn shutdown(self) -> Option<World> {
        let (reply, world) = oneshot::channel();
        self.messages.send(Message::Shutdown(reply)).ok()?;
        world.await.ok()
    }
}

/// The task's state. Only the task can reach it.
struct Sim {
    world: World,
    config: SimConfig,
    speed: Speed,
    snapshots: watch::Sender<Arc<World>>,
    events: broadcast::Sender<SimEvent>,
    saves: Option<mpsc::UnboundedSender<SaveJob>>,
    persister: Option<JoinHandle<()>>,
    /// Trades since the last save job.
    unsaved_trades: Vec<TradeRecord>,
    last_saved_tick: u64,
}

impl Sim {
    async fn run(mut self, mut inbox: mpsc::UnboundedReceiver<Message>) {
        let mut timer = self.timer();
        loop {
            tokio::select! {
                // Disabled while paused: the timer isn't even polled.
                _ = timer.tick(), if self.speed != Speed::Paused => self.tick(),
                message = inbox.recv() => match message {
                    Some(Message::Request(Request::SetSpeed(speed))) => {
                        self.speed = speed;
                        // A new timer, so the first tick at the new speed
                        // is a full period away.
                        timer = self.timer();
                        self.emit(SimEvent::SpeedChanged(speed));
                    }
                    Some(Message::Request(Request::Order { ship, command })) => {
                        self.order(ship, &command);
                    }
                    Some(Message::Shutdown(reply)) => {
                        self.finish().await;
                        let _ = reply.send(self.world);
                        return;
                    }
                    // Every handle was dropped: nobody can talk to us.
                    None => {
                        self.finish().await;
                        return;
                    }
                },
            }
        }
    }

    /// A timer for the current speed. `Delay`: if a tick runs late, the
    /// next one is a full period after it, rather than a burst of
    /// catch-up ticks. (For a sim that must keep exact time, `Burst` with
    /// a cap is the alternative; drill 5's accumulator.)
    fn timer(&self) -> Interval {
        let per = self.speed.ticks_per_period().max(1);
        let period = self.config.tick / per;
        let mut timer = interval_at(Instant::now() + period, period);
        timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
        timer
    }

    fn tick(&mut self) {
        // Which ships are on their way, so we can tell who arrived.
        let travelling: BTreeMap<ShipId, bool> = self
            .world
            .ships()
            .map(|ship| (ship.id, !ship.is_docked()))
            .collect();
        self.world.advance();
        let tick = self.world.current_tick();

        let arrivals: Vec<SimEvent> = self
            .world
            .ships()
            .filter(|ship| travelling.get(&ship.id) == Some(&true))
            .filter_map(|ship| {
                ship.docked_at().map(|system| SimEvent::Arrived {
                    ship: ship.id,
                    system,
                })
            })
            .collect();
        for arrival in arrivals {
            self.emit(arrival);
        }
        self.publish();
        self.emit(SimEvent::Ticked(tick));
        if tick - self.last_saved_tick >= self.config.autosave_every {
            self.save();
        }
    }

    fn order(&mut self, ship: ShipId, command: &Command) {
        // `wait` runs real ticks, so arrivals along the way are reported.
        if let Command::Wait { ticks } = *command {
            for _ in 0..ticks {
                self.tick();
            }
            let message = format!("Tick {}", self.world.current_tick());
            self.emit(SimEvent::Replied {
                ship,
                outcome: Ok(message),
            });
            return;
        }
        let outcome = match orders::apply(&mut self.world, ship, command) {
            Ok(applied) => {
                self.unsaved_trades.extend(applied.trade);
                self.publish();
                self.save();
                Ok(applied.message)
            }
            Err(err) => {
                tracing::warn!(?command, error = ?err, "order failed");
                Err(report(&err))
            }
        };
        self.emit(SimEvent::Replied { ship, outcome });
    }

    /// Publish a copy of the world for the UI.
    fn publish(&self) {
        self.snapshots.send_replace(Arc::new(self.world.clone()));
    }

    /// Hand the latest world and the new trades to the persist task. Never
    /// waits for the database.
    fn save(&mut self) {
        let Some(saves) = &self.saves else { return };
        let job = SaveJob {
            world: self.snapshots.borrow().clone(),
            trades: std::mem::take(&mut self.unsaved_trades),
        };
        if saves.send(job).is_ok() {
            self.last_saved_tick = self.world.current_tick();
        }
    }

    /// The last save, then wait for the persist task to write it. Dropping
    /// the sender closes its channel, which ends its loop.
    async fn finish(&mut self) {
        self.publish();
        self.save();
        self.saves = None;
        if let Some(persister) = self.persister.take()
            && let Err(err) = persister.await
        {
            tracing::error!(error = ?err, "the persist task failed");
        }
    }

    /// Nobody listening is fine.
    fn emit(&self, event: SimEvent) {
        let _ = self.events.send(event);
    }
}
