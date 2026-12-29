//! Turns off score submission while the settings make the game easier.

use crate::config::CONFIG;

// implemented in cpp/scores.cpp
unsafe extern "C" {
    fn darth_maul_set_score_submission(enabled: bool);
}

/// Call this whenever the config changes
pub fn update_submission() {
    let enabled = !CONFIG.lock().unwrap().disables_scores();
    unsafe { darth_maul_set_score_submission(enabled) };
}
