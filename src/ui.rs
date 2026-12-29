//! Connects the menus in `cpp/ui/` to the config.

use log::error;

use crate::{
    config::{CONFIG, Config, PlayStyle, Setting},
    scores,
};

// implemented in cpp/ui/register.cpp
unsafe extern "C" {
    fn darth_maul_register_menus();
}

pub fn init() {
    unsafe { darth_maul_register_menus() };
}

/// Changes the config, for the hooks and in the file
fn change(f: impl FnOnce(&mut Config)) {
    let config = {
        let mut config = CONFIG.lock().unwrap();
        f(&mut config);
        config.clone()
    };
    if let Err(e) = config.write() {
        error!("Failed to write config: {e:#}");
    }
    scores::update_submission();
}

// Called from cpp/ui/Menu.cpp. Enums arrive as integers, because C++ could pass a
// value that the Rust enum doesn't have.

#[unsafe(no_mangle)]
extern "C" fn darth_maul_get_setting(setting: u32) -> bool {
    match Setting::from_index(setting) {
        Some(setting) => CONFIG.lock().unwrap().get(setting),
        None => {
            error!("Unknown setting {setting}");
            false
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn darth_maul_set_setting(setting: u32, value: bool) {
    match Setting::from_index(setting) {
        Some(setting) => change(|config| config.set(setting, value)),
        None => error!("Unknown setting {setting}"),
    }
}

#[unsafe(no_mangle)]
extern "C" fn darth_maul_get_play_style() -> u32 {
    CONFIG.lock().unwrap().play_style() as u32
}

#[unsafe(no_mangle)]
extern "C" fn darth_maul_set_play_style(style: u32) {
    match PlayStyle::from_index(style) {
        Some(style) => change(|config| config.set_play_style(style)),
        None => error!("Unknown play style {style}"),
    }
}
