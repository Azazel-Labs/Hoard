use super::{Exporting, SLOT, Tool};
use crate::tools::{self, Status};
use anyhow::Result;
use std::time::Duration;

pub(super) async fn run(state: &crate::AppState, tool: Tool, generation: u64) {
    if let Err(error) = work(state, tool, generation).await
        && SLOT.current(generation)
    {
        tracing::warn!(server_issue = true, %error, "Unreal export worker stopped");
        SLOT.set(
            generation,
            Status::Unavailable(format!("Editor installed, but the export worker could not start: {error}")),
        );
    }
}

/// How far an export has got: files that stop waiting for the editor are done, and ones that start to are more to do.
#[derive(Debug, Default)]
struct Tally {
    done: usize,
    left: usize,
}

impl Tally {
    fn now_waiting(&mut self, waiting: usize) {
        self.done += self.left.saturating_sub(waiting);
        self.left = waiting;
    }

    fn total(&self) -> usize {
        self.done + self.left
    }
}

async fn waiting(state: &crate::AppState) -> Result<usize> {
    crate::db::call(&state.pool, |c| {
        let n: i64 =
            c.query_row("SELECT COUNT(*) FROM unreal_status WHERE status = 'needs_editor'", [], |r| r.get(0))?;
        Ok(usize::try_from(n)?)
    })
    .await
}

/// Keep the activity list's count of exported files current, for as long as it's polled.
async fn show_progress(state: &crate::AppState, mut tally: Tally) -> std::convert::Infallible {
    loop {
        crate::activity::job_progress("unreal", None, tally.done, tally.total(), "files");
        tokio::time::sleep(Duration::from_secs(3)).await;
        if let Ok(n) = waiting(state).await {
            tally.now_waiting(n);
        }
    }
}

async fn work(state: &crate::AppState, tool: Tool, generation: u64) -> Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", listener.local_addr()?);
    let key = tools::hex(&crate::auth::random_bytes::<32>()?);
    let router = crate::api::unreal_worker_router(state, &key);
    let client = hoard::Client::new(&base, Some(key))?;
    std::fs::create_dir_all(state.cfg.tools_dir())?;
    let scratch = tempfile::Builder::new().prefix("unreal-worker-").tempdir_in(state.cfg.tools_dir())?;
    // The export stops between steps, and its editor is stopped, when the cache reaches its limit (see `room`).
    let args = hoard::unreal_worker::WorkerArgs::managed(tool.path, tool.project, scratch.path().to_owned())
        .with_room(crate::room::check);
    let stopped = async {
        while SLOT.current(generation) {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    };
    let export = async {
        // Before counting what's waiting: a UEFN copy's packages would be waited for and never exported.
        if let Err(error) = crate::extract::forget_uefn_copies(state).await {
            tracing::warn!(server_issue = true, %error, "couldn't forget UEFN copies' packages waiting for Unreal Editor");
        }
        while SLOT.current(generation) {
            let left = waiting(state).await?;
            // Out of disk or memory, or with the cache at its limit, the editor waits with everything else (see `pause`).
            crate::pause::look_at_disk();
            if left > 0 && !crate::pause::is_paused() {
                let activity =
                    crate::activity::start("unreal", format!("Exporting with Unreal Editor {}", tool.version), None);
                let exporting = Exporting::start();
                let exported = tokio::select! {
                    done = hoard::unreal_worker::run(&client, &args) => done,
                    never = show_progress(state, Tally { done: 0, left }) => match never {},
                };
                if let Err(error) = exported {
                    // An editor that ran out of room waits for it with everything else; it isn't the pack's fault.
                    if let Some(short) = crate::pause::ran_out(&error) {
                        crate::pause::pause(short, format!("{error:#}"));
                    }
                    tracing::warn!(server_issue = true, error = %format!("{error:#}"), "Unreal exports will retry");
                }
                drop(exporting);
                drop(activity);
                // Its throwaway project is gone: the room it took counts again at once.
                crate::room::measure_soon();
            }
            // Waiting for room, with no editor running: the shader cache packs share counts against the limit, and
            // nothing else empties it, so it would keep the server waiting until it stopped.
            if crate::pause::is_paused() {
                let work = scratch.path().to_owned();
                let freed = tokio::task::spawn_blocking(move || hoard::unreal_worker::empty_cache(&work)).await?;
                if freed > 0 {
                    tracing::info!(freed = %crate::maintenance::human_bytes(freed), "emptied Unreal Editor's shader cache to make room");
                    crate::room::measure_soon();
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
        Ok::<(), anyhow::Error>(())
    };
    // Dropping export kills the editor (kill_on_drop), then closes the private listener and scratch directory.
    tokio::select! {
        () = stopped => Ok(()),
        result = export => result,
        result = axum::serve(listener, router) => result.map_err(Into::into),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_that_stop_waiting_are_done_and_new_ones_add_to_the_total() {
        let mut tally = Tally { done: 0, left: 500 };
        tally.now_waiting(373);
        assert_eq!((tally.done, tally.total()), (127, 500));
        // Another pack came in.
        tally.now_waiting(400);
        assert_eq!((tally.done, tally.total()), (127, 527));
        tally.now_waiting(0);
        assert_eq!((tally.done, tally.total()), (527, 527));
    }
}
