#pragma once

// custom-types/coroutine.hpp needs it
#include <exception>

#include "HMUI/ViewController.hpp"
#include "custom-types/coroutine.hpp"
#include "custom-types/macros.hpp"

DECLARE_CLASS_CODEGEN(EnhancedPlay::UI, EnhancedPlaySettingsViewController,
                      HMUI::ViewController) {
  DECLARE_OVERRIDE_METHOD_MATCH(void, DidActivate,
                                &HMUI::ViewController::DidActivate,
                          bool firstActivation, bool addedToHierarchy,
                          bool screenSystemEnabling);
};