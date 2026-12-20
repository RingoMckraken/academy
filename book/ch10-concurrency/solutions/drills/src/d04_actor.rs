use tokio::sync::{broadcast, mpsc, oneshot, watch};

#[derive(Debug)]
enum Message {
    Deliver(u32),
    Draw {
        wanted: u32,
        reply: oneshot::Sender<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DepotEvent {
    Delivered(u32),
    Drawn(u32),
    Empty,
}

#[derive(Debug, Clone)]
pub struct Depot {
    messages: mpsc::UnboundedSender<Message>,
    level: watch::Receiver<u32>,
    events: broadcast::Sender<DepotEvent>,
}

impl Depot {
    pub fn spawn(initial: u32) -> Depot {
        let (messages, mut inbox) = mpsc::unbounded_channel();
        let (level_tx, level) = watch::channel(initial);
        let (events, _) = broadcast::channel(64);

        // The task owns `fuel`, `inbox`, `level_tx` and its own clone of
        // the event sender. Nothing else can touch `fuel`.
        let task_events = events.clone();
        tokio::spawn(async move {
            let mut fuel = initial;
            while let Some(message) = inbox.recv().await {
                let reply = match message {
                    Message::Deliver(amount) => {
                        fuel = fuel.saturating_add(amount);
                        let _ = task_events.send(DepotEvent::Delivered(amount));
                        None
                    }
                    Message::Draw { wanted, reply } => {
                        let taken = wanted.min(fuel);
                        fuel -= taken;
                        let _ = task_events.send(DepotEvent::Drawn(taken));
                        if fuel == 0 {
                            let _ = task_events.send(DepotEvent::Empty);
                        }
                        Some((reply, taken))
                    }
                };
                // Publish *before* replying, so whoever gets the reply also
                // sees the new level. `send_replace` publishes even when no
                // receiver is left.
                level_tx.send_replace(fuel);
                if let Some((reply, taken)) = reply {
                    let _ = reply.send(taken); // the asker may have gone
                }
            }
        });

        Depot {
            messages,
            level,
            events,
        }
    }

    pub fn deliver(&self, amount: u32) {
        // Fails only if the task has ended, which can't happen while this
        // handle (a sender) exists, unless the task panicked.
        let _ = self.messages.send(Message::Deliver(amount));
    }

    pub async fn draw(&self, wanted: u32) -> u32 {
        let (reply, answer) = oneshot::channel();
        self.messages
            .send(Message::Draw { wanted, reply })
            .expect("the depot task is running");
        answer.await.expect("the depot always replies")
    }

    pub fn level(&self) -> u32 {
        *self.level.borrow()
    }

    // `wait_for` needs `&mut Receiver`, and we only have `&self`: clone it.
    // Cloned watch receivers are cheap and all see the same value.
    pub async fn wait_for_level(&self, amount: u32) -> u32 {
        let mut level = self.level.clone();
        *level
            .wait_for(|&fuel| fuel >= amount)
            .await
            .expect("the depot task is running")
    }

    pub fn subscribe(&self) -> broadcast::Receiver<DepotEvent> {
        self.events.subscribe()
    }
}
