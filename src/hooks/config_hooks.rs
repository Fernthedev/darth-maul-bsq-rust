use bs_cordl::GlobalNamespace::GameplaySetupViewController;
use log::{debug, error};
use quest_hook::hook;

use crate::{
    config::{CONFIG, Config},
    scores,
};

/// Reads the config file again, so that it can be edited while the game runs
#[allow(non_snake_case)]
#[hook(GameplaySetupViewController::RefreshContent)]
fn GameplaySetupViewController_RefreshContent(this: &mut GameplaySetupViewController) {
    // Call the original method first
    GameplaySetupViewController_RefreshContent.original(this);

    match Config::read() {
        Ok(config) => *CONFIG.lock().unwrap() = config,
        Err(e) => error!("Failed to read config, keeping the current settings: {e:#}"),
    }

    debug!("Config: {:#?}", CONFIG.lock().unwrap());

    scores::update_submission();
}

pub fn install_hooks() {
    GameplaySetupViewController_RefreshContent
        .install()
        .unwrap();
}
