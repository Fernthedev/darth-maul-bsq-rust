// What the menus share. They hold no settings of their own: src/ui.rs has the
// state and the rules, and every change goes through it.

#pragma once

#include <cstdint>
#include <exception>
#include <vector>

#include "bsml/BSML-Lite.hpp"
#include "bsml/BSML.hpp"
#include "bsml/BSML/Components/Settings/DropdownListSetting.hpp"
#include "bsml/BSML/Components/Settings/ToggleSetting.hpp"

#include "UnityEngine/GameObject.hpp"

namespace DarthMaul {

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

/// The widgets of one menu. BSML asks for new ones after a soft restart.
class Menu {
public:
  void Clear();
  void AddToggle(UnityEngine::GameObject *parent, StringW label,
                 Setting setting);
  void AddPlayStyle(UnityEngine::GameObject *parent);
  void AddHand(UnityEngine::GameObject *parent);

  /// Shows the current settings, as one setting can change another.
  void Refresh();

private:
  struct Toggle {
    BSML::ToggleSetting *toggle;
    Setting setting;
  };
  std::vector<Toggle> toggles;
  BSML::DropdownListSetting *playStyle = nullptr;
  BSML::DropdownListSetting *hand = nullptr;
  bool refreshing = false;
};

// Each in the file of the same name
void RegisterGameplaySetupTab();
void RegisterSettingsMenu();

} // namespace DarthMaul
