use bs_cordl::GlobalNamespace::GameplaySetupViewController;
use quest_hook::hook;
use tracing::{error, info};

use crate::config::{CONFIG, Config};

#[allow(non_snake_case)]
#[hook(GameplaySetupViewController::RefreshContent)]
fn GameplaySetupViewController_RefreshContent(this: &mut GameplaySetupViewController) {
    // Call the original method first
    GameplaySetupViewController_RefreshContent.original(this);

    match Config::read() {
        Ok(config) => *CONFIG.lock().unwrap() = config,
        Err(e) => error!("Failed to read config, keeping the current settings: {e:#}"),
    }

    info!("Darth maul config: {:#?}", CONFIG.lock().unwrap());

    #[cfg(feature = "ui")]
    unsafe {
        crate::darth_maul_invoke_GameplaySetupViewController_RefreshContent(this.into());
    };
}

pub fn install_hooks() {
    GameplaySetupViewController_RefreshContent
        .install()
        .unwrap();
}
