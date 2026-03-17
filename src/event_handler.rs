use color_eyre::eyre::Result;
use crossterm::event::{EventStream, KeyEvent};
use futures::{StreamExt, future::FutureExt};
use tokio::{sync::mpsc, task::JoinHandle};

// Define your event enum
#[derive(Debug, Copy, Clone)]
pub enum Event {
    Tick,
    Key(KeyEvent),
    Error,
    Quit,
    // ... other events
}

#[derive(Debug)] // Event handler struct
pub struct EventHandler {
    pub _tx: mpsc::UnboundedSender<Event>,
    pub rx: mpsc::UnboundedReceiver<Event>,
    pub task: Option<JoinHandle<()>>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        let tick_rate = std::time::Duration::from_millis(tick_rate);

        // will be moved into tokio spawn
        let _tx = tx.clone();
        let task = tokio::spawn(async move {
            let mut reader = EventStream::new();
            let mut interval = tokio::time::interval(tick_rate);

            loop {
                let crossterm_event = reader.next().fuse();
                let delay = interval.tick();

                tokio::select! {
                  maybe_event = crossterm_event => {
                    match maybe_event {
                      Some(Ok(evt)) => {
                        match evt {
                          crossterm::event::Event::Key(key) => {
                            if key.kind == crossterm::event::KeyEventKind::Press {
                              tx.send(Event::Key(key)).unwrap();
                            }
                          },
                          _ => {},
                        }
                      }
                      Some(Err(_)) => {
                        tx.send(Event::Error).unwrap();
                      }
                      None => {},
                    }
                  },
                  _ = delay => {
                      tx.send(Event::Tick).unwrap();
                  },
                }
            } //loop
        });

        Self {
            _tx,
            rx,
            task: Some(task),
        }
    }

    pub async fn next(&mut self) -> Result<Event> {
        self.rx
            .recv()
            .await
            .ok_or(color_eyre::eyre::eyre!("Unable to get event"))
    }
}
