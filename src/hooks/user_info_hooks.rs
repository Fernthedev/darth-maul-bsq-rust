use std::sync::Mutex;

use bs_cordl::{
    GlobalNamespace::{
        self, ColorManager, NoteBasicCutInfoHelper, StandardLevelGameplayManager,
        StandardLevelGameplayManager_GameState, StandardLevelScenesTransitionSetupData,
    },
    UnityEngine,
};
use quest_hook::{
    hook,
    libil2cpp::{ByRef, ByRefMut, Gc},
};

use crate::config::CONFIG;

pub static CURRENTLY_IN_LEVEL: Mutex<bool> = Mutex::new(false);
pub static LEFT_HANDED: Mutex<bool> = Mutex::new(false);

#[allow(non_snake_case)]
#[hook(StandardLevelGameplayManager::Update)]
fn StandardLevelGameplayManager_Update(this: &mut StandardLevelGameplayManager) {
    *CURRENTLY_IN_LEVEL.lock().unwrap() =
        this._gameState == StandardLevelGameplayManager_GameState::Playing;
    StandardLevelGameplayManager_Update.original(this);
}

#[allow(non_snake_case, clippy::too_many_arguments)]
#[hook(StandardLevelScenesTransitionSetupData::Init)]
fn StandardLevelScenesTransitionSetupData_Init(
    this: &mut StandardLevelScenesTransitionSetupData,
    gameMode: GlobalNamespace::GameMode,
    beatmapKey: ByRef<GlobalNamespace::BeatmapKey>,
    beatmapLevel: Gc<GlobalNamespace::BeatmapLevel>,
    overrideEnvironmentSettings: Gc<GlobalNamespace::OverrideEnvironmentSettings>,
    playerOverrideColorScheme: Gc<GlobalNamespace::ColorScheme>,
    playerOverrideLightshowColors: bool,
    gameplayModifiers: Gc<GlobalNamespace::GameplayModifiers>,
    playerSpecificSettings: Gc<GlobalNamespace::PlayerSpecificSettings>,
    practiceSettings: Gc<GlobalNamespace::PracticeSettings>,
    environmentsListModel: Gc<GlobalNamespace::EnvironmentsListModel>,
    audioClipAsyncLoader: Gc<GlobalNamespace::AudioClipAsyncLoader>,
    settingsManager: Gc<GlobalNamespace::SettingsManager>,
    gameplayAdditionalInformation: Gc<GlobalNamespace::GameplayAdditionalInformation>,
    beatmapDataLoader: Gc<GlobalNamespace::BeatmapDataLoader>,
    beatmapLevelsEntitlementModel: Gc<GlobalNamespace::BeatmapLevelsEntitlementModel>,
    beatmapLevelsModel: Gc<GlobalNamespace::BeatmapLevelsModel>,
    beatmapLevelData: Gc<GlobalNamespace::IBeatmapLevelData>,
) {
    *LEFT_HANDED.lock().unwrap() = playerSpecificSettings._leftHanded;
    StandardLevelScenesTransitionSetupData_Init.original(
        this,
        gameMode,
        beatmapKey,
        beatmapLevel,
        overrideEnvironmentSettings,
        playerOverrideColorScheme,
        playerOverrideLightshowColors,
        gameplayModifiers,
        playerSpecificSettings,
        practiceSettings,
        environmentsListModel,
        audioClipAsyncLoader,
        settingsManager,
        gameplayAdditionalInformation,
        beatmapDataLoader,
        beatmapLevelsEntitlementModel,
        beatmapLevelsModel,
        beatmapLevelData,
    );
}

// ColorManager_ColorForSaberType
#[allow(non_snake_case)]
#[hook(ColorManager::ColorForSaberType)]
fn ColorManager_ColorForSaberType(
    this: &mut ColorManager,
    type_: GlobalNamespace::SaberType,
) -> UnityEngine::Color {
    if CONFIG.lock().unwrap().one_colour {
        return this._colorScheme._saberBColor.clone();
    }
    ColorManager_ColorForSaberType.original(this, type_)
}

#[allow(non_snake_case)]
#[hook(NoteBasicCutInfoHelper::GetBasicCutInfo)]
fn NoteBasicCutInfoHelper_GetBasicCutInfo(
    noteTransform: Gc<UnityEngine::Transform>,
    colorType: GlobalNamespace::ColorType,
    cutDirection: GlobalNamespace::NoteCutDirection,
    saberType: GlobalNamespace::SaberType,
    saberBladeSpeed: f32,
    cutDirVec: UnityEngine::Vector3,
    cutAngleTolerance: f32,
    directionOK: ByRefMut<bool>,
    speedOK: ByRefMut<bool>,
    mut saberTypeOK: ByRefMut<bool>,
    cutDirDeviation: ByRefMut<f32>,
    cutDirAngle: ByRefMut<f32>,
) {
    NoteBasicCutInfoHelper_GetBasicCutInfo.original(
        noteTransform,
        colorType,
        cutDirection,
        saberType,
        saberBladeSpeed,
        cutDirVec,
        cutAngleTolerance,
        directionOK,
        speedOK,
        saberTypeOK,
        cutDirDeviation,
        cutDirAngle,
    );
    if CONFIG.lock().unwrap().one_colour {
        *saberTypeOK = true;
    }
}

pub fn install_hooks() {
    StandardLevelGameplayManager_Update.install().unwrap();
    StandardLevelScenesTransitionSetupData_Init
        .install()
        .unwrap();
    ColorManager_ColorForSaberType.install().unwrap();
    NoteBasicCutInfoHelper_GetBasicCutInfo.install().unwrap();
}
