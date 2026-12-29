use discord_rich_presence::activity::{Activity, Assets, Button, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

const DOWNLOAD: &str = "https://github.com/Artemsku/WhiteLauncher";
const RETRY: Duration = Duration::from_secs(15);
const REFRESH: Duration = Duration::from_secs(30);

// Public application IDs from the Discord Developer Portal, not credentials.
const LAUNCHER_ID: &str = "1587519475241197724";
const CLIENT_ID: &str = "1587520942043701300";

fn app_id(client: bool) -> Option<String> {
    let (key, built) = if client {
        (
            "WHITECLIENT_DISCORD_ID",
            option_env!("WHITECLIENT_DISCORD_ID"),
        )
    } else {
        (
            "WHITELAUNCHER_DISCORD_ID",
            option_env!("WHITELAUNCHER_DISCORD_ID"),
        )
    };
    std::env::var(key)
        .ok()
        .or_else(|| built.map(str::to_owned))
        .or_else(|| Some(if client { CLIENT_ID } else { LAUNCHER_ID }.to_owned()))
        .filter(|s| {
            (17..=20).contains(&s.len())
                && s.bytes().all(|c| c.is_ascii_digit())
                && s.parse::<u64>().is_ok()
                && !s.starts_with('0')
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcStrings {
    pub idle_details: String,
    pub playing_details: String,
    pub idle_state: String,
    pub website_button: String,
    pub client_state: String,
    pub single: String,
    pub online: String,
}
impl Default for RpcStrings {
    fn default() -> Self {
        Self {
            idle_details: "In the menu".into(),
            playing_details: "Playing Minecraft".into(),
            idle_state: "Choosing an instance".into(),
            website_button: "Download WhiteLauncher".into(),
            client_state: "Choosing a PvP version".into(),
            single: "Singleplayer".into(),
            online: "Multiplayer".into(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Default)]
pub enum Location {
    #[default]
    Menu,
    Singleplayer,
    Server(String),
}

pub struct Presence {
    pub id: i64,
    pub client: bool,
    pub cluster: String,
    pub mc_version: String,
    pub username: Option<String>,
    pub started: i64,
}

enum Command {
    Menu(bool, Option<String>),
    Start(Presence),
    Exit(i64),
    World(i64, Location),
    SetStrings(RpcStrings),
    SetEnabled(bool),
    Details(bool),
    Shutdown,
}

#[derive(Clone)]
pub struct DiscordRpc {
    tx: Sender<Command>,
}

impl DiscordRpc {
    pub fn configured() -> bool {
        app_id(false).is_some() && app_id(true).is_some()
    }
    pub fn spawn(enabled: bool) -> Self {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("discord-rpc".to_owned())
            .spawn(move || Worker::new(enabled).run(&rx))
            .expect("failed to spawn the Discord RPC thread");
        Self { tx }
    }
    pub fn menu(&self, client: bool, user: Option<String>) {
        self.send(Command::Menu(client, user));
    }
    pub fn set_presence(&self, p: Presence) {
        self.send(Command::Start(p));
    }
    pub fn exited(&self, id: i64) {
        self.send(Command::Exit(id));
    }
    pub fn world(&self, id: i64, location: Location) {
        self.send(Command::World(id, location));
    }
    pub fn set_strings(&self, strings: RpcStrings) {
        self.send(Command::SetStrings(strings));
    }
    pub fn set_enabled(&self, enabled: bool) {
        self.send(Command::SetEnabled(enabled));
    }
    pub fn set_details(&self, show: bool) {
        self.send(Command::Details(show));
    }
    pub fn shutdown(&self) {
        self.send(Command::Shutdown);
    }
    fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }
}

#[derive(PartialEq, Eq, Debug)]
struct Card {
    client: bool,
    details: String,
    state: String,
    started: i64,
}

impl Card {
    fn activity<'a>(&'a self, button: &'a str) -> Activity<'a> {
        let brand = if self.client {
            "WhiteClient"
        } else {
            "WhiteLauncher"
        };
        Activity::new()
            .details(self.details.as_str())
            .state(self.state.as_str())
            .timestamps(Timestamps::new().start(self.started))
            .assets(
                Assets::new()
                    .large_image(if self.client {
                        "whiteclient"
                    } else {
                        "whitelauncher"
                    })
                    .large_text(brand),
            )
            .buttons(vec![Button::new(button, DOWNLOAD)])
    }
}

fn domain(host: &str) -> bool {
    host.len() <= 90
        && host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && host.rsplit('.').next().is_some_and(|tld| {
            tld.len() >= 2
                && tld.bytes().all(|b| b.is_ascii_alphabetic())
                && !["local", "lan", "internal", "localhost", "home", "arpa"]
                    .iter()
                    .any(|v| tld.eq_ignore_ascii_case(v))
        })
}

fn bounded(value: &str, max: usize) -> String {
    value
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(max)
        .collect()
}

struct Worker {
    socket: Option<DiscordIpcClient>,
    enabled: bool,
    show_details: bool,
    menu_client: bool,
    username: Option<String>,
    games: Vec<(Presence, Location)>,
    strings: RpcStrings,
    menu_since: i64,
    next: Instant,
}

impl Worker {
    fn new(enabled: bool) -> Self {
        Self {
            socket: None,
            enabled,
            show_details: false,
            menu_client: false,
            username: None,
            games: Vec::new(),
            strings: RpcStrings::default(),
            menu_since: chrono::Utc::now().timestamp(),
            next: Instant::now(),
        }
    }
    fn card(&self) -> Card {
        let text = &self.strings;
        let mut client = self.menu_client;
        let mut started = self.menu_since;
        let mut user = self.username.as_deref();
        let (status, state) = if let Some((game, location)) = self.games.last() {
            client = game.client;
            started = game.started;
            user = game.username.as_deref();
            let status = match location {
                Location::Menu => text.playing_details.as_str(),
                Location::Singleplayer => &text.single,
                Location::Server(host) if self.show_details && domain(host) => host,
                Location::Server(_) => &text.online,
            };
            let version = bounded(&game.mc_version, 32);
            let name = if client {
                "WhiteClient".to_owned()
            } else {
                bounded(&game.cluster, 60)
            };
            (status, format!("{name} · {version}"))
        } else {
            (
                text.idle_details.as_str(),
                if client {
                    text.client_state.clone()
                } else {
                    text.idle_state.clone()
                },
            )
        };
        let details = match user.filter(|s| {
            self.show_details
                && (1..=16).contains(&s.len())
                && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        }) {
            Some(nick) => format!("{nick} · {status}"),
            None => status.to_owned(),
        };
        Card {
            client,
            details,
            state,
            started,
        }
    }

    fn update(&mut self, cmd: Command) {
        match cmd {
            Command::Menu(client, user) => {
                if self.menu_client != client {
                    self.menu_since = chrono::Utc::now().timestamp();
                }
                self.menu_client = client;
                self.username = user;
            }
            Command::Start(game) => {
                self.games.retain(|(g, _)| g.id != game.id);
                self.games.push((game, Location::Menu));
                self.games.sort_by_key(|(g, _)| g.started);
            }
            Command::World(id, location) => {
                if let Some((_, world)) = self.games.iter_mut().find(|(g, _)| g.id == id) {
                    *world = location;
                }
            }
            Command::Exit(id) => {
                self.games.retain(|(g, _)| g.id != id);
                if self.games.is_empty() {
                    self.menu_since = chrono::Utc::now().timestamp();
                }
            }
            Command::SetEnabled(enabled) => self.enabled = enabled,
            Command::Details(show) => self.show_details = show,
            Command::SetStrings(strings) => self.strings = strings,
            Command::Shutdown => unreachable!(),
        }
    }
    fn run(mut self, rx: &mpsc::Receiver<Command>) {
        loop {
            let timeout = if self.enabled {
                self.next.saturating_duration_since(Instant::now())
            } else {
                Duration::from_secs(3600)
            };
            match rx.recv_timeout(timeout) {
                Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if self.enabled {
                        self.publish();
                    }
                }
                Ok(cmd) => {
                    let before = self.card();
                    let enabled = self.enabled;
                    let language = matches!(&cmd,Command::SetStrings(s) if *s!=self.strings);
                    self.update(cmd);
                    if !self.enabled {
                        self.disconnect();
                    } else if !enabled || language || before != self.card() {
                        self.publish();
                    }
                }
            }
        }
        self.disconnect();
    }

    fn publish(&mut self) {
        let card = self.card();
        self.next = Instant::now() + RETRY;
        let Some(id) = app_id(card.client) else {
            self.disconnect();
            return;
        };
        if self
            .socket
            .as_ref()
            .is_some_and(|s| s.get_client_id() != id)
        {
            self.disconnect();
        }
        if self.socket.is_none() {
            let mut socket = DiscordIpcClient::new(id);
            if socket.connect().is_err() {
                return;
            }
            self.socket = Some(socket);
        }
        let socket = self.socket.as_mut().unwrap();
        if socket
            .set_activity(card.activity(&self.strings.website_button))
            .is_err()
        {
            self.socket = None;
        } else {
            self.next = Instant::now() + REFRESH;
        }
    }
    fn disconnect(&mut self) {
        if let Some(mut socket) = self.socket.take() {
            let _ = socket.clear_activity();
            let _ = socket.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn production_apps_are_distinct() {
        assert_ne!(CLIENT_ID, LAUNCHER_ID);
        assert!(DiscordRpc::configured());
        for (client, id, key) in [
            (true, CLIENT_ID, "WHITECLIENT_DISCORD_ID"),
            (false, LAUNCHER_ID, "WHITELAUNCHER_DISCORD_ID"),
        ] {
            if std::env::var_os(key).is_none() {
                assert_eq!(app_id(client).as_deref(), Some(id));
            }
        }
        assert_eq!(DOWNLOAD, "https://github.com/Artemsku/WhiteLauncher");
    }
    fn game(id: i64, client: bool) -> Presence {
        Presence {
            id,
            client,
            cluster: "Survival".into(),
            mc_version: "1.21.1".into(),
            username: Some("Player".into()),
            started: id * 100,
        }
    }
    #[test]
    fn parallel_games_and_navigation() {
        let mut w = Worker::new(false);
        w.update(Command::Menu(true, None));
        assert!(w.card().client);
        w.update(Command::Start(game(1, false)));
        assert_eq!(w.card().state, "Survival · 1.21.1");
        assert!(!w.card().client);
        w.update(Command::Start(game(2, true)));
        w.update(Command::Menu(false, None));
        assert_eq!(w.card().state, "WhiteClient · 1.21.1");
        w.update(Command::World(1, Location::Singleplayer));
        assert_eq!(w.card().started, 200);
        w.update(Command::Exit(2));
        assert_eq!(w.card().details, "Singleplayer");
        assert_eq!(w.card().started, 100);
        w.update(Command::Exit(1));
        assert!(!w.card().client);
        assert_eq!(w.card().state, "Choosing an instance");
    }
    #[test]
    fn private_by_default() {
        let mut w = Worker::new(false);
        w.update(Command::Start(game(3, true)));
        w.update(Command::World(3, Location::Server("mc.example.org".into())));
        assert_eq!(w.card().details, "Multiplayer");
        w.update(Command::Details(true));
        assert_eq!(w.card().details, "Player · mc.example.org");
        for bad in [
            "127.0.0.1",
            "::1",
            "10.0.0.1:25565",
            "host.local",
            "server",
            "https://bad.org",
            "a.b/secret",
            "user@a.com",
            "x.lan",
        ] {
            w.update(Command::World(3, Location::Server(bad.into())));
            assert_eq!(w.card().details, "Player · Multiplayer");
        }
        w.update(Command::Details(false));
        assert_eq!(w.card().details, "Multiplayer");
        assert_eq!(w.card().started, 300);
    }
}
