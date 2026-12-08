use super::{SLOT, Tool};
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
        while SLOT.current(generation) {
            let pending = crate::db::call(&state.pool, |c| {
                Ok(c.query_row("SELECT EXISTS(SELECT 1 FROM unreal_status WHERE status='needs_editor')", [], |r| {
                    r.get::<_, bool>(0)
                })?)
            })
            .await?;
            // Out of disk or memory, or with the cache at its limit, the editor waits with everything else (see `pause`).
            crate::pause::look_at_disk();
            if pending && !crate::pause::is_paused() {
                let activity =
                    crate::activity::start("unreal", format!("Exporting with Unreal Editor {}", tool.version), None);
                if let Err(error) = hoard::unreal_worker::run(&client, &args).await {
                    // An editor that ran out of room waits for it with everything else; it isn't the pack's fault.
                    if let Some(short) = crate::pause::ran_out(&error) {
                        crate::pause::pause(short, format!("{error:#}"));
                    }
                    tracing::warn!(server_issue = true, error = %format!("{error:#}"), "Unreal exports will retry");
                }
                drop(activity);
                // Its throwaway project is gone: the room it took counts again at once.
                crate::room::measure_soon();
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
