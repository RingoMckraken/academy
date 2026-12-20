//! The persist task: writes saves in the background.

use std::sync::Arc;

use tokio::sync::{broadcast, mpsc};

use super::SimEvent;
use crate::domain::{TradeRecord, World};
use crate::error::report;
use crate::store::Store;

/// One request to save.
pub(super) struct SaveJob {
    pub world: Arc<World>,
    pub trades: Vec<TradeRecord>,
}

/// Save jobs until the channel closes.
///
/// **Batching:** if several jobs are waiting (the disk was slow, or the
/// game is at 4× speed), they're merged: only the newest world matters,
/// and the trades are combined. One write instead of many.
///
/// **No lost trades:** if a save fails, its trades are kept and written
/// with the next one.
pub(super) async fn run(
    store: Store,
    mut jobs: mpsc::UnboundedReceiver<SaveJob>,
    events: broadcast::Sender<SimEvent>,
) {
    let mut unwritten: Vec<TradeRecord> = Vec::new();
    while let Some(job) = jobs.recv().await {
        let mut world = job.world;
        unwritten.extend(job.trades);
        while let Ok(newer) = jobs.try_recv() {
            world = newer.world;
            unwritten.extend(newer.trades);
        }

        let tick = world.current_tick();
        match store.save(&world, &unwritten).await {
            Ok(()) => {
                unwritten.clear();
                tracing::debug!(tick, "saved");
                let _ = events.send(SimEvent::Saved { tick });
            }
            Err(err) => {
                tracing::error!(error = ?err, tick, "save failed");
                let _ = events.send(SimEvent::SaveFailed(report(&err)));
            }
        }
    }
}
