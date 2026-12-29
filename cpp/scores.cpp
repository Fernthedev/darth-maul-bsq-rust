// Turns score submission on and off. MetaCore only has a C++ API, so this
// wraps it for src/scores.rs.

#include <exception>

#include "metacore-bs/game.hpp"

extern "C" void darth_maul_set_score_submission(bool enabled) {
  MetaCore::Game::SetScoreSubmission(MOD_ID, enabled);
}
