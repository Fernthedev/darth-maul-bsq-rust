use std::{backtrace::Backtrace, panic::PanicHookInfo};

use log::{error, info};
use scotland2_rs::{ModInfo, scotland2_raw::CModInfo};

use crate::config::Config;

pub mod config;
pub mod hooks;
mod scores;
#[cfg(feature = "ui")]
mod ui;

/// Same as `id` and `version` in qpm2.json
pub static MOD_ID: &str = env!("CARGO_PKG_NAME");
pub static VERSION: &str = env!("CARGO_PKG_VERSION");

#[unsafe(no_mangle)]
extern "C" fn setup(modinfo: &mut CModInfo) {
    *modinfo = ModInfo {
        // we have to let the string leak, because the CString is dropped at the end of the function
        id: MOD_ID.to_string(),
        version: VERSION.to_owned(),
        version_long: 1,
    }
    .into();

    // Paper only exists on the Quest
    #[cfg(target_os = "android")]
    paper2_log::Paper2Logger::init_with_max_level(
        log::LevelFilter::Debug,
        Some("DarthMaul".to_owned()),
    )
    .expect("Failed to init paper logging");

    std::panic::set_hook(Box::new(log_panic));
}

/// Logs a panic with a backtrace. The game closes right after it.
fn log_panic(info: &PanicHookInfo<'_>) {
    error!("{info}\n{}", Backtrace::force_capture());
    log::logger().flush();
}

#[unsafe(no_mangle)]
extern "C" fn late_load() {
    info!("Darth Maul mod loading");

    info!("Load config from disk {}", Config::config_path().display());
    let _ = &*config::CONFIG;

    info!("Installing hooks");

    hooks::install_hooks();

    scores::update_submission();

    #[cfg(feature = "ui")]
    ui::init();

    info!("Darth Maul mod finished loading");
}
