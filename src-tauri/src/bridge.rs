use crate::{
    api::{Cancel, DevicePrompt},
    language,
    profile::{now, s},
    runtime::{Cmd, DemoScenario, Engine, Reply, View},
    update,
};
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State, Wry, menu::MenuItem};

const MAX_LOGS: usize = 2000;
const UPDATE_INTERVAL_SECS: i64 = 21_600;

pub const EVENT_STATE_CHANGED: &str = "state:changed";
pub const EVENT_LOG_ENTRY: &str = "log:entry";
pub const EVENT_SETUP_ERROR: &str = "setup:error";
pub const EVENT_ORDER_ACTION_ERROR: &str = "order:action-error";
pub const EVENT_DEMO_OPEN_ORDER: &str = "demo:open-order";
pub const EVENT_AUTH_DEVICE_PROMPT: &str = "auth:device-prompt";
pub const EVENT_UPDATE_STATUS: &str = "update:status";

#[derive(Clone)]
pub struct TrayMenuItems {
    pub open: MenuItem<Wry>,
    pub quit: MenuItem<Wry>,
}

impl TrayMenuItems {
    pub fn set_language(&self, lang: &str) {
        let en = lang == "en";
        let _ = self.open.set_text(if en { "Open" } else { "Открыть" });
        let _ = self.quit.set_text(if en { "Exit" } else { "Выйти" });
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub message: String,
}

/// Deliberately does NOT implement Debug and is NEVER persisted or written to logs.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicePromptPayload {
    pub code: String,
    pub expires_at: i64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatusPayload {
    pub checking: bool,
    pub ready: bool,
    pub error: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateChangedPayload<'a> {
    #[serde(flatten)]
    pub view: &'a View,
    pub pending_count: usize,
    pub connecting: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupErrorPayload {
    pub message: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderActionErrorPayload {
    pub order_id: String,
    pub message: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoOpenOrderPayload {
    pub order_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub view: View,
    pub app_version: String,
    pub update_checking: bool,
    pub update_ready: bool,
    pub update_error: Option<String>,
    pub logs: Vec<LogEntry>,
    pub pending_count: usize,
    pub connecting: bool,
    pub device_prompt: Option<DevicePromptPayload>,
}

struct BridgeState {
    view: View,
    logs: VecDeque<LogEntry>,
    pending_count: usize,
    login_cancel: Option<Cancel>,
    login_seq: u64,
    device_prompt: Option<DevicePromptPayload>,
    update_checking: bool,
    update_stage: Option<PathBuf>,
    update_error: Option<String>,
    next_update: i64,
    last_tray_lang: String,
}

impl BridgeState {
    fn new(view: View) -> Self {
        let lang = s(&view.prefs, "language").to_owned();
        Self {
            view,
            logs: VecDeque::new(),
            pending_count: 0,
            login_cancel: None,
            login_seq: 0,
            device_prompt: None,
            update_checking: false,
            update_stage: None,
            update_error: None,
            next_update: now() + 3,
            last_tray_lang: lang,
        }
    }

    fn lang(&self) -> &str {
        let lang = s(&self.view.prefs, "language");
        if lang.is_empty() { "ru" } else { lang }
    }

    fn state_payload(&self) -> StateChangedPayload<'_> {
        StateChangedPayload {
            view: &self.view,
            pending_count: self.pending_count,
            connecting: self.login_cancel.is_some(),
        }
    }

    fn update_status(&self) -> UpdateStatusPayload {
        UpdateStatusPayload {
            checking: self.update_checking,
            ready: self.update_stage.is_some(),
            error: self.update_error.clone(),
        }
    }

    fn push_log(&mut self, localized_message: String) -> LogEntry {
        let entry = LogEntry {
            timestamp: crate::timestamp(),
            message: localized_message,
        };
        self.logs.push_back(entry.clone());
        while self.logs.len() > MAX_LOGS {
            self.logs.pop_front();
        }
        entry
    }
}

pub struct EngineHandle {
    tx: Mutex<Sender<Cmd>>,
    exit: Cancel,
    root: PathBuf,
    state: Arc<Mutex<BridgeState>>,
    engine_join: Mutex<Option<JoinHandle<()>>>,
}

impl EngineHandle {
    pub fn start(
        profile: crate::profile::Profile,
        root: PathBuf,
        app: AppHandle,
        tray_items: Option<TrayMenuItems>,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let (rtx, rrx) = mpsc::channel();
        let engine = Engine::new(profile, rtx);
        let initial_view = engine.view();
        let exit = Arc::new(AtomicBool::new(false));
        let engine_exit = exit.clone();
        let engine_join = std::thread::spawn(move || engine.run(rx, engine_exit, false));

        let state = Arc::new(Mutex::new(BridgeState::new(initial_view)));
        let tray = Arc::new(Mutex::new(tray_items));

        spawn_reply_pump(
            rrx,
            exit.clone(),
            root.clone(),
            state.clone(),
            tray.clone(),
            app,
        );

        Self {
            tx: Mutex::new(tx),
            exit,
            root,
            state,
            engine_join: Mutex::new(Some(engine_join)),
        }
    }

    pub fn shutdown(&self) {
        {
            let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(cancel) = st.login_cancel.take() {
                cancel.store(true, Ordering::Relaxed);
            }
            st.device_prompt = None;
        }
        self.exit.store(true, Ordering::Relaxed);
        {
            let tx = self.tx.lock().unwrap_or_else(|e| e.into_inner());
            let _ = tx.send(Cmd::Quit);
        }
        if let Some(join) = self
            .engine_join
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            let _ = join.join();
        }
    }

    fn send_cmd(&self, app: &AppHandle, cmd: Cmd) -> Result<(), String> {
        let tx = self.tx.lock().unwrap_or_else(|e| e.into_inner());
        if self.exit.load(Ordering::Relaxed) {
            return Err("TrackBridge is closing".to_owned());
        }
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        tx.send(cmd)
            .map_err(|_| "Engine channel closed".to_owned())?;
        // Keep the command's pending event ahead of its state and completion replies.
        st.pending_count += 1;
        let _ = app.emit(EVENT_STATE_CHANGED, st.state_payload());
        Ok(())
    }

    fn trigger_update_check(&self, app: &AppHandle) -> UpdateStatusPayload {
        spawn_update_check(&self.state, &self.root, app)
    }

    fn current_lang(&self) -> String {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.lang().to_owned()
    }
}

fn sync_tray_language(tray: &Arc<Mutex<Option<TrayMenuItems>>>, lang: &str) {
    let items = tray.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(items) = items {
        items.set_language(lang);
    }
}

fn spawn_update_check(
    state: &Arc<Mutex<BridgeState>>,
    root: &Path,
    app: &AppHandle,
) -> UpdateStatusPayload {
    let status = {
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        if st.view.demo || st.update_checking {
            return st.update_status();
        }
        st.update_checking = true;
        st.update_error = None;
        st.next_update = now() + UPDATE_INTERVAL_SECS;
        st.update_status()
    };
    let _ = app.emit(EVENT_UPDATE_STATUS, status.clone());

    let state = state.clone();
    let root = root.to_path_buf();
    let app = app.clone();
    std::thread::spawn(move || {
        let result = update::prepare(&root);
        let (status, log_entry) = {
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            let lang = st.lang().to_owned();
            let en = lang == "en";
            st.update_checking = false;
            match result {
                Ok(stage) => {
                    let ready = stage.is_some();
                    st.update_stage = stage;
                    st.update_error = None;
                    let msg = if ready {
                        if en {
                            "Update ready"
                        } else {
                            "Обновление готово"
                        }
                    } else if en {
                        "Up to date"
                    } else {
                        "Установлена актуальная версия"
                    };
                    let entry = st.push_log(msg.to_owned());
                    (st.update_status(), entry)
                }
                Err(err) => {
                    let detail = language::message(&lang, &crate::api::describe(&err)).into_owned();
                    st.update_error = Some(detail.clone());
                    let prefix = if en {
                        "Updates"
                    } else {
                        "Обновления"
                    };
                    let entry = st.push_log(format!("{prefix} · {detail}"));
                    (st.update_status(), entry)
                }
            }
        };
        let _ = app.emit(EVENT_LOG_ENTRY, log_entry);
        let _ = app.emit(EVENT_UPDATE_STATUS, status);
    });

    status
}

fn spawn_reply_pump(
    rrx: Receiver<Reply>,
    exit: Cancel,
    root: PathBuf,
    state: Arc<Mutex<BridgeState>>,
    tray: Arc<Mutex<Option<TrayMenuItems>>>,
    app: AppHandle,
) {
    std::thread::spawn(move || {
        while !exit.load(Ordering::Relaxed) {
            match rrx.recv_timeout(Duration::from_millis(250)) {
                Ok(reply) => match reply {
                    Reply::State(view) => {
                        let tray_lang = {
                            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                            let new_lang = s(&view.prefs, "language").to_owned();
                            let changed_lang =
                                !new_lang.is_empty() && new_lang != st.last_tray_lang;
                            if changed_lang {
                                st.last_tray_lang = new_lang.clone();
                            }
                            st.view = view;
                            let _ = app.emit(EVENT_STATE_CHANGED, st.state_payload());
                            changed_lang.then_some(new_lang)
                        };
                        if let Some(lang) = tray_lang {
                            sync_tray_language(&tray, &lang);
                        }
                    }
                    Reply::OrderProgress(orders, queue) => {
                        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                        st.view.orders = orders;
                        st.view.queue = queue;
                        let _ = app.emit(EVENT_STATE_CHANGED, st.state_payload());
                    }
                    Reply::Log(raw) => {
                        let entry = {
                            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                            let localized = language::message(st.lang(), &raw).into_owned();
                            st.push_log(localized)
                        };
                        let _ = app.emit(EVENT_LOG_ENTRY, entry);
                    }
                    Reply::SetupFailed(raw) => {
                        let message = {
                            let st = state.lock().unwrap_or_else(|e| e.into_inner());
                            language::message(st.lang(), &raw).into_owned()
                        };
                        let _ = app.emit(EVENT_SETUP_ERROR, SetupErrorPayload { message });
                    }
                    Reply::OrderActionFailed(order_id, raw) => {
                        let message = {
                            let st = state.lock().unwrap_or_else(|e| e.into_inner());
                            language::message(st.lang(), &raw).into_owned()
                        };
                        let _ = app.emit(
                            EVENT_ORDER_ACTION_ERROR,
                            OrderActionErrorPayload { order_id, message },
                        );
                    }
                    Reply::OpenDemoOrder(order_id) => {
                        let is_demo = state.lock().unwrap_or_else(|e| e.into_inner()).view.demo;
                        if is_demo {
                            let _ =
                                app.emit(EVENT_DEMO_OPEN_ORDER, DemoOpenOrderPayload { order_id });
                        }
                    }
                    Reply::Ready(login) => {
                        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                        st.pending_count = st.pending_count.saturating_sub(1);
                        if let (Some(active), Some(completed)) = (&st.login_cancel, login)
                            && Arc::ptr_eq(active, &completed)
                        {
                            st.login_cancel = None;
                        }
                        let _ = app.emit(EVENT_STATE_CHANGED, st.state_payload());
                    }
                },
                Err(RecvTimeoutError::Timeout) => {
                    let due = {
                        let st = state.lock().unwrap_or_else(|e| e.into_inner());
                        !st.view.demo
                            && !st.update_checking
                            && st.update_stage.is_none()
                            && now() >= st.next_update
                    };
                    if due {
                        let _ = spawn_update_check(&state, &root, &app);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
}

fn spawn_device_prompt_relay(
    prompt_rx: Receiver<DevicePrompt>,
    cancel: Cancel,
    login_seq: u64,
    state: Arc<Mutex<BridgeState>>,
    app: AppHandle,
) {
    std::thread::spawn(move || {
        let mut active_expires: Option<i64> = None;
        loop {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            match prompt_rx.recv_timeout(Duration::from_millis(200)) {
                Ok(prompt) => {
                    active_expires = Some(prompt.expires);
                    let payload = DevicePromptPayload {
                        code: prompt.code,
                        expires_at: prompt.expires,
                    };
                    let still_current = {
                        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                        if st.login_seq == login_seq {
                            st.device_prompt = Some(payload.clone());
                            true
                        } else {
                            false
                        }
                    };
                    if still_current {
                        let _ = app.emit(EVENT_AUTH_DEVICE_PROMPT, Some(payload));
                    } else {
                        break;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if active_expires.is_some_and(|exp| now() >= exp) {
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }

        let cleared = {
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            if st.login_seq == login_seq {
                st.device_prompt.take().is_some()
            } else {
                false
            }
        };
        if cleared {
            let _ = app.emit(
                EVENT_AUTH_DEVICE_PROMPT,
                Option::<DevicePromptPayload>::None,
            );
        }
    });
}

// ============================================================================
// Tauri v2 Commands
// ============================================================================

#[tauri::command]
pub fn get_state(handle: State<'_, EngineHandle>) -> AppSnapshot {
    let st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
    AppSnapshot {
        view: st.view.clone(),
        app_version: update::CURRENT.to_owned(),
        update_checking: st.update_checking,
        update_ready: st.update_stage.is_some(),
        update_error: st.update_error.clone(),
        logs: st.logs.iter().cloned().collect(),
        pending_count: st.pending_count,
        connecting: st.login_cancel.is_some(),
        device_prompt: st.device_prompt.clone(),
    }
}

#[tauri::command]
pub async fn set_prefs(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    patch: Value,
) -> Result<(), String> {
    if !patch.is_object() {
        return Err("Invalid settings patch".to_owned());
    }
    let (reply, result) = mpsc::channel();
    handle.send_cmd(&app, Cmd::SavePrefs(patch, reply))?;
    let saved = tauri::async_runtime::spawn_blocking(move || result.recv())
        .await
        .map_err(|error| error.to_string())?
        .map_err(|_| "Engine stopped before saving settings".to_owned())?;
    saved.map_err(|error| language::message(&handle.current_lang(), &error).into_owned())
}

#[tauri::command]
pub fn start_reception(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Start)
}

#[tauri::command]
pub fn set_intake_paused(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    paused: bool,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::PauseIntake(paused))
}

#[tauri::command]
pub fn stop_reception(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Stop)
}

#[tauri::command]
pub fn connect_provider(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    provider: String,
    twitch_id: Option<String>,
    spotify_id: Option<String>,
) -> Result<(), String> {
    let sp = match provider.as_str() {
        "spotify" => true,
        "twitch" => false,
        _ => return Err("Unsupported provider".to_owned()),
    };

    let mut ids = Map::new();
    if let Some(id) = twitch_id {
        ids.insert("twitchId".to_owned(), json!(id.trim()));
    }
    if let Some(id) = spotify_id {
        ids.insert("spotifyId".to_owned(), json!(id.trim()));
    }

    let cancel = Arc::new(AtomicBool::new(false));
    let (prompt_tx, prompt_rx) = mpsc::channel::<DevicePrompt>();

    let (login_seq, had_prompt) = {
        let mut st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = st.login_cancel.replace(cancel.clone()) {
            prev.store(true, Ordering::Relaxed);
        }
        st.login_seq = st.login_seq.wrapping_add(1);
        let had = st.device_prompt.take().is_some();
        (st.login_seq, had)
    };
    if had_prompt {
        let _ = app.emit(
            EVENT_AUTH_DEVICE_PROMPT,
            Option::<DevicePromptPayload>::None,
        );
    }

    spawn_device_prompt_relay(
        prompt_rx,
        cancel.clone(),
        login_seq,
        handle.state.clone(),
        app.clone(),
    );

    let result = handle.send_cmd(
        &app,
        Cmd::Login(sp, Value::Object(ids), cancel.clone(), prompt_tx),
    );
    if result.is_err() {
        let mut st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
        if st
            .login_cancel
            .as_ref()
            .is_some_and(|active| Arc::ptr_eq(active, &cancel))
        {
            st.login_cancel = None;
        }
    }
    result
}

#[tauri::command]
pub fn cancel_connection(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    let cleared = {
        let mut st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cancel) = st.login_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
            let _ = app.emit(EVENT_STATE_CHANGED, st.state_payload());
        }
        st.device_prompt.take().is_some()
    };
    if cleared {
        let _ = app.emit(
            EVENT_AUTH_DEVICE_PROMPT,
            Option::<DevicePromptPayload>::None,
        );
    }
    Ok(())
}

#[tauri::command]
pub async fn refresh_rewards(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    twitch_id: Option<String>,
    spotify_id: Option<String>,
) -> Result<(), String> {
    if twitch_id.is_some() || spotify_id.is_some() {
        let mut ids = Map::new();
        if let Some(id) = twitch_id {
            ids.insert("twitchId".to_owned(), json!(id.trim()));
        }
        if let Some(id) = spotify_id {
            ids.insert("spotifyId".to_owned(), json!(id.trim()));
        }
        set_prefs(app.clone(), handle.clone(), Value::Object(ids)).await?;
    }
    handle.send_cmd(&app, Cmd::Rewards)
}

#[tauri::command]
pub fn create_reward(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    title: String,
    cost: u64,
) -> Result<(), String> {
    if title.trim().is_empty() || cost == 0 || cost > 1_000_000_000 {
        let lang = handle.current_lang();
        return Err(language::message(&lang, "Invalid reward").into_owned());
    }
    handle.send_cmd(&app, Cmd::Create(title.trim().to_owned(), cost as i64))
}

#[tauri::command]
pub fn check_player(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Check)
}

#[tauri::command]
pub fn check_reward(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::CheckReward)
}

#[tauri::command]
pub fn check_setup(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::CheckSetup)
}

#[tauri::command]
pub fn skip_track(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Skip)
}

#[tauri::command]
pub fn reset_votes(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Reset)
}

#[tauri::command]
pub fn hide_orders(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    ids: Vec<String>,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Hide(ids))
}

#[tauri::command]
pub fn mark_played(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    order_id: String,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::MarkPlayed(order_id))
}

