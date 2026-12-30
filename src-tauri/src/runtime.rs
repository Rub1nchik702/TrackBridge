use crate::{
    api::*,
    events::{self, Event},
    orders,
    player::Player,
    profile::*,
    queue::{Intake, Queue, QueueChat},
    sound,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub enum CheckState {
    #[default]
    Unchecked,
    Ready,
    Reconnect,
    AccessDenied,
    Retry,
    Storage,
    MissingPermissions,
    RewardUnavailable,
    RewardSettings,
    NoActivePlayer,
    RestrictedPlayer,
}
impl CheckState {
    fn from_error(error: &anyhow::Error) -> Self {
        if error.is::<SaveError>() {
            return Self::Storage;
        }
        if auth_expired(error) {
            return Self::Reconnect;
        }
        match status(error) {
            401 => Self::Reconnect,
            403 => Self::AccessDenied,
            _ => Self::Retry,
        }
    }
}

#[derive(Clone, Default, serde::Serialize)]
pub struct Readiness {
    pub twitch: CheckState,
    pub spotify: CheckState,
    pub reward: CheckState,
    pub player: CheckState,
}

#[derive(Clone, Default, serde::Serialize)]
pub struct View {
    pub intake: Intake,
    pub queue: Queue,
    pub prefs: Value,
    pub orders: Vec<Value>,
    pub rewards: Vec<Value>,
    pub running: bool,
    pub connected: bool,
    pub device: String,
    pub player: Value,
    pub viewers: Option<i64>,
    pub votes: usize,
    pub threshold: i64,
    pub account: [bool; 2],
    pub readiness: Readiness,
    pub demo: bool,
}

#[derive(Clone, Copy)]
pub enum DemoScenario {
    Success,
    Refund,
    ChooseTrack,
}

const DEMO_CHANNEL: &str = "trackbridge-demo";
const DEMO_CHOICE_MINUTES: i64 = 15;
pub const DEMO_TRACK_LINK: &str = "https://open.spotify.com/track/0000000000000000000001";

#[derive(Default)]
struct Demo {
    orders: Vec<Value>,
}
impl Demo {
    fn add_order(&mut self, scenario: DemoScenario, en: bool) -> Option<String> {
        let id = format!("demo-{}", self.orders.len() + 1);
        let (user, title, input, status, reason) = match scenario {
            DemoScenario::Success => (
                "DemoViewer1",
                if en {
                    "Test track"
                } else {
                    "Тестовый трек"
                },
                DEMO_TRACK_LINK,
                "done",
                "",
            ),
            DemoScenario::Refund => (
                "DemoViewer2",
                "",
                if en {
                    "Invalid track link"
                } else {
                    "Некорректная ссылка"
                },
                "canceled",
                "Ссылка на трек не распознана / Track link not recognized",
            ),
            DemoScenario::ChooseTrack => (
                "DemoViewer3",
                "",
                "https://youtu.be/00000000001",
                "needs_track",
                "Найдено несколько совпадений. Укажите трек Spotify. / Several matches found. Choose a Spotify track.",
            ),
        };
        let at = now();
        let mut order = json!({
            "id":id, "broadcaster":DEMO_CHANNEL, "user":user, "input":input,
            "trackTitle":title, "status":status, "note":reason, "time":crate::timestamp(), "created":at
        });
        if matches!(scenario, DemoScenario::Success) {
            order["trackArtist"] = json!("Demo Artist");
            order["trackAlbum"] = json!(if en {
                "Demo Single"
            } else {
                "Демо-сингл"
            });
            order["trackDurationMs"] = json!(212000);
            order["trackExplicit"] = json!(false);
        }
        if status == "needs_track" {
            order["choiceSince"] = json!(at);
            order["candidates"] = json!([
                {"uri": DEMO_TRACK_LINK, "name": if en { "Sample Track (Original)" } else { "Тестовый трек (Оригинал)" }, "artist": "Demo Artist", "duration_ms": 212000, "cover": Value::Null, "album": if en { "Demo Single" } else { "Демо-сингл" }, "explicit": false},
                {"uri": "spotify:track:0000000000000000000002", "name": if en { "Sample Track (Acoustic)" } else { "Тестовый трек (Акустика)" }, "artist": "Demo Artist", "duration_ms": 195000, "cover": Value::Null, "album": if en { "Demo Acoustic" } else { "Демо (Акустика)" }, "explicit": false}
            ]);
        }
        self.orders.push(order);
        (status == "needs_track").then_some(id)
    }

    fn expire_choices(&mut self, at: i64) -> bool {
        let mut changed = false;
        for order in &mut self.orders {
            if track_choice_deadline(order, DEMO_CHOICE_MINUTES)
                .is_some_and(|deadline| deadline <= at)
            {
                order["status"] = json!("canceled");
                order["choiceTimedOut"] = json!(true);
                order["note"] = json!("Время выбора трека истекло / Track selection timed out");
                changed = true;
            }
        }
        changed
    }

    fn review_order(&mut self, id: &str) -> Result<&mut Value> {
        self.expire_choices(now());
        self.orders
            .iter_mut()
            .find(|order| order["id"] == id && order["status"] == "needs_track")
            .context("Order unavailable")
    }
}

pub enum Cmd {
    Set(Value),
    SavePrefs(Value, Sender<Result<(), String>>),
    Login(bool, Value, Cancel, Sender<DevicePrompt>),
    Rewards,
    Create(String, i64),
    Check,
    CheckReward,
    CheckSetup,
    Start,
    PauseIntake(bool),
    Stop,
    Skip,
    Reset,
    Hide(Vec<String>),
    MarkPlayed(String),
    Clean,
    Resolve(String, bool),
    ChooseTrack(String, String),
    Import(PathBuf),
    Preview,
    EnterDemo,
    ExitDemo,
    RunDemo(DemoScenario),
    Quit,
}
pub enum Reply {
    State(View),
    OrderProgress(Vec<Value>, Queue),
    Log(String),
    SetupFailed(String),
    OrderActionFailed(String, String),
    OpenDemoOrder(String),
    Ready(Option<Cancel>),
}
pub struct Engine {
    pub p: Profile,
    a: Api,
    tx: Sender<Reply>,
    pub player: Player,
    rewards: Vec<Value>,
    device: String,
    readiness: Readiness,
    session: Option<(Cancel, Receiver<Event>)>,
    connected: bool,
    next_poll: i64,
    next_reward: i64,
    intake: Intake,
    queue_chat: QueueChat,
    opened_at_capacity: bool,
    next_player: i64,
    next_count: i64,
    next_validate: i64,
    last_retry: i64,
    demo: Option<Demo>,
}
impl Engine {
    pub fn new(p: Profile, tx: Sender<Reply>) -> Self {
        Self {
            p,
            a: Api::new(),
            tx,
            player: Player::default(),
            rewards: vec![],
            device: String::new(),
            readiness: Readiness::default(),
            session: None,
            connected: false,
            next_poll: 0,
            next_reward: 0,
            intake: Intake::Unknown,
            queue_chat: QueueChat::default(),
            opened_at_capacity: false,
            next_player: 0,
            next_count: 0,
            next_validate: 0,
            last_retry: 0,
            demo: None,
        }
    }
    #[allow(dead_code)]
    pub(crate) fn load_preview_orders(&mut self) {
        let mut demo = Demo::default();
        for scenario in [
            DemoScenario::Success,
            DemoScenario::Refund,
            DemoScenario::ChooseTrack,
        ] {
            demo.add_order(scenario, self.p.v["language"] == "en");
        }
        self.demo = Some(demo);
    }
    pub fn view(&self) -> View {
        if let Some(demo) = &self.demo {
            return View {
                prefs: json!({"language":self.p.v["language"], "broadcaster":DEMO_CHANNEL, "trackChoiceMinutes":DEMO_CHOICE_MINUTES}),
                orders: demo.orders.clone(),
                queue: Queue::from_orders(&demo.orders, DEMO_CHANNEL, &Player::default()),
                demo: true,
                ..View::default()
            };
        }
        // Avoid cloning private sessions, saved choices and history on each player poll.
        let mut prefs = serde_json::Map::new();
        if let Some(settings) = self.p.v.as_object() {
            for (key, value) in settings {
                match key.as_str() {
                    "orders" | "youtubeChoices" | "recentReceipts" | "quotaArchive"
                    | "limitPause" | "twitch" | "spotify" => continue,
                    _ => prefs.insert(key.clone(), value.clone()),
                };
            }
        }
        View {
            intake: self.intake,
            queue: Queue::snapshot(&self.p, &self.player),
            prefs: Value::Object(prefs),
            orders: self.p.orders().to_vec(),
            rewards: self.rewards.clone(),
            running: self.session.is_some(),
            connected: self.connected,
            device: self.device.clone(),
            player: self.player.data.clone(),
            viewers: self.player.viewers,
            votes: self.player.voters.len(),
            threshold: self.player.threshold,
            account: ["twitch", "spotify"].map(|k| !s(&self.p.v[k], "access_token").is_empty()),
            readiness: self.readiness.clone(),
            demo: false,
        }
    }
    fn publish(&self) {
        let _ = self.tx.send(Reply::State(self.view()));
    }
    fn log(&self, v: impl Into<String>) {
        let _ = self.tx.send(Reply::Log(v.into()));
    }
    fn log_poll_error(&self, error: anyhow::Error) -> Result<()> {
        // The engine must stop intake if a background poll cannot persist state.
        if error.is::<SaveError>() {
            return Err(error);
        }
        self.log(describe_for_log(&error));
        Ok(())
    }
    fn update_player_readiness(&mut self, result: Result<Value>) -> Result<()> {
        self.device.clear();
        let data = match result {
            Ok(data) => data,
            Err(error) => {
                self.readiness.spotify = CheckState::from_error(&error);
                self.readiness.player = CheckState::Unchecked;
                return Err(error);
            }
        };
        self.readiness.spotify = CheckState::Ready;
        let device = &data;
        if !b(device, "is_active") {
            self.readiness.player = CheckState::NoActivePlayer;
        } else if b(device, "is_restricted") {
            self.readiness.player = CheckState::RestrictedPlayer;
        } else {
            self.readiness.player = CheckState::Ready;
            self.device = s(device, "name").into();
        }
        Ok(())
    }
    fn check_player(&mut self) -> Result<()> {
        let result = self
            .a
            .call(&mut self.p, true, "GET", "me/player", None)
            .map(|mut data| data["device"].take());
        self.update_player_readiness(result)?;
        ensure!(
            self.readiness.player == CheckState::Ready,
            "Откройте Spotify, включите музыку на доступном устройстве / Start Spotify playback on an available device"
        );
        Ok(())
    }
    fn validate_twitch(&mut self) -> Result<()> {
        let result = self.a.validate(&mut self.p);
        self.readiness.twitch = match &result {
            Ok(()) if b(&self.p.v, "chatAllowed") && b(&self.p.v, "chatReadAllowed") => {
                CheckState::Ready
            }
            Ok(()) => CheckState::MissingPermissions,
            Err(error) => CheckState::from_error(error),
        };
        result
    }
    fn check_reward(&mut self) -> Result<()> {
        self.intake = Intake::Unknown;
        self.next_reward = now() + 30;
        ensure!(
            !s(&self.p.v, "reward").is_empty(),
            "Выберите награду / Select a reward"
        );
        let path = format!(
            "channel_points/custom_rewards?broadcaster_id={}&id={}&only_manageable_rewards=true",
            enc(s(&self.p.v, "broadcaster")),
            enc(s(&self.p.v, "reward"))
        );
        let result = self
            .a
            .call(&mut self.p, false, "GET", &path, None)
            .and_then(|data| Ok(rows(&data)?.first().cloned()));
        let reward = match result {
            Ok(reward) => reward,
            Err(error) => {
                self.next_reward = now() + retry(&error).max(15);
                self.readiness.reward = match status(&error) {
                    404 => CheckState::RewardUnavailable,
                    _ => CheckState::from_error(&error),
                };
                return Err(error);
            }
        };
        let Some(reward) = reward else {
            self.readiness.reward = CheckState::RewardUnavailable;
            bail!("Награда недоступна / Reward unavailable");
        };
        if !b(&reward, "is_user_input_required")
            || b(&reward, "should_redemptions_skip_request_queue")
        {
            self.readiness.reward = CheckState::RewardSettings;
            bail!("Проверьте параметры награды / Check reward settings");
        }
        let owned = self.p.v["limitPause"]["reward"] == self.p.v["reward"]
            && self.p.v["limitPause"]["broadcaster"] == self.p.v["broadcaster"];
        self.intake = if !b(&reward, "is_enabled") {
            Intake::Disabled
        } else if !b(&reward, "is_paused") {
            Intake::Open
        } else if owned {
            Intake::Limit
        } else {
            Intake::Manual
        };
        if owned && self.intake != Intake::Limit {
            self.p.v["limitPause"] = Value::Null;
            self.p.save()?;
        }
        self.readiness.reward = CheckState::Ready;
        Ok(())
    }
    fn set_intake(&mut self, target: Intake) -> Result<()> {
        ensure!(
            self.session.is_some(),
            "Сначала запустите эфир / Start the session first"
        );
        ensure!(
            matches!(self.intake, Intake::Open | Intake::Manual | Intake::Limit),
            "Проверьте награду Twitch / Check the Twitch reward"
        );
        let paused = target != Intake::Open;
        if paused != (self.intake != Intake::Open) {
            let path = format!(
                "channel_points/custom_rewards?broadcaster_id={}&id={}",
                enc(s(&self.p.v, "broadcaster")),
                enc(s(&self.p.v, "reward"))
            );
            self.intake = Intake::Unknown;
            let response = self
                .a
                .call(
                    &mut self.p,
                    false,
                    "PATCH",
                    &path,
                    Some(json!({"is_paused": paused})),
                )
                .and_then(|data| {
                    ensure!(
                        rows(&data)?.first().is_some_and(|reward| {
                            reward["id"] == self.p.v["reward"]
                                && reward["is_paused"].as_bool() == Some(paused)
                        }),
                        "Twitch не подтвердил изменение награды / Twitch did not confirm the change"
                    );
                    Ok(())
                });
            if let Err(error) = response {
                self.next_reward = now() + retry(&error).max(5);
                self.readiness.reward = CheckState::from_error(&error);
                return Err(error);
            }
        }
        self.intake = target;
        self.p.v["limitPause"] = if target == Intake::Limit {
            json!({"broadcaster":self.p.v["broadcaster"],"reward":self.p.v["reward"]})
        } else {
            Value::Null
        };
        self.p.save()
    }

    fn sync_intake(&mut self) -> Result<()> {
        let refreshed = now() >= self.next_reward;
        if refreshed {
            self.check_reward()?;
        }
        let limit = n(&self.p.v, "queueLimitMinutes") * 60_000;
        if self.intake != Intake::Limit && (limit == 0 || self.intake != Intake::Open) {
            return Ok(());
        }
        let total = Queue::snapshot(&self.p, &self.player).total_ms;
        if total < limit {
            self.opened_at_capacity = false;
        }
        let resume = limit - (limit / 2).min(300_000);
        let target = match self.intake {
            Intake::Open if total >= limit && !self.opened_at_capacity => Intake::Limit,
            Intake::Limit if limit == 0 || total <= resume => Intake::Open,
            _ => return Ok(()),
        };
        // Never take ownership of a pause made outside TrackBridge.
        let previous = self.intake;
        if !refreshed {
            self.check_reward()?;
        }
        if self.intake == previous {
            self.set_intake(target)?;
        }
        Ok(())
    }
    fn check_setup(&mut self) -> Result<()> {
        self.readiness.player = CheckState::Unchecked;
        self.device.clear();
        ensure!(
            !s(&self.p.v["twitch"], "access_token").is_empty(),
            "Подключите аккаунт / Connect Twitch"
        );
        ensure!(
            !s(&self.p.v["spotify"], "access_token").is_empty(),
            "Подключите аккаунт / Connect Spotify"
        );
        ensure!(
            !s(&self.p.v, "reward").is_empty(),
            "Выберите награду / Select a reward"
        );
        self.readiness.reward = CheckState::Unchecked;
        self.validate_twitch()?;
        ensure!(
            self.readiness.twitch == CheckState::Ready,
            "Подключите Twitch с правами чата / Reconnect Twitch with chat permissions"
        );
        self.check_reward()?;
        self.check_player()
    }
    fn start(&mut self) -> Result<()> {
        ensure!(self.session.is_none(), "Already running");
        self.check_setup()?;
        self.next_poll = 0;
        self.next_player = 0;
        self.opened_at_capacity = false;
        self.next_validate = now() + 3500;
        self.socket();
        Ok(())
    }
    fn socket(&mut self) {
        if let Some((old, _)) = self.session.take() {
            old.store(true, Ordering::Relaxed)
        }
        let c = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::sync_channel(256);
        self.session = Some((c.clone(), rx));
        std::thread::spawn(move || events::run(c, tx));
    }
    fn error(&mut self, e: &anyhow::Error) {
        self.log(describe_for_log(e));
        if e.is::<SaveError>() {
            self.stop();
            self.log("Приём остановлен. Проверьте доступ к папке data и перезапустите приложение. / Storage error. Check the data directory and restart.");
        }
    }
    fn stop(&mut self) {
        if let Some((c, _)) = self.session.take() {
            c.store(true, Ordering::Relaxed)
        }
        self.player = Player::default();
        self.connected = false;
    }
    fn command(&mut self, cmd: Cmd) -> Result<()> {
        if let Some(demo) = &mut self.demo {
            match cmd {
                Cmd::ExitDemo => self.demo = None,
                Cmd::RunDemo(scenario) => {
                    if let Some(id) = demo.add_order(scenario, self.p.v["language"] == "en") {
                        let _ = self.tx.send(Reply::OpenDemoOrder(id));
                    }
                }
                Cmd::ChooseTrack(id, raw) => {
                    let uri = orders::spotify(&raw).context(
                        "Введите полную ссылку на трек Spotify / Enter a full Spotify track link",
                    )?;
                    let order = demo.review_order(&id)?;
                    let candidate = order["candidates"]
                        .as_array()
                        .and_then(|candidates| {
                            candidates.iter().find(|candidate| {
                                orders::spotify(s(candidate, "uri")).as_deref()
                                    == Some(uri.as_str())
                            })
                        })
                        .cloned();
                    order["uri"] = json!(uri);
                    if let Some(candidate) = candidate {
                        order["trackTitle"] = candidate["name"].clone();
                        order["trackArtist"] = candidate["artist"].clone();
                        order["trackAlbum"] = candidate["album"].clone();
                        order["trackDurationMs"] = candidate["duration_ms"].clone();
                        order["trackExplicit"] = candidate["explicit"].clone();
                    } else {
                        order["trackTitle"] = json!(if self.p.v["language"] == "en" {
                            "Selected demo track"
                        } else {
                            "Выбранный демо-трек"
                        });
                    }
                    order["status"] = json!("done");
                    order["queuedAt"] = json!(chrono::Utc::now().timestamp_millis());
                    order["note"] = json!("");
                }
                Cmd::Resolve(id, false) => {
                    let order = demo.review_order(&id)?;
                    order["status"] = json!("canceled");
                    order["note"] = json!(
                        "Баллы возвращены вручную в демо-режиме / Points refunded manually in demo mode"
                    );
                }
                Cmd::Hide(ids) => {
                    for order in &mut demo.orders {
                        if ids.iter().any(|id| order["id"] == *id) {
                            order["historyHidden"] = json!(true);
                        }
                    }
                }
                Cmd::MarkPlayed(id) => {
                    if let Some(order) = demo.orders.iter_mut().find(|order| {
                        order["id"] == id
                            && matches!(s(order, "status"), "done" | "queued")
                            && !b(order, "played")
                    }) {
                        order["played"] = json!(true);
                    }
                }
                _ => bail!("Действие недоступно в демо-режиме / Action unavailable in demo mode"),
            }
            return Ok(());
        }
        match cmd {
            Cmd::EnterDemo => {
                ensure!(
                    self.session.is_none(),
                    "Остановите приём заказов перед входом в демо-режим / Stop reception before entering demo mode"
                );
                self.demo = Some(Demo::default());
            }
            Cmd::ExitDemo | Cmd::RunDemo(_) => {
                bail!("Сначала откройте демо-режим / Enter demo mode first")
            }
            Cmd::Set(v) => {
                let mut next = Profile {
                    dir: self.p.dir.clone(),
                    v: self.p.v.clone(),
                };
                let mut twitch_changed = false;
                let mut spotify_changed = false;
                let mut reward_changed = false;
                for (k, val) in v.as_object().context("Invalid settings")? {
                    match k.as_str() {
                        "twitchId" | "spotifyId" if next.v[k] != *val => {
                            ensure!(self.session.is_none(), "Stop first");
                            let provider = k.trim_end_matches("Id");
                            next.v[provider] = token();
                            if provider == "twitch" {
                                next.v["reward"] = json!("");
                                next.v["broadcaster"] = json!("");
                                twitch_changed = true;
                            } else {
                                spotify_changed = true;
                            }
                        }
                        "reward" if next.v[k] != *val => {
                            ensure!(self.session.is_none(), "Stop first");
                            reward_changed = true;
                        }
                        "twitchId" | "spotifyId" | "reward" | "maxTrackMinutes"
                        | "blockExplicit" | "blockDuplicates" | "blockedTracks"
                        | "blockedArtists" | "skipAutomatic" | "skipManualVotes"
                        | "requestSoundName" => ensure!(self.session.is_none(), "Stop first"),
                        "viewerTrackLimit" | "viewerWindowMinutes" => {
                            ensure!(self.session.is_none(), "Stop first");
                            let max = if k == "viewerTrackLimit" { 100 } else { 1440 };
                            ensure!(
                                val.as_i64().is_some_and(|v| (1..=max).contains(&v)),
                                "Invalid viewer limit"
                            );
                        }
                        "queueLimitMinutes" => {
                            ensure!(self.session.is_none(), "Stop first");
                            ensure!(
                                val.as_i64().is_some_and(|m| (0..=1440).contains(&m)),
                                "Invalid queue limit"
                            );
                        }
                        "trackChoiceMinutes" => ensure!(
                            val.as_i64().is_some_and(|m| (0..=1440).contains(&m)),
                            "Invalid selection timeout"
                        ),
                        "autoHidePlayed"
                        | "requestSoundEnabled"
                        | "requestSoundVolume"
                        | "votingEnabled"
                        | "notifyQueued"
                        | "language" => (),
                        _ => bail!("Unknown setting"),
                    }
                    next.v[k] = val.clone()
                }
                next.save()?;
                self.p.v = next.v;
                if twitch_changed {
                    self.rewards.clear();
                    self.readiness.twitch = CheckState::Unchecked;
                }
                if twitch_changed || reward_changed {
                    self.intake = Intake::Unknown;
                    self.readiness.reward = CheckState::Unchecked;
                }
                if spotify_changed {
                    self.device.clear();
                    self.readiness.spotify = CheckState::Unchecked;
                    self.readiness.player = CheckState::Unchecked;
                }
                if !b(&self.p.v, "votingEnabled") {
                    self.player.voters.clear()
                }
            }
            Cmd::SavePrefs(..) => unreachable!("SavePrefs is unpacked in the command loop"),
            Cmd::Login(sp, ids, c, prompt) => {
                crate::api::check(&c)?;
                ensure!(self.session.is_none(), "Stop first");
                self.command(Cmd::Set(ids))?;
                if sp {
                    self.device.clear();
                    self.readiness.spotify = CheckState::Unchecked;
                    self.readiness.player = CheckState::Unchecked;
                } else {
                    self.readiness.twitch = CheckState::Unchecked;
                    self.readiness.reward = CheckState::Unchecked;
                }
                let result = self.a.connect(&mut self.p, sp, &c, &prompt);
                drop(prompt);
                result?;
                if !sp {
                    self.rewards = self.a.rewards(&mut self.p)?
                }
            }
            Cmd::Rewards => self.rewards = self.a.rewards(&mut self.p)?,
            Cmd::Create(title, cost) => {
                ensure!(self.session.is_none(), "Stop first");
                ensure!(!title.trim().is_empty() && cost > 0, "Invalid reward");
                self.a.validate(&mut self.p)?;
                let path = format!(
                    "channel_points/custom_rewards?broadcaster_id={}",
                    enc(s(&self.p.v, "broadcaster"))
                );
                let body = json!({"title":title,"cost":cost,"prompt":if self.p.v["language"]=="en"{"Spotify / YouTube track link"}else{"Ссылка на трек Spotify / YouTube"},"is_user_input_required":true,"should_redemptions_skip_request_queue":false,"is_global_cooldown_enabled":true,"global_cooldown_seconds":15});
                let r = self.a.call(&mut self.p, false, "POST", &path, Some(body))?;
                self.p.v["reward"] = rows(&r)?.first().context("Missing reward")?["id"].clone();
                self.readiness.reward = CheckState::Unchecked;
                self.p.save()?;
                self.rewards = self.a.rewards(&mut self.p)?
            }
            Cmd::Check => self.check_player()?,
            Cmd::CheckReward => self.check_reward()?,
            Cmd::CheckSetup => {
                ensure!(self.session.is_none(), "Stop first");
                self.check_setup()?
            }
            Cmd::Start => self.start()?,
            Cmd::PauseIntake(paused) => {
                self.check_reward()?;
                self.set_intake(if paused { Intake::Manual } else { Intake::Open })?;
                self.opened_at_capacity = !paused;
            }
            Cmd::Stop => self.stop(),
            Cmd::Reset => self.player.voters.clear(),
            Cmd::Skip => self.player.skip(&self.a, &mut self.p)?,
            Cmd::Clean => self.player.clean(&mut self.p)?,
            Cmd::Hide(ids) => {
                let selected: std::collections::HashSet<_> = ids.into_iter().collect();
                for o in self.p.orders_mut()? {
                    if selected.contains(s(o, "id")) {
                        o["historyHidden"] = json!(true)
                    }
                }
                self.p.save()?
            }
            Cmd::MarkPlayed(id) => self.player.mark_played(&mut self.p, &id)?,
            Cmd::ChooseTrack(id, raw) => {
                self.p.expire_track_choices(now())?;
                let uri = orders::spotify(&raw).context(
                    "Введите полную ссылку на трек Spotify / Enter a full Spotify track link",
                )?;
                let broadcaster = s(&self.p.v, "broadcaster").to_owned();
                let o = self
                    .p
                    .order_mut(&broadcaster, &id)
                    .filter(|o| o["status"] == "needs_track")
                    .context("Order unavailable")?;
                o["uri"] = json!(uri);
                o["status"] = json!("pending");
                o["note"] = json!("");
                o["attempts"] = json!(0);
                o["nextAttempt"] = json!(0);
                o["candidates"] = json!([]);
                self.p.save()?
            }
            Cmd::Resolve(id, added) => {
                self.p.expire_track_choices(now())?;
                let i = self
                    .p
                    .orders()
                    .iter()
                    .position(|o| {
                        s(o, "id") == id
                            && s(o, "broadcaster") == s(&self.p.v, "broadcaster")
                            && (!added || !b(o, "choiceTimedOut"))
                            && (matches!(s(o, "status"), "uncertain" | "manual")
                                || (!added && o["status"] == "needs_track"))
                    })
                    .context("Order unavailable")?;
                let o = self.p.v["orders"][i].clone();
                self.a.mark(&mut self.p, &o, added)?;
                self.p.v["orders"][i]["refundPending"] = json!(!added);
                if added && self.p.v["orders"][i]["queuedAt"].is_null() {
                    self.p.v["orders"][i]["queuedAt"] =
                        json!(chrono::Utc::now().timestamp_millis());
                }
                self.p.v["orders"][i]["status"] = json!(if added { "done" } else { "canceled" });
                if added {
                    orders::remember_track_choice(&mut self.p, i);
                }
                self.p.save()?
            }
            Cmd::Import(path) => sound::import(&mut self.p, &path)?,
            Cmd::Preview => sound::play(&self.p)?,
            Cmd::Quit => self.stop(),
        }
        Ok(())
    }
    fn event(&mut self, e: Event) -> Result<()> {
        match e {
            Event::Welcome(id) => {
                let broadcaster = self.p.v["broadcaster"].clone();
                for (topic, condition) in [
                    (
                        "channel.channel_points_custom_reward_redemption.add",
                        json!({"broadcaster_user_id":broadcaster,"reward_id":self.p.v["reward"]}),
                    ),
                    (
                        "channel.chat.message",
                        json!({"broadcaster_user_id":broadcaster,"user_id":broadcaster}),
                    ),
                ] {
                    if let Err(e)=self.a.call(&mut self.p,false,"POST","eventsub/subscriptions",Some(json!({"type":topic,"version":"1","condition":condition,"transport":{"method":"websocket","session_id":id}}))){self.connected=false;self.socket();return Err(e)}
                }
                self.connected = true
            }
            Event::Live => self.connected = true,
            Event::Lost(msg) => {
                self.connected = false;
                self.log(msg)
            }
            Event::Purchase(v) => {
                if self.p.accept(&v)? {
                    self.log(format!("Twitch · {}", s(&v, "user_name")))
                }
            }
            Event::Message(v) => {
                if !self
                    .queue_chat
                    .handle(&self.a, &mut self.p, &self.player, self.intake, &v)?
                {
                    self.player.command(&self.a, &mut self.p, &v)?;
                }
            }
        }
        Ok(())
    }
    fn process_due(&mut self, index: usize) -> Result<()> {
        let playing = (!self.player.uri().is_empty()).then(|| &self.player.data["item"]);
        let progress = |profile: &Profile| {
            let _ = self.tx.send(Reply::OrderProgress(
                profile.orders().to_vec(),
                Queue::snapshot(profile, &self.player),
            ));
        };
        // Saving a completed order can trim history and shift every subsequent index.
        let order = self.p.orders().get(index).context("Order unavailable")?;
        let channel = s(order, "broadcaster").to_owned();
        let id = s(order, "id").to_owned();
        let was_pending = order["status"] == "pending";
        let log_failure = |error: &anyhow::Error| {
            let _ = self.tx.send(Reply::Log(describe_for_log(error)));
        };
        match orders::process_with_playing(
            &self.a,
            &mut self.p,
            index,
            playing,
            progress,
            log_failure,
        ) {
            Ok(Some(warning)) => self.log(warning),
            Ok(None) => (),
            Err(e) => {
                if e.is::<SaveError>() {
                    return Err(e);
                }
                if let Some(current) = self.p.order_index(&channel, &id) {
                    orders::defer(&mut self.p, current, &e)?;
                }
                self.log(describe_for_log(&e));
            }
        }
        if self.opened_at_capacity
            && was_pending
            && let Some(current) = self.p.order_index(&channel, &id)
            && !self.p.v["orders"][current]["queuedAt"].is_null()
        {
            self.opened_at_capacity = false;
        }
        Ok(())
    }
    fn tick(&mut self) -> Result<bool> {
        let at = now();
        if let Some(demo) = &mut self.demo {
            return Ok(demo.expire_choices(at));
        }
        let mut changed = self.p.expire_track_choices(at)?;
        if let Some(i) = self.p.due_choice_refund(at) {
            self.process_due(i)?;
            changed = true
        }
        if self.session.is_none() {
            return Ok(changed);
        }
        for _ in 0..8 {
            let Some(e) = self.session.as_ref().and_then(|(_, rx)| rx.try_recv().ok()) else {
                break;
            };
            self.event(e)?;
            changed = true
        }
        let t = now();
        if t >= self.next_validate {
            self.next_validate = t + 3500;
            self.validate_twitch()?
        }
        if t >= self.next_poll {
            self.next_poll = t + 10;
            if let Err(e) = orders::recover(&self.a, &mut self.p) {
                self.log_poll_error(e)?;
            }
            changed = true
        }
        if t >= self.next_player {
            self.next_player = t + 3;
            let result = self
                .player
                .refresh(&self.a, &mut self.p)
                .map(|()| self.player.data["device"].clone());
            if let Err(error) = self.update_player_readiness(result) {
                self.log_poll_error(error)?;
            }
            changed = true;
        }
        if let Some(i) = self.p.next(t) {
            self.process_due(i)?;
            changed = true
        }
        if changed || t >= self.next_reward {
            if let Err(error) = self.sync_intake() {
                self.log_poll_error(error)?;
            }
            changed = true;
        }
        if t >= self.next_count {
            self.next_count = t + 30;
            if let Err(error) = self.player.count(&self.a, &mut self.p)
                && error.is::<SaveError>()
            {
                return Err(error);
            }
            changed = true
        }
        Ok(changed)
    }
    pub fn run(mut self, rx: Receiver<Cmd>, exit: Cancel, preview: bool) {
        if !preview && !s(&self.p.v["twitch"], "access_token").is_empty() {
            if let Err(e) = self.command(Cmd::Rewards) {
                self.log(describe_for_log(&e))
            }
            self.publish()
        }
        loop {
            match rx.recv_timeout(Duration::from_millis(150)) {
                Ok(Cmd::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Ok(command) => {
                    let (command, saved) = match command {
                        Cmd::SavePrefs(patch, reply) => (Cmd::Set(patch), Some(reply)),
                        other => (other, None),
                    };
                    if exit.load(Ordering::Relaxed)
                        && !matches!(&command, Cmd::Set(_) | Cmd::Stop | Cmd::ExitDemo)
                    {
                        continue;
                    }
                    let login = match &command {
                        Cmd::Login(_, _, cancel, _) => Some(cancel.clone()),
                        _ => None,
                    };
                    let order_id = match &command {
                        Cmd::ChooseTrack(id, _) | Cmd::Resolve(id, _) => Some(id.clone()),
                        _ => None,
                    };
                    let setup_action = matches!(
                        &command,
                        Cmd::Login(..)
                            | Cmd::Rewards
                            | Cmd::Create(..)
                            | Cmd::Check
                            | Cmd::CheckReward
                            | Cmd::CheckSetup
                            | Cmd::Start
                            | Cmd::PauseIntake(_)
                            | Cmd::Skip
                            | Cmd::Import(..)
                            | Cmd::Set(_)
                    );
                    let result = self.command(command);
                    if let Err(error) = &result {
                        if let Some(id) = order_id {
                            let _ = self.tx.send(Reply::OrderActionFailed(id, describe(error)));
                        }
                        if setup_action && saved.is_none() {
                            let _ = self.tx.send(Reply::SetupFailed(describe(error)));
                        }
                        self.error(error);
                    }
                    self.publish();
                    let _ = self.tx.send(Reply::Ready(login));
                    if let Some(reply) = saved {
                        let _ = reply.send(result.map_err(|error| describe(&error)));
                    }
                }
                _ => (),
            }
            if !exit.load(Ordering::Relaxed) && now() >= self.last_retry {
                match self.tick() {
                    Ok(true) => self.publish(),
                    Ok(false) => (),
                    Err(e) => {
                        self.error(&e);
                        self.publish();
                        self.last_retry = now() + 3
                    }
                }
            }
        }
        self.stop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_acknowledge_persisted_values_and_reject_failed_writes() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "TrackBridge-settings-test-{:x}",
            rand::random::<u128>()
        ));
        let (replies, _received) = mpsc::channel();
        let profile = Profile::open(dir.clone())?;
        let mut engine = Engine::new(profile, replies);
        engine.command(Cmd::Set(json!({
            "twitchId": "test-twitch-client",
            "spotifyId": "test-spotify-client",
        })))?;
        engine.command(Cmd::Set(json!({"reward": "test-reward"})))?;
        let (prompt, _device_prompt) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(true));
        assert!(
            engine
                .command(Cmd::Login(
                    false,
                    json!({"twitchId": "cancelled-client"}),
                    cancelled,
                    prompt,
                ))
                .is_err()
        );
        assert_eq!(engine.p.v["twitchId"], "test-twitch-client");
        let before = std::fs::read(dir.join("settings.bin"))?;
        let before_value = engine.p.v.clone();
        engine.p.dir = dir.join("missing");
        assert!(
            engine
                .command(Cmd::Set(json!({
                    "requestSoundVolume": 20,
                    "twitchId": "replacement-client",
                })))
                .is_err()
        );
        assert_eq!(engine.p.v, before_value);
        assert_eq!(std::fs::read(dir.join("settings.bin"))?, before);
        engine.p.dir = dir.clone();

        engine.command(Cmd::EnterDemo)?;
        let (commands, rx) = mpsc::channel();
        let (ack, result) = mpsc::channel();
        commands.send(Cmd::ExitDemo)?;
        commands.send(Cmd::SavePrefs(
            json!({
                "requestSoundVolume": 33, "skipManualVotes": 23,
            }),
            ack,
        ))?;
        commands.send(Cmd::Quit)?;
        // A normal close may arrive before the engine leaves demo mode and saves.
        engine.run(rx, Arc::new(AtomicBool::new(true)), true);
        result.recv()?.map_err(anyhow::Error::msg)?;
        let reopened = Profile::open(dir.clone())?;
        assert_eq!(reopened.v["requestSoundVolume"], 33);
        assert_eq!(reopened.v["skipManualVotes"], 23);
        assert_eq!(reopened.v["twitchId"], "test-twitch-client");
        assert_eq!(reopened.v["spotifyId"], "test-spotify-client");
        assert_eq!(reopened.v["reward"], "test-reward");
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn demo_runs_all_scenarios_without_touching_the_real_profile() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "TrackBridge-demo-test-{:x}",
            rand::random::<u128>()
        ));
        let mut profile = Profile::open(dir.clone())?;
        profile.v["language"] = json!("en");
        profile.v["broadcaster"] = json!("real-channel");
        profile.v["orders"] = json!([{"id":"real-order","status":"done"}]);
        profile.save()?;
        let stored = std::fs::read(dir.join("settings.bin"))?;
        let original = profile.v.clone();
        let (replies, received) = mpsc::channel();
        let mut engine = Engine::new(profile, replies);

        engine.command(Cmd::EnterDemo)?;
        let view = engine.view();
        assert!(view.demo && view.orders.is_empty());
        assert_eq!(view.account, [false, false]);
        assert!(engine.command(Cmd::Start).is_err());
        assert!(engine.command(Cmd::Set(json!({"language":"ru"}))).is_err());
        engine.command(Cmd::RunDemo(DemoScenario::Success))?;
        engine.command(Cmd::RunDemo(DemoScenario::Refund))?;
        engine.command(Cmd::RunDemo(DemoScenario::ChooseTrack))?;
        let Reply::OpenDemoOrder(id) = received.try_recv()? else {
            panic!("Expected a demo review card")
        };
        let view = engine.view();
        assert_eq!(view.orders[0]["status"], "done");
        assert_eq!(view.orders[1]["status"], "canceled");
        assert_eq!(view.orders[2]["status"], "needs_track");
        assert!(track_choice_deadline(&view.orders[2], DEMO_CHOICE_MINUTES).is_some());
        assert!(
            engine
                .command(Cmd::ChooseTrack(id.clone(), "invalid".into()))
                .is_err()
        );
        let candidate = &view.orders[2]["candidates"][1];
        engine.command(Cmd::ChooseTrack(id, s(candidate, "uri").into()))?;
        let resolved = &engine.view().orders[2];
        assert_eq!(resolved["status"], "done");
        assert_eq!(resolved["trackTitle"], candidate["name"]);
        assert_eq!(resolved["trackArtist"], candidate["artist"]);
        assert_eq!(resolved["trackAlbum"], candidate["album"]);
        assert_eq!(resolved["trackDurationMs"], candidate["duration_ms"]);

        engine.command(Cmd::RunDemo(DemoScenario::ChooseTrack))?;
        let Reply::OpenDemoOrder(id) = received.try_recv()? else {
            panic!("Expected a demo review card")
        };
        engine.command(Cmd::Resolve(id, false))?;
        assert_eq!(engine.view().orders[3]["status"], "canceled");
        engine.command(Cmd::RunDemo(DemoScenario::ChooseTrack))?;
        let demo = engine.demo.as_mut().unwrap();
        let deadline = track_choice_deadline(&demo.orders[4], DEMO_CHOICE_MINUTES).unwrap();
        assert!(!demo.expire_choices(deadline - 1));
        assert!(demo.expire_choices(deadline));
        assert_eq!(engine.view().orders[4]["status"], "canceled");
        assert!(b(&engine.view().orders[4], "choiceTimedOut"));

        engine.command(Cmd::ExitDemo)?;
        assert!(!engine.view().demo);
        assert_eq!(engine.view().orders[0]["id"], "real-order");
        assert_eq!(engine.p.v, original);
        assert_eq!(std::fs::read(dir.join("settings.bin"))?, stored);
        engine.command(Cmd::EnterDemo)?;
        assert!(engine.view().orders.is_empty());
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn readiness_distinguishes_spotify_access_from_player_availability() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "TrackBridge-readiness-{:x}",
            rand::random::<u128>()
        ));
        let mut engine = Engine::new(Profile::open(dir)?, mpsc::channel().0);

        engine.update_player_readiness(Ok(Value::Null))?;
        assert_eq!(engine.readiness.spotify, CheckState::Ready);
        assert_eq!(engine.readiness.player, CheckState::NoActivePlayer);
        engine.update_player_readiness(Ok(json!({"is_active":true,"is_restricted":true})))?;
        assert_eq!(engine.readiness.player, CheckState::RestrictedPlayer);
        engine.update_player_readiness(Ok(json!({"is_active":true,"name":"Desktop"})))?;
        assert_eq!(engine.view().device, "Desktop");
        assert_eq!(engine.view().readiness.player, CheckState::Ready);
        assert!(
            engine
                .update_player_readiness(Err(anyhow::anyhow!("Network unavailable")))
                .is_err()
        );
        assert_eq!(engine.view().readiness.spotify, CheckState::Retry);
        assert_eq!(engine.view().readiness.player, CheckState::Unchecked);
        assert!(engine.view().device.is_empty());
        Ok(())
    }

    #[test]
    fn player_poll_propagates_storage_failure_before_processing_more_orders() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("tb-poll-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["spotify"] = json!({"access_token":"fixture","expires":now()+3600});
        p.v["autoHidePlayed"] = json!(true);
        p.v["orders"] = json!([{"id":"finished","status":"done","played":true}]);
        p.dir = dir.join("missing");
        let (tx, _rx) = mpsc::channel();
        let mut engine = Engine::new(p, tx);
        let (_events, incoming) = mpsc::sync_channel(1);
        engine.session = Some((Arc::new(AtomicBool::new(false)), incoming));
        engine.next_validate = i64::MAX;
        engine.next_poll = i64::MAX;
        engine.next_count = i64::MAX;
        engine.next_reward = i64::MAX;
        let (api, server) = serve_fixture(vec![("GET /spotify/me/player ", 204, "")])?;
        engine.a = api;
        let result = engine.tick();
        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        let error = result.unwrap_err();
        assert!(error.is::<SaveError>());
        engine.error(&error);
        assert!(engine.session.is_none());
        Ok(())
    }

    #[test]
    fn manual_youtube_choice_survives_restart_and_history_cleanup() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("tb-choice-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["reward"] = json!("music");
        p.v["requestSoundEnabled"] = json!(false);
        for service in ["twitch", "spotify"] {
            p.v[service] = json!({"access_token":"fixture","expires":now()+3600});
        }
        let event = |id: &str, input: &str| json!({"id":id,"user_name":id,"reward":{"id":"music"},"user_input":input});
        assert!(p.accept(&event("one", "https://youtu.be/dQw4w9WgXcQ?t=5"))?);
        p.v["orders"][0]["status"] = json!("needs_track");
        p.v["orders"][0]["choiceSince"] = json!(now());
        let (tx, _rx) = mpsc::channel();
        let mut engine = Engine::new(p, tx);
        engine.command(Cmd::ChooseTrack(
            "one".into(),
            "https://open.spotify.com/track/3qWjq3rURGmsWEfIpAo6IP?si=abc".into(),
        ))?;
        assert_eq!(engine.p.v["youtubeChoices"], json!({}));
        let metadata = (
            "GET /spotify/tracks/3qWjq3rURGmsWEfIpAo6IP ",
            200,
            r#"{"type":"track","uri":"spotify:track:3qWjq3rURGmsWEfIpAo6IP","name":"Fixture","duration_ms":90000,"artists":[{"name":"Artist"}]}"#,
        );
        let add = (
            "POST /spotify/me/player/queue?uri=spotify%3Atrack%3A3qWjq3rURGmsWEfIpAo6IP ",
            204,
            "",
        );
        let mark = (
            "PATCH /twitch/channel_points/custom_rewards/redemptions?",
            200,
            "",
        );
        let (api, server) = serve_fixture(vec![
            metadata, add, mark, metadata, add, mark, metadata, mark, metadata, mark,
        ])?;
        engine.a = api;
        // Completing this order trims one historical row and shifts the new order.
        let history = (0..500).map(|id| json!({"id":id.to_string(),"status":"done","played":true}));
        engine.p.orders_mut()?.splice(..0, history);
        engine.opened_at_capacity = true;
        engine.process_due(500)?;
        assert_eq!(engine.p.orders().len(), 500);
        assert_eq!(engine.p.v["orders"][499]["status"], "done");
        assert!(!engine.opened_at_capacity);
        assert!(engine.view().prefs.get("youtubeChoices").is_none());
        engine.p.v["orders"] = json!([]);
        engine.p.save()?;
        engine.p = Profile::open(dir.clone())?;
        let repeat = "https://music.youtube.com/watch?v=dQw4w9WgXcQ&list=example";
        assert!(engine.p.accept(&event("two", repeat))?);
        engine.process_due(0)?;
        assert_eq!(engine.p.v["orders"][0]["status"], "done");
        assert_eq!(
            engine.p.v["orders"][0]["uri"],
            "spotify:track:3qWjq3rURGmsWEfIpAo6IP"
        );
        assert!(engine.p.accept(&event("three", repeat))?);
        engine.process_due(1)?;
        assert_eq!(engine.p.v["orders"][1]["status"], "canceled");
        assert!(s(&engine.p.v["orders"][1], "note").contains("already queued"));
        engine.p.v["orders"][0]["played"] = json!(true);
        engine.p.v["blockedArtists"] = json!("Artist");
        assert!(engine.p.accept(&event("four", repeat))?);
        engine.process_due(2)?;
        assert_eq!(engine.p.v["orders"][2]["status"], "canceled");
        assert!(s(&engine.p.v["orders"][2], "note").contains("Blocked artist"));
        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn manual_track_selection_only_requeues_the_unresolved_purchase() -> Result<()> {
        let dir =
            std::env::temp_dir().join(format!("TrackBridge-choice-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("channel");
        p.v["reward"] = json!("music");
        p.v["orders"] = json!([{"id":"one","reward":"music","broadcaster":"channel","status":"needs_track","historyHidden":true}]);
        p.save()?;
        let (tx, _rx) = mpsc::channel();
        let mut e = Engine::new(p, tx);
        assert!(needs_review(&e.view().orders[0]));
        assert_eq!(e.p.next(now()), None);
        assert!(e.command(Cmd::Resolve("one".into(), true)).is_err());
        assert!(
            e.command(Cmd::ChooseTrack("one".into(), "invalid".into()))
                .is_err()
        );
        let link = "https://open.spotify.com/track/3qWjq3rURGmsWEfIpAo6IP";
        e.command(Cmd::ChooseTrack("one".into(), link.into()))?;
        assert!(
            e.command(Cmd::ChooseTrack("one".into(), link.into()))
                .is_err()
        );
        drop(e);
        let p = Profile::open(dir.clone())?;
        assert_eq!(p.next(now()), Some(0));
        assert_eq!(
            p.v["orders"][0]["uri"],
            "spotify:track:3qWjq3rURGmsWEfIpAo6IP"
        );
        assert!(!needs_review(&p.v["orders"][0]));
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn choice_timeout_is_persistent_scoped_and_never_touches_uncertain_sends() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "TrackBridge-clock-test-{:x}",
            rand::random::<u128>()
        ));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["reward"] = json!("current");
        p.v["twitch"]["access_token"] = json!("fixture");
        p.v["orders"] = json!([
            {"status":"needs_track","broadcaster":"owner","reward":"previous","id":"old","historyHidden":true},
            {"status":"uncertain","choiceSince":1},
            {"status":"sending","choiceSince":1},
            {"status":"manual","choiceSince":1},
            {"status":"queued","choiceSince":1},
            {"status":"pending","choiceSince":1},
            {"status":"needs_track","id":"foreign","broadcaster":"other","choiceSince":1}
        ]);
        p.save()?;
        drop(p);
        let opened = now();
        let p = Profile::open(dir.clone())?;
        let since = n(&p.v["orders"][0], "choiceSince");
        assert!(since >= opened);
        let (tx, _rx) = mpsc::channel();
        let mut engine = Engine::new(p, tx);
        engine.command(Cmd::Set(json!({"trackChoiceMinutes":0})))?;
        assert!(!engine.p.expire_track_choices(since + 999999)?);
        engine.command(Cmd::Set(json!({"trackChoiceMinutes":2})))?;
        assert!(
            engine
                .command(Cmd::Set(json!({"trackChoiceMinutes":-1})))
                .is_err()
        );
        drop(engine);
        let mut p = Profile::open(dir.clone())?;
        assert_eq!(n(&p.v, "trackChoiceMinutes"), 2);
        assert_eq!(n(&p.v["orders"][0], "choiceSince"), since);
        p.expire_track_choices(since + 119)?;
        assert_eq!(p.v["orders"][0]["status"], "needs_track");
        assert_eq!(p.due_choice_refund(since + 119), None);
        assert!(p.expire_track_choices(since + 120)?);
        assert_eq!(p.due_choice_refund(since + 120), Some(0));
        assert!(!p.expire_track_choices(since + 121)?);
        for (i, status) in [
            "reject",
            "uncertain",
            "uncertain",
            "manual",
            "queued",
            "pending",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(s(&p.v["orders"][i], "status"), *status);
        }
        let (tx, _rx) = mpsc::channel();
        let mut engine = Engine::new(p, tx);
        assert!(
            engine
                .command(Cmd::ChooseTrack(
                    "old".into(),
                    "spotify:track:6nxwpI2PRJSgDwSxOl0n8e".into()
                ))
                .is_err()
        );
        engine.p.v["orders"][0]["status"] = json!("manual");
        assert!(engine.command(Cmd::Resolve("old".into(), true)).is_err());
        drop(engine);
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }
}
