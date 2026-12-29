#include "Menu.hpp"

// Called from src/ui.rs
extern "C" void darth_maul_register_menus() {
  DarthMaul::RegisterGameplaySetupTab();
  DarthMaul::RegisterSettingsMenu();
}