#[tauri::command]
pub fn clear_played(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Clean)
}

#[tauri::command]
pub fn choose_track(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    order_id: String,
    track_input: String,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::ChooseTrack(order_id, track_input))
}

#[tauri::command]
pub fn resolve_order(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    order_id: String,
    added: bool,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Resolve(order_id, added))
}

#[tauri::command]
pub fn preview_sound(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Preview)
}

#[tauri::command]
pub fn import_sound(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    path: String,
) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::Import(PathBuf::from(path)))
}

#[tauri::command]
pub fn enter_demo(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::EnterDemo)
}

#[tauri::command]
pub fn exit_demo(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    handle.send_cmd(&app, Cmd::ExitDemo)
}

#[tauri::command]
pub fn run_demo(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
    scenario: String,
) -> Result<(), String> {
    let scenario = match scenario.as_str() {
        "success" => DemoScenario::Success,
        "refund" => DemoScenario::Refund,
        "choose_track" => DemoScenario::ChooseTrack,
        _ => return Err("Unknown demo scenario".to_owned()),
    };
    handle.send_cmd(&app, Cmd::RunDemo(scenario))
}

#[tauri::command]
pub fn check_updates(
    app: AppHandle,
    handle: State<'_, EngineHandle>,
) -> Result<UpdateStatusPayload, String> {
    Ok(handle.trigger_update_check(&app))
}

#[tauri::command]
pub fn install_update(app: AppHandle, handle: State<'_, EngineHandle>) -> Result<(), String> {
    let stage = {
        let st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
        st.update_stage.clone()
    };
    let Some(stage) = stage else {
        let lang = handle.current_lang();
        return Err(if lang == "en" {
            "No update ready to install".to_owned()
        } else {
            "Нет подготовленного обновления".to_owned()
        });
    };
    update::launch(&stage).map_err(|e| {
        let lang = handle.current_lang();
        language::message(&lang, &crate::api::describe(&e)).into_owned()
    })?;
    handle.shutdown();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        app.exit(0);
    });
    Ok(())
}

#[tauri::command]
pub fn open_external_url(handle: State<'_, EngineHandle>, url: String) -> Result<(), String> {
    crate::api::open_url(&url).map_err(|e| {
        let lang = handle.current_lang();
        language::message(&lang, &e.to_string()).into_owned()
    })
}

#[tauri::command]
pub fn minimize_to_tray(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn clear_logs(handle: State<'_, EngineHandle>) -> Result<(), String> {
    let mut st = handle.state.lock().unwrap_or_else(|e| e.into_inner());
    st.logs.clear();
    Ok(())
}
