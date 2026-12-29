#include "Menu.hpp"

#include <span>
#include <string_view>

using namespace DarthMaul;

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

void Select(BSML::DropdownListSetting *dropdown, int index) {
  if (!dropdown)
    return;
  dropdown->index = index;
  dropdown->dropdown->SelectCellWithIdx(index);
  dropdown->UpdateState();
}

} // namespace

void Menu::Clear() {
  toggles.clear();
  playStyle = nullptr;
  hand = nullptr;
}

void Menu::AddToggle(UnityEngine::GameObject *parent, StringW label,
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

void Menu::AddPlayStyle(UnityEngine::GameObject *parent) {
  playStyle = BSML::Lite::CreateDropdown(
      parent, "Play Style", PLAY_STYLES[darth_maul_get_play_style()],
      std::span<const std::string_view>(PLAY_STYLES), [this](StringW) {
        darth_maul_set_play_style(playStyle->index);
        Refresh();
      });
}

void Menu::AddHand(UnityEngine::GameObject *parent) {
  hand = BSML::Lite::CreateDropdown(
      parent, "Dominant Hand",
      HANDS[darth_maul_get_setting(Setting::LeftHanded)],
      std::span<const std::string_view>(HANDS), [this](StringW) {
        darth_maul_set_setting(Setting::LeftHanded, hand->index == 1);
      });
}

void Menu::Refresh() {
  // set_Value runs the toggle's callback
  refreshing = true;
  for (auto [toggle, setting] : toggles)
    toggle->set_Value(darth_maul_get_setting(setting));
  refreshing = false;

  Select(playStyle, darth_maul_get_play_style());
  Select(hand, darth_maul_get_setting(Setting::LeftHanded));
}
