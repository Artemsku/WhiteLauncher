mod launcher;

pub mod data_dir;

pub use launcher::{
    DEFAULT_LIVE_LOG_LINES, LaunchBehaviour, LauncherSettings, OneForAllConsent, ViewLayout,
    ViewState,
};
pub use oneclient_cluster::{
    GameSettingsProfile, PackageUpdateMode, ProfileUpdate, SettingsOsExtra,
};
pub use oneclient_common::Resolution;

pub mod store;

/// Pushed down by the composition layer on every settings change so the HTTP
/// client never reaches back into global settings (and thus into its own owner)
#[must_use]
pub fn net_config(settings: &LauncherSettings) -> oneclient_net::NetConfig {
    let mut defaults = oneclient_net::NetConfig::default();
    for (input, output) in [
        (&settings.white_log_url, &mut defaults.white_log_url),
        (&settings.white_assets, &mut defaults.white_assets),
        (&settings.white_fml, &mut defaults.white_fml),
    ] {
        if let Ok(url) = url::Url::parse(input.trim())
            && url.scheme() == "https"
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
        {
            *output = url.as_str().trim_end_matches('/').to_owned();
        } else if !input.trim().is_empty() {
            output.clear();
        }
    }
    let agent = settings.white_agent.trim();
    if !agent.is_empty() && agent.bytes().all(|b| b.is_ascii_graphic() || b == 32) {
        defaults.white_agent = agent.replace("$LAUNCHER_VER", env!("CARGO_PKG_VERSION"));
    }
    oneclient_net::NetConfig {
        nightly_bundles: settings.nightly_bundles,
        ..defaults.with_overrides(
            settings.curseforge_api_key.as_deref(),
            settings.modrinth_api_key.as_deref(),
            settings.custom_api_endpoint.as_deref(),
            settings.custom_meta_url_base.as_deref(),
            settings.custom_plus_endpoint.as_deref(),
        )
    }
}
