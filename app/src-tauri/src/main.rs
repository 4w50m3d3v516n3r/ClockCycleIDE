// No console window beside the IDE's own.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod commands;
mod config;
mod debugger;
mod help;
mod language_server;
mod learn;
mod music;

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
    /// What is where in the program that was started last.
    pub running: Mutex<Option<Vec<cc_proto::Symbol>>>,
    pub debugger: Mutex<Option<std::sync::Arc<cc_debug::Session>>>,
    /// The window's language, as it chose it from the settings or from Windows' language.
    pub ui_language: Mutex<cc_learn::Language>,
    pub language: language_server::Server,
    /// The photo that the window converts, and the number of its newest question.
    pub photo: Mutex<Option<std::sync::Arc<assets::Photo>>>,
    pub converting: std::sync::atomic::AtomicU64,
    /// The C64's characters, from VICE, once they were needed.
    pub characters: Mutex<Option<Vec<u8>>>,
    pub music: music::Music,
    pub learning: learn::Learning,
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
                running: Mutex::default(),
                debugger: Mutex::default(),
                ui_language: Mutex::default(),
                language: language_server::Server::default(),
                photo: Mutex::default(),
                converting: Default::default(),
                characters: Mutex::default(),
                music: music::Music::default(),
                learning: learn::Learning::default(),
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
            commands::install_vice,
            commands::install_build_tools,
            commands::config_get,
            commands::config_set,
            commands::mcp_server,
            commands::language_set,
            commands::install_compiler,
            commands::help_show,
            commands::markdown_html,
            commands::link_open,
            commands::reveal,
            commands::find_in_files,
            commands::project_state_load,
            commands::project_state_save,
            commands::sdk_reference,
            commands::sdk_guide,
            commands::project_create,
            commands::project_create_example,
            commands::examples_list,
            commands::project_open,
            commands::project_use_sdk,
            commands::clean,
            commands::program_run,
            commands::project_close,
            commands::project_tree,
            commands::project_settings,
            commands::file_read,
            commands::file_read_outside,
            commands::file_write,
            commands::file_changed,
            assets::assets_new,
            assets::assets_generate,
            assets::assets_live,
            assets::sprites_import,
            assets::sprites_export,
            assets::tiles_import,
            assets::tiles_export,
            assets::memory_plan,
            assets::character_rom,
            assets::vice_palettes,
            assets::picture_open,
            assets::picture_as_photo,
            assets::picture_convert,
            assets::picture_photo,
            assets::picture_take,
            assets::picture_forget,
            assets::picture_export,
            assets::picture_export_part,
            assets::picture_reference,
            music::music_play,
            music::music_stop,
            music::music_jam,
            music::music_release,
            music::music_effect,
            music::music_mute,
            music::music_status,
            music::music_export,
            music::music_import,
            music::sid_read,
            music::sid_play,
            music::sid_analyse,
            music::sid_export,
            music::midi_inputs,
            music::midi_open,
            commands::entry_create,
            commands::entry_rename,
            commands::entry_delete,
            commands::unsaved_keep,
            commands::unsaved_forget,
            commands::build,
            commands::run,
            commands::cancel,
            debugger::debug_start,
            debugger::debug_attach,
            debugger::debug_connect,
            debugger::debug_abilities,
            debugger::debug_chips,
            debugger::debug_graphics,
            debugger::debug_history,
            debugger::debug_screen,
            debugger::debug_save_screen,
            debugger::debug_modules,
            debugger::debug_end,
            debugger::debug_breakpoints,
            debugger::debug_options,
            debugger::debug_resume,
            debugger::debug_pause,
            debugger::debug_step,
            debugger::debug_run_to,
            debugger::debug_variables,
            debugger::debug_children,
            debugger::debug_evaluate,
            debugger::debug_assign,
            debugger::debug_register,
            debugger::debug_read,
            debugger::debug_write,
            debugger::debug_address,
            debugger::debug_code,
            learn::learn_library,
            learn::learn_lesson,
            learn::learn_see,
            learn::learn_answer,
            learn::learn_exercise,
            learn::learn_program,
            learn::learn_project_lesson,
            learn::learn_check,
            learn::learn_proposal,
            learn::learn_decide,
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
                s.music.stop();
                // The C64 runs on without the debugger.
                *s.debugger.lock().unwrap() = None;
                if let Some(j) = s.job.lock().unwrap().take() {
                    j.cancel();
                }
            }
        });
}
