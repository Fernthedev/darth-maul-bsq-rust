#pragma once

// custom-types/coroutine.hpp needs it
#include <exception>

#include "HMUI/FlowCoordinator.hpp"
#include "HMUI/ViewController.hpp"
#include "custom-types/coroutine.hpp"
#include "custom-types/macros.hpp"

DECLARE_CLASS_CODEGEN(EnhancedPlay::UI, EnhancedPlayFlowCoordinator,
                      HMUI::FlowCoordinator) {
  DECLARE_OVERRIDE_METHOD_MATCH(void, DidActivate,
                                &HMUI::FlowCoordinator::DidActivate,
                          bool firstActivation, bool addedToHierarchy,
                          bool screenSystemEnabling);
  DECLARE_OVERRIDE_METHOD_MATCH(
      void, BackButtonWasPressed, &HMUI::FlowCoordinator::BackButtonWasPressed,
      HMUI::ViewController *topViewController);
  DECLARE_INSTANCE_FIELD(HMUI::ViewController *,
                         enhancedPlaySettingsViewController);
};