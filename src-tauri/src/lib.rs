mod api;
mod bridge;
mod checks;
mod events;
mod language;
mod orders;
mod player;
mod profile;
mod proxy;
mod queue;
mod runtime;
mod sound;
mod update;

use anyhow::{Context, Result};
use std::path::PathBuf;
use tauri::{
    App, AppHandle, Manager, Wry,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

pub(crate) fn timestamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn show_error_dialog(message: &str) {
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let title = profile::wide("TrackBridge".as_ref());
        let body = profile::wide(message.as_ref());
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn restore_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn setup_tray(app: &mut App<Wry>, lang: &str) -> tauri::Result<bridge::TrayMenuItems> {
    let en = lang == "en";
    let open = MenuItem::with_id(
        app,
        "tray_open",
        if en { "Open" } else { "Открыть" },
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(
        app,
        "tray_quit",
        if en { "Exit" } else { "Выйти" },
        true,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("TrackBridge")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray_open" => restore_main_window(app),
            "tray_quit" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.close();
                } else {
                    app.exit(0);
                }
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => restore_main_window(tray.app_handle()),
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.to_owned());
    }
    let _tray = builder.build(app)?;

    Ok(bridge::TrayMenuItems { open, quit })
}

fn run_app() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let has = |flag: &str| args.iter().any(|x| x == flag);
    let exe = std::env::current_exe()?;
    let root = exe.parent().context("Application directory")?.to_path_buf();

    if has("--self-test") {
        let report = checks::run();
        let text = match &report {
            Ok(n) => format!("PASS: {n} Rust checks. Offline."),
            Err(e) => format!("FAIL: {e:#}"),
        };
        std::fs::write(root.join("self-test.txt"), text)?;
        report?;
        return Ok(());
    }

    if has("--apply-update") {
        anyhow::ensure!(args.len() == 5, "Invalid update arguments");
        return update::apply(
            args[2].to_string_lossy().parse()?,
            &PathBuf::from(&args[3]),
            &PathBuf::from(&args[4]),
        );
    }

    let _instance = profile::Instance::lock()?;
    update::cleanup(&root);

    let dir = profile::data_dir(&root);
    let profile = profile::Profile::open(dir)?;

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(move |app| {
            let initial_lang = profile::s(&profile.v, "language").to_owned();
            let tray_items = setup_tray(app, &initial_lang)?;
            let handle =
                bridge::EngineHandle::start(profile, root, app.handle().clone(), Some(tray_items));
            app.manage(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bridge::get_state,
            bridge::set_prefs,
            bridge::start_reception,
            bridge::set_intake_paused,
            bridge::stop_reception,
            bridge::connect_provider,
            bridge::cancel_connection,
            bridge::refresh_rewards,
            bridge::create_reward,
            bridge::check_player,
            bridge::check_reward,
            bridge::check_setup,
            bridge::skip_track,
            bridge::reset_votes,
            bridge::hide_orders,
            bridge::mark_played,
            bridge::clear_played,
            bridge::choose_track,
            bridge::resolve_order,
            bridge::preview_sound,
            bridge::import_sound,
            bridge::enter_demo,
            bridge::exit_demo,
            bridge::run_demo,
            bridge::check_updates,
            bridge::install_update,
            bridge::open_external_url,
            bridge::minimize_to_tray,
            bridge::clear_logs,
        ])
        .build(tauri::generate_context!())
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    app.run(|app_handle, event| {
        if let tauri::RunEvent::Exit = event
            && let Some(handle) = app_handle.try_state::<bridge::EngineHandle>()
        {
            handle.shutdown();
        }
    });

    Ok(())
}

pub fn run() {
    if let Err(e) = run_app() {
        if !std::env::args_os().any(|x| x == "--self-test") {
            show_error_dialog(&format!("{e:#}"));
        }
        std::process::exit(1);
    }
}
