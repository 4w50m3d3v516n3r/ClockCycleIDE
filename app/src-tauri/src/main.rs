// No console window beside the IDE's own.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod language_server;

use std::sync::Mutex;

use tauri::Manager;

/// What the window's commands share.
pub struct State {
    pub config: config::Store,
    /// The open project's folder.
    pub project: Mutex<Option<std::path::PathBuf>>,
    /// The build or installation that runs. There is one at a time.
    pub job: Mutex<Option<cc_build::Job>>,
    pub vice: Mutex<Option<cc_vice::Vice>>,
    /// The standard one of the Linux systems in WSL, once it is known.
    pub standard_linux: Mutex<Option<String>>,
    pub language: language_server::Server,
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Tests have their own settings, and a window where it is in nobody's way.
            let test = std::env::var_os("CLOCKCYCLE_TEST");
            let dir = match &test {
                Some(d) => d.into(),
                None => app.path().app_config_dir()?,
            };
            app.manage(State {
                config: config::Store::open(&dir),
                project: Mutex::default(),
                job: Mutex::default(),
                vice: Mutex::default(),
                standard_linux: Mutex::default(),
                language: language_server::Server::default(),
            });
            // Without clipboard access, WebView2 asks the person for permission when they choose Paste in a menu.
            let mut window = tauri::WebviewWindowBuilder::from_config(app, &app.config().app.windows[0])?.enable_clipboard_access();
            if test.is_some() {
                window = window.position(-4000.0, 0.0).focused(false).skip_taskbar(true);
            }
            window.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::environment,
            commands::config_get,
            commands::config_set,
            commands::install_compiler,
            commands::project_create,
            commands::project_open,
            commands::project_close,
            commands::project_tree,
            commands::project_settings,
            commands::file_read,
            commands::file_read_outside,
            commands::file_write,
            commands::file_changed,
            commands::entry_create,
            commands::entry_rename,
            commands::entry_delete,
            commands::unsaved_keep,
            commands::unsaved_forget,
            commands::build,
            commands::run,
            commands::cancel,
            commands::language_start,
            commands::language_send,
            commands::language_stop,
        ])
        .build(tauri::generate_context!())
        .expect("the window's parts are built in")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                // VICE stays open: somebody may still be playing.
                let s = app.state::<State>();
                s.language.stop();
                if let Some(j) = s.job.lock().unwrap().take() {
                    j.cancel();
                }
            }
        });
}
