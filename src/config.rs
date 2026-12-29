use std::{path::PathBuf, sync::LazyLock};

use bs_cordl::GlobalNamespace::ColorType;
use serde::{Deserialize, Serialize};

use log::error;
use std::sync::Mutex;

/// Not the mod id, so that settings from before the id changed still work
const CONFIG_NAME: &str = "darth_maul";

// Custom serde implementation for ColorType
mod color_type_serde {
    use bs_cordl::GlobalNamespace::ColorType;
    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(color: &ColorType, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_i32(*color as i32)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<ColorType, D::Error>
    where
        D: Deserializer<'de>,
    {
        let v = i32::deserialize(deserializer)?;
        Ok(match v {
            0 => ColorType::ColorA,
            1 => ColorType::ColorB,
            -1 => ColorType::None,
            _ => ColorType::default(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub darth_maul_one_hand: bool,
    pub darth_maul_both_hands: bool,
    pub unicorn_mode: bool,
    pub swap_controllers: bool,
    pub one_saber: bool,
    pub one_colour: bool,
    pub swap_top_and_bottom_row: bool,
    pub half_notes: bool,
    pub ignore_burst_sliders: bool,
    pub ignore_arc_sliders: bool,
    #[serde(with = "color_type_serde", default)]
    pub main_hand: ColorType,
    pub disable_rumble: bool,
}

/// How the sabers are held. Only one can be active.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayStyle {
    Default,
    DarthMaulOneHand,
    DarthMaulBothHands,
    Unicorn,
    OneSaber,
}

impl PlayStyle {
    // same order as PLAY_STYLES in cpp/ui/Menu.cpp
    const ALL: [Self; 5] = [
        Self::Default,
        Self::DarthMaulOneHand,
        Self::DarthMaulBothHands,
        Self::Unicorn,
        Self::OneSaber,
    ];

    pub fn from_index(index: u32) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }
}

/// The settings that are on or off
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Setting {
    SwapControllers,
    OneColour,
    SwapTopAndBottomRow,
    HalfNotes,
    IgnoreChains,
    IgnoreArcs,
    LeftHanded,
    DisableRumble,
}

impl Setting {
    // same order as Setting in cpp/ui/Menu.hpp
    const ALL: [Self; 8] = [
        Self::SwapControllers,
        Self::OneColour,
        Self::SwapTopAndBottomRow,
        Self::HalfNotes,
        Self::IgnoreChains,
        Self::IgnoreArcs,
        Self::LeftHanded,
        Self::DisableRumble,
    ];

    pub fn from_index(index: u32) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }
}

pub static CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| {
    let config = Config::read().unwrap_or_else(|e| {
        error!("Failed to read config, using the defaults: {e:#}");
        Config::default()
    });
    Mutex::new(config)
});

impl Config {
    pub fn config_path() -> PathBuf {
        // https://github.com/QuestPackageManager/beatsaber-hook/blob/cb4d28151b25ac5eda7acc330f4e71e918f8bf71/shared/config/config-utils.hpp#L19-L24
        // /sdcard/ModData/{}/Configs/

        // TODO: Use modloader function to get mod path
        let game_path = "com.beatgames.beatsaber"; // Beatsaber package name

        format!("/sdcard/ModData/{game_path}/Configs/{CONFIG_NAME}.json").into()
    }

    pub fn read() -> anyhow::Result<Self> {
        let path = Self::config_path();

        if !path.exists() {
            let default = Self::default();
            default.write()?;
            return Ok(default);
        }

        let file = std::fs::File::open(&path)?;
        let reader = std::io::BufReader::new(file);
        let config = serde_json::from_reader(reader)?;
        Ok(config)
    }

    pub fn write(&self) -> anyhow::Result<()> {
        let path = Self::config_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }

