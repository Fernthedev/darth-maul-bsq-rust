// The menus. They hold no settings of their own: src/ui.rs has the state and
// the rules, and every change goes through it.

#include <cstdint>
#include <exception>
#include <span>
#include <string_view>
#include <vector>

#include "bsml/BSML-Lite.hpp"
#include "bsml/BSML.hpp"
#include "bsml/BSML/Components/Settings/DropdownListSetting.hpp"
#include "bsml/BSML/Components/Settings/ToggleSetting.hpp"

#include "HMUI/ViewController.hpp"
#include "UnityEngine/GameObject.hpp"

// Same order as `Setting` in src/config.rs
enum class Setting : uint32_t {
  SwapControllers,
  OneColour,
  SwapTopAndBottomRow,
  HalfNotes,
  IgnoreChains,
  IgnoreArcs,
  LeftHanded,
  DisableRumble,
};

// Implemented in src/ui.rs
extern "C" {
bool darth_maul_get_setting(Setting setting);
void darth_maul_set_setting(Setting setting, bool value);
uint32_t darth_maul_get_play_style();
void darth_maul_set_play_style(uint32_t style);
}

namespace {

// Same order as `PlayStyle` in src/config.rs
constexpr std::string_view PLAY_STYLES[] = {
    "Default",
    "Darth Maul (One Hand)",
    "Darth Maul (Two Hands)",
    "Unicorn Mode *",
    "Single Saber *",
};
constexpr std::string_view HANDS[] = {"Right", "Left"};

/// The widgets of one menu. BSML asks for new ones after a soft restart.
class Menu {
public:
  void Clear() {
    toggles.clear();
    playStyle = nullptr;
    hand = nullptr;
  }

  void AddToggle(UnityEngine::GameObject *parent, StringW label,
                 Setting setting) {
    auto toggle = BSML::Lite::CreateToggle(
        parent, label, darth_maul_get_setting(setting),
        [this, setting](bool value) {
          if (refreshing)
            return;
          darth_maul_set_setting(setting, value);
          Refresh();
        });
    toggles.push_back({toggle, setting});
  }

  void AddPlayStyle(UnityEngine::GameObject *parent) {
    playStyle = BSML::Lite::CreateDropdown(
        parent, "Play Style", PLAY_STYLES[darth_maul_get_play_style()],
        std::span<const std::string_view>(PLAY_STYLES), [this](StringW) {
          darth_maul_set_play_style(playStyle->index);
          Refresh();
        });
  }

  void AddHand(UnityEngine::GameObject *parent) {
    hand = BSML::Lite::CreateDropdown(
        parent, "Dominant Hand",
        HANDS[darth_maul_get_setting(Setting::LeftHanded)],
        std::span<const std::string_view>(HANDS), [this](StringW) {
          darth_maul_set_setting(Setting::LeftHanded, hand->index == 1);
        });
  }

  /// Shows the current settings, as one setting can change another.
  void Refresh() {
    // set_Value runs the toggle's callback
    refreshing = true;
    for (auto [toggle, setting] : toggles)
      toggle->set_Value(darth_maul_get_setting(setting));
    refreshing = false;

    Select(playStyle, darth_maul_get_play_style());
    Select(hand, darth_maul_get_setting(Setting::LeftHanded));
  }

private:
  static void Select(BSML::DropdownListSetting *dropdown, int index) {
    if (!dropdown)
      return;
    dropdown->index = index;
    dropdown->dropdown->SelectCellWithIdx(index);
    dropdown->UpdateState();
  }

  struct Toggle {
    BSML::ToggleSetting *toggle;
    Setting setting;
  };
  std::vector<Toggle> toggles;
  BSML::DropdownListSetting *playStyle = nullptr;
  BSML::DropdownListSetting *hand = nullptr;
  bool refreshing = false;
};

/// In the Mods tab next to the song list
void ShowModifiers(UnityEngine::GameObject *tab, bool firstActivation) {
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

/// In the mod settings
void ShowSettings(HMUI::ViewController *view, bool firstActivation) {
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

} // namespace

// Called from src/ui.rs
extern "C" void darth_maul_register_menus() {
  BSML::Register::RegisterGameplaySetupTab("Enhanced Play", ShowModifiers);
  BSML::Register::RegisterSettingsMenu(
      "Enhanced Play",
      [](HMUI::ViewController *view, bool firstActivation, bool, bool) {
        ShowSettings(view, firstActivation);
      },
      false);
}
