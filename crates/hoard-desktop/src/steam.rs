//! The Steam build (docs/STEAM.md): Steam starts the app, and the achievements the server earns are handed to Steam.
//!
//! When Steam isn't running, or doesn't answer, the app runs all the same: the server keeps what's earned and hands it
//! all over again at the next start.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use steamworks::{AppId, Client};

/// Spacewar, Valve's test app, which any Steam account can run: the app id when none was given at build time.
const SPACEWAR: u32 = 480;
/// How often Steam's callbacks are run and achievements waiting are tried again.
const TICK: Duration = Duration::from_millis(100);
/// How long an achievement is tried for: Steam reads the player's achievements just after it starts, and refuses to set
/// any until then. One it still refuses after this, it doesn't know.
const GIVE_UP: Duration = Duration::from_mins(1);

/// The app id `HOARD_STEAM_APP_ID` gave when the app was built, if it did.
fn given() -> Option<u32> {
    option_env!("HOARD_STEAM_APP_ID")
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("HOARD_STEAM_APP_ID is the app's number on Steam"))
}

/// Ask Steam to start the app, when it was started some other way: true if it will, and this copy should quit. Only a
/// build with its own app id asks; one built as Spacewar runs from anywhere.
pub(crate) fn restart_through_steam() -> bool {
    given().is_some_and(|id| steamworks::restart_app_if_necessary(AppId(id)))
}

/// Connect to Steam and hand it each achievement the server earns. The app id, for the server.
pub(crate) fn start() -> u32 {
    let id = given().unwrap_or(SPACEWAR);
    match Client::init_app(id) {
        Ok(client) => {
            let (tx, rx) = channel::<String>();
            hoardd::on_achievement(move |a| {
                tx.send(a.to_owned()).ok();
            });
            let pumping = std::thread::Builder::new().name("steam".into()).spawn(move || pump(&client, &rx));
            if let Err(e) = pumping {
                tracing::warn!(error = %e, "couldn't start talking to Steam");
            }
        }
        Err(e) => tracing::warn!(app = id, error = %e, "Steam isn't there, so achievements reach it next time"),
    }
    id
}

/// Run Steam's callbacks, and set each achievement handed over once Steam takes it, storing them after.
fn pump(client: &Client, rx: &Receiver<String>) {
    let mut waiting: Vec<(String, Instant)> = Vec::new();
    loop {
        client.run_callbacks();
        loop {
            match rx.try_recv() {
                Ok(a) => waiting.push((a, Instant::now())),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if !waiting.is_empty() {
            let stats = client.user_stats();
            let before = waiting.len();
            waiting.retain(|(a, since)| {
                if stats.achievement(a).set().is_ok() {
                    return false;
                }
                if since.elapsed() >= GIVE_UP {
                    tracing::warn!(achievement = %a, "Steam doesn't know this achievement");
                    return false;
                }
                true
            });
            if waiting.len() < before && stats.store_stats().is_err() {
                tracing::warn!("Steam didn't take the achievements");
            }
        }
        std::thread::sleep(TICK);
    }
}