        let file = std::fs::File::create(&path)?;
        let writer = std::io::BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &self)?;
        Ok(())
    }

    pub fn play_style(&self) -> PlayStyle {
        if self.darth_maul_one_hand {
            PlayStyle::DarthMaulOneHand
        } else if self.darth_maul_both_hands {
            PlayStyle::DarthMaulBothHands
        } else if self.unicorn_mode {
            PlayStyle::Unicorn
        } else if self.one_saber {
            PlayStyle::OneSaber
        } else {
            PlayStyle::Default
        }
    }

    pub fn set_play_style(&mut self, style: PlayStyle) {
        self.darth_maul_one_hand = style == PlayStyle::DarthMaulOneHand;
        self.darth_maul_both_hands = style == PlayStyle::DarthMaulBothHands;
        self.unicorn_mode = style == PlayStyle::Unicorn;
        self.one_saber = style == PlayStyle::OneSaber;

        match style {
            // the only saber has to be able to cut every note
            PlayStyle::Unicorn => self.one_colour = true,
            // it removes the notes of the other colour instead
            PlayStyle::OneSaber => self.one_colour = false,
            _ => {}
        }
    }

    pub fn get(&self, setting: Setting) -> bool {
        match setting {
            Setting::SwapControllers => self.swap_controllers,
            Setting::OneColour => self.one_colour,
            Setting::SwapTopAndBottomRow => self.swap_top_and_bottom_row,
            Setting::HalfNotes => self.half_notes,
            Setting::IgnoreChains => self.ignore_burst_sliders,
            Setting::IgnoreArcs => self.ignore_arc_sliders,
            Setting::LeftHanded => self.main_hand == ColorType::ColorB,
            Setting::DisableRumble => self.disable_rumble,
        }
    }

    /// Changes a setting, and the ones that depend on it
    pub fn set(&mut self, setting: Setting, value: bool) {
        match setting {
            Setting::SwapControllers => self.swap_controllers = value,
            Setting::OneColour => {
                self.one_colour = value || self.unicorn_mode;
                self.one_saber &= !value;
            }
            Setting::SwapTopAndBottomRow => {
                self.swap_top_and_bottom_row = value;
                // chains and arcs would not line up with the moved notes
                self.ignore_burst_sliders |= value;
                self.ignore_arc_sliders |= value;
            }
            Setting::HalfNotes => self.half_notes = value,
            Setting::IgnoreChains => {
                self.ignore_burst_sliders = value || self.swap_top_and_bottom_row;
            }
            Setting::IgnoreArcs => {
                self.ignore_arc_sliders = value || self.swap_top_and_bottom_row;
            }
            Setting::LeftHanded => {
                self.main_hand = if value {
                    ColorType::ColorB
                } else {
                    ColorType::ColorA
                };
            }
            Setting::DisableRumble => self.disable_rumble = value,
        }
    }

    /// Whether the settings make the game easier, or change the map
    pub fn disables_scores(&self) -> bool {
        self.unicorn_mode
            || self.one_saber
            || self.one_colour
            || self.swap_top_and_bottom_row
            || self.half_notes
            || self.ignore_burst_sliders
            || self.ignore_arc_sliders
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            darth_maul_one_hand: false,
            darth_maul_both_hands: false,
            unicorn_mode: false,
            swap_controllers: false,
            one_saber: false,
            one_colour: false,
            swap_top_and_bottom_row: false,
            half_notes: false,
            ignore_burst_sliders: false,
            ignore_arc_sliders: false,
            main_hand: ColorType::ColorA,
            disable_rumble: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_match_the_enums() {
        for (i, style) in PlayStyle::ALL.into_iter().enumerate() {
            assert_eq!(style as usize, i);
        }
        for (i, setting) in Setting::ALL.into_iter().enumerate() {
            assert_eq!(setting as usize, i);
        }
        assert_eq!(PlayStyle::from_index(5), None);
        assert_eq!(Setting::from_index(8), None);
    }

    #[test]
    fn one_play_style_at_a_time() {
        let mut config = Config::default();
        for style in PlayStyle::ALL {
            config.set_play_style(style);
            assert_eq!(config.play_style(), style);
        }
        config.set_play_style(PlayStyle::Default);
        assert!(!config.one_saber && !config.unicorn_mode);
    }

    #[test]
    fn every_setting_can_be_changed() {
        for setting in Setting::ALL {
            let mut config = Config::default();
            config.set(setting, true);
            assert!(config.get(setting), "{setting:?}");
            config.set(setting, false);
            assert!(!config.get(setting), "{setting:?}");
        }
    }

    #[test]
    fn one_colour_follows_the_play_style() {
        let mut config = Config::default();
        config.set_play_style(PlayStyle::Unicorn);
        config.set(Setting::OneColour, false);
        assert!(config.one_colour);

        config.set_play_style(PlayStyle::OneSaber);
        assert!(!config.one_colour);
        config.set(Setting::OneColour, true);
        assert_eq!(config.play_style(), PlayStyle::Default);
    }

    #[test]
    fn swapped_rows_need_no_chains_and_arcs() {
        let mut config = Config::default();
        config.set(Setting::SwapTopAndBottomRow, true);
        config.set(Setting::IgnoreChains, false);
        config.set(Setting::IgnoreArcs, false);
        assert!(config.ignore_burst_sliders && config.ignore_arc_sliders);
    }

    #[test]
    fn scores_come_back() {
        let mut config = Config::default();
        assert!(!config.disables_scores());
        config.set_play_style(PlayStyle::OneSaber);
        assert!(config.disables_scores());
        config.set_play_style(PlayStyle::DarthMaulOneHand);
        assert!(!config.disables_scores());
    }

    #[test]
    fn json_round_trip() {
        let mut config = Config::default();
        config.set(Setting::LeftHanded, true);
        let json = serde_json::to_string(&config).unwrap();
        let config: Config = serde_json::from_str(&json).unwrap();
        assert!(config.get(Setting::LeftHanded));
    }
}
