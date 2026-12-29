#include "Menu.hpp"

using namespace DarthMaul;

/// In the Mods tab next to the song list
static void Show(UnityEngine::GameObject *tab, bool firstActivation) {
  static Menu menu;
  if (!firstActivation) {
    menu.Refresh();
    return;
  }
  menu.Clear();

  auto container = BSML::Lite::CreateScrollableSettingsContainer(tab);
  BSML::Lite::CreateText(container, "* Disables score submission");
  menu.AddPlayStyle(container);
  menu.AddToggle(container, "Single Colour *", Setting::OneColour);
  menu.AddToggle(container, "TECH *", Setting::SwapTopAndBottomRow);
  menu.AddToggle(container, "Half Notes *", Setting::HalfNotes);
  menu.AddToggle(container, "Ignore Chains *", Setting::IgnoreChains);
  menu.AddToggle(container, "Ignore Arcs *", Setting::IgnoreArcs);
}

void DarthMaul::RegisterGameplaySetupTab() {
  BSML::Register::RegisterGameplaySetupTab("Enhanced Play", Show);
}
