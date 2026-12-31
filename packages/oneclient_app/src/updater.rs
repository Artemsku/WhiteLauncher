use crate::constants::RELEASES_URL;
use crate::i18n::{t, tf};
use anyhow::{Result, ensure};
use oneclient_events::{Choice, EventBus, Prompt};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

pub const UPDATE_CHOICE_INSTALL: &str = "update.install";
pub const UPDATE_CHOICE_SKIP: &str = "update.skip";
enum UpdateAnswer {
    Install,
    Skip,
}
fn update_prompt(version: &str, notes: &str) -> Prompt<UpdateAnswer> {
    let title = format!("WhiteLauncher {version}");
    let body = format!(
        "{}\n\n{}",
        t("white.update.question"),
        notes.chars().take(4000).collect::<String>().trim()
    );
    Prompt::new(title, body)
        .option(
            Choice::primary(UPDATE_CHOICE_INSTALL, t("white.update.now")),
            UpdateAnswer::Install,
        )
        .option(
            Choice::new(UPDATE_CHOICE_SKIP, t("white.update.skip")),
            UpdateAnswer::Skip,
        )
        .dismiss(t("white.update.later"))
}
static RUNNING: AtomicBool = AtomicBool::new(false);
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        RUNNING.store(false, Ordering::Release);
    }
}
fn enabled() -> bool {
    crate::launcher::state().is_ok_and(|s| {
        let v = s.settings.read();
        v.auto_update && v.seen_onboarding
    })
}
fn busy() -> bool {
    crate::launcher::state()
        .is_ok_and(|s| !s.games.active_ids().is_empty() || s.games.any_syncing())
}
pub fn spawn_automatic_update_check(events: EventBus) {
    if enabled() {
        spawn_update_check(true, events);
    }
}
pub fn spawn_update_check(automatic: bool, events: EventBus) {
    if automatic && !enabled() {
        return;
    }
    if RUNNING.swap(true, Ordering::AcqRel) {
        if !automatic {
            events.notify(t("white.update.checking")).send();
        }
        return;
    }
    tokio::spawn(async move {
        let _guard = Guard;
        if !automatic {
            events.notify(t("white.update.checking")).send();
        }
        if let Err(e) = check(automatic, &events).await {
            tracing::warn!("WhiteLauncher update: {e:#}");
            events
                .notify(t("oneclient.updater.failed.title"))
                .body(t("white.update.failed"))
                .link(RELEASES_URL)
                .send();
        }
    });
}
async fn check(automatic: bool, events: &EventBus) -> Result<()> {
    let result = tokio::task::spawn_blocking(white_update::latest).await?;
    let update = match result {
        Err(e) if automatic => {
            tracing::warn!("Update check: {e:#}");
            return Ok(());
        }
        Err(e) => return Err(e),
        Ok(None) => {
            if !automatic {
                events
                    .notify(t("white.update.current"))
                    .body(format!("WhiteLauncher {}", env!("CARGO_PKG_VERSION")))
                    .send();
            }
            return Ok(());
        }
        Ok(Some(u)) => u,
    };
    let path = oneclient_common::paths::config_dir()?.join("skipped-update.txt");
    let skipped = match tokio::fs::read_to_string(&path).await {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.into()),
    };
    if !white_update::should_prompt(&update.version, &skipped, automatic)
        || automatic && (!enabled() || busy())
    {
        return Ok(());
    }
    let answer = events
        .ask(update_prompt(&update.version, &update.notes))
        .await?;
    match answer.map(|a| a.value) {
        None => {
            if skipped.trim() == update.version {
                tokio::fs::remove_file(path).await?;
            }
            return Ok(());
        }
        Some(UpdateAnswer::Skip) => {
            tokio::fs::write(path, update.version.as_bytes()).await?;
            return Ok(());
        }
        Some(UpdateAnswer::Install) => {}
    }
    if busy() {
        events.notify(t("white.update.busy")).send();
        return Ok(());
    }
    if automatic && !enabled() {
        return Ok(());
    }
    if !cfg!(target_os = "windows") {
        events
            .notify(t("oneclient.updater.available.title"))
            .link(RELEASES_URL)
            .send();
        return Ok(());
    }
    let progress = Uuid::new_v4();
    let label = tf("oneclient.updater.downloading", &[&update.version]);
    events.progress(progress, &label, 0, 0);
    let bus = events.clone();
    let result = tokio::task::spawn_blocking(move || -> Result<()> {
        let dir = tempfile::Builder::new()
            .prefix("WhiteLauncher-update-")
            .tempdir()?;
        let file = dir.path().join("WhiteLauncher-Setup.exe");
        update.download(&file, |n, total| {
            bus.progress(progress, &label, n, total);
        })?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let mut lock = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&file)?;
            update.verify_disk(&mut lock)?;
            ensure!(!busy(), "{}", t("white.update.busy"));
            ensure!(!automatic || enabled(), "automatic updates disabled");
            std::process::Command::new(&file)
                .current_dir(dir.path())
                .arg("--update")
                .arg(std::process::id().to_string())
                .spawn()?;
            let _ = dir.keep();
        }
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
    .and_then(|r| r);
    match result {
        Ok(()) => {
            events.finish_progress(
                progress,
                t("oneclient.updater.finished.title"),
                t("white.update.restart"),
            );
            oneclient_cli::ipc::send(oneclient_cli::ipc::IpcCommand::Quit);
        }
        Err(err) => {
            events.fail_progress(
                progress,
                t("oneclient.updater.failed.title"),
                if busy() {
                    t("white.update.busy")
                } else {
                    t("white.update.failed")
                },
            );
            tracing::warn!("Installer: {err:#}");
        }
    }
    Ok(())
}
pub fn spawn_simulated_update() {
    tokio::spawn(async move {
        if let Ok(state) = crate::launcher::state() {
            let _ = state
                .services
                .events
                .ask(update_prompt("9999.9999.9999", ""))
                .await;
        }
    });
}
pub fn simulate_manual_update_toast() {
    if let Ok(state) = crate::launcher::state() {
        state
            .services
            .events
            .notify(t("oneclient.updater.available.title"))
            .link(RELEASES_URL)
            .send();
    }
}
