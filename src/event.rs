//! Terminal event thread: forwards crossterm events to the main loop.

use std::io;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use crossterm::event::{Event as CrosstermEvent, KeyEvent, MouseEvent, poll, read};

/// Events consumed by the main loop.
pub enum AppEvent {
    Key(KeyEvent),
    // The payload is consumed by the controls stage (mouse selection/scroll).
    #[allow(dead_code)]
    Mouse(MouseEvent),
    Resize,
}

/// How long the event thread waits for a terminal event before waking up.
const POLL_TIMEOUT: Duration = Duration::from_millis(200);

/// Spawns the event thread and returns the receiver of its events.
pub fn spawn_event_thread() -> io::Result<Receiver<AppEvent>> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("events".into())
        .spawn(move || event_loop(tx))?;
    Ok(rx)
}

/// Forwards terminal events until the process exits. The thread lives for
/// the whole application lifetime; when the UI quits, the process exits and
/// the thread is dropped with it.
fn event_loop(tx: mpsc::Sender<AppEvent>) {
    loop {
        match poll(POLL_TIMEOUT) {
            Ok(true) => {
                let event = match read() {
                    Ok(event) => event,
                    Err(_) => return, // terminal closed; nothing left to read
                };
                let app_event = match event {
                    CrosstermEvent::Key(key) => AppEvent::Key(key),
                    CrosstermEvent::Mouse(mouse) => AppEvent::Mouse(mouse),
                    CrosstermEvent::Resize(_, _) => AppEvent::Resize,
                    CrosstermEvent::FocusGained
                    | CrosstermEvent::FocusLost
                    | CrosstermEvent::Paste(_) => continue,
                };
                if tx.send(app_event).is_err() {
                    return; // the UI dropped its receiver — quit
                }
            }
            Ok(false) => {} // no event within the timeout
            Err(_) => return, // poll failed; nothing sensible to do
        }
    }
}
