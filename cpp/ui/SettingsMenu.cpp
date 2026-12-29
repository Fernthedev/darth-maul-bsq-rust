#include "Menu.hpp"

#include "HMUI/ViewController.hpp"

using namespace DarthMaul;

/// In the mod settings
static void Show(HMUI::ViewController *view, bool firstActivation) {
  static Menu menu;
  if (!firstActivation) {
    menu.Refresh();
    return;
  }
  menu.Clear();

  auto container =
      BSML::Lite::CreateScrollableSettingsContainer(view->get_transform());
  menu.AddHand(container);
  menu.AddToggle(container, "Swap Controllers", Setting::SwapControllers);
  menu.AddToggle(container, "Disable Rumble", Setting::DisableRumble);
}

void DarthMaul::RegisterSettingsMenu() {
  BSML::Register::RegisterSettingsMenu(
      "Enhanced Play",
      [](HMUI::ViewController *view, bool firstActivation, bool, bool) {
        Show(view, firstActivation);
      },
      false);
}
