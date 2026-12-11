//! Configuration persistence in %APPDATA%/KeyForge/config.json.
//! Versioned schema for persistent user settings.

use std::fs;
use std::path::PathBuf;

use crate::backend_b::BackendMode;
use crate::device::DeviceFilter;
use crate::macro_engine::MacroConfig;
use crate::remap::{RemapRuleConfig, RemapTargetConfig};
use crate::socd::SocdMode;

const CONFIG_VERSION: u32 = 3;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeyBindingConfig {
    pub scancode: u16,
    pub is_extended: bool,
    pub name: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PairConfig {
    pub name: String,
    pub mode: SocdMode,
    #[serde(default)]
    pub neg: Option<KeyBindingConfig>,
    #[serde(default)]
    pub pos: Option<KeyBindingConfig>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ProfileConfig {
    pub id: String,
    pub name: String,
    pub process_names: Vec<String>,
    #[serde(default)]
    pub exe_path: Option<String>,
    pub enabled: bool,
    pub pairs: Vec<PairConfig>,
    pub fn_key: Option<KeyBindingConfig>,
    pub remaps: Vec<RemapRuleConfig>,
    pub fn_rules: Vec<RemapRuleConfig>,
}

impl ProfileConfig {
    pub fn default_profile() -> Self {
        Self {
            id: "default".to_string(),
            name: "Default (Global)".to_string(),
            process_names: vec![],
            exe_path: None,
            enabled: true,
            pairs: vec![
                PairConfig {
                    name: "A/D".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x1E,
                        is_extended: false,
                        name: "A".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x20,
                        is_extended: false,
                        name: "D".to_string(),
                    }),
                },
                PairConfig {
                    name: "W/S".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x11,
                        is_extended: false,
                        name: "W".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x1F,
                        is_extended: false,
                        name: "S".to_string(),
                    }),
                },
                PairConfig {
                    name: "Left/Right".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x4B,
                        is_extended: true,
                        name: "Left".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x4D,
                        is_extended: true,
                        name: "Right".to_string(),
                    }),
                },
                PairConfig {
                    name: "Up/Down".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x48,
                        is_extended: true,
                        name: "Up".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x50,
                        is_extended: true,
                        name: "Down".to_string(),
                    }),
                },
            ],
            fn_key: Some(KeyBindingConfig {
                scancode: 0x3A, // CapsLock
                is_extended: false,
                name: "CapsLock".to_string(),
            }),
            remaps: vec![],
            fn_rules: vec![
                RemapRuleConfig {
                    from_scancode: 0x11,
                    from_is_extended: false,
                    from_name: "W".to_string(),
                    to: RemapTargetConfig::Key {
                        scancode: 0x48,
                        is_extended: true,
                        name: "Up".to_string(),
                    },
                },
                RemapRuleConfig {
                    from_scancode: 0x1E,
                    from_is_extended: false,
                    from_name: "A".to_string(),
                    to: RemapTargetConfig::Key {
                        scancode: 0x4B,
                        is_extended: true,
                        name: "Left".to_string(),
                    },
                },
                RemapRuleConfig {
                    from_scancode: 0x1F,
                    from_is_extended: false,
                    from_name: "S".to_string(),
                    to: RemapTargetConfig::Key {
                        scancode: 0x50,
                        is_extended: true,
                        name: "Down".to_string(),
                    },
                },
                RemapRuleConfig {
                    from_scancode: 0x20,
                    from_is_extended: false,
                    from_name: "D".to_string(),
                    to: RemapTargetConfig::Key {
                        scancode: 0x4D,
                        is_extended: true,
                        name: "Right".to_string(),
                    },
                },
            ],
        }
    }

    pub fn cs2_profile() -> Self {
        Self {
            id: "cs2".to_string(),
            name: "Counter-Strike 2".to_string(),
            process_names: vec!["cs2.exe".to_string()],
            exe_path: None,
            enabled: true,
            pairs: vec![
                PairConfig {
                    name: "A/D".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x1E,
                        is_extended: false,
                        name: "A".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x20,
                        is_extended: false,
                        name: "D".to_string(),
                    }),
                },
                PairConfig {
                    name: "W/S".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x11,
                        is_extended: false,
                        name: "W".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x1F,
                        is_extended: false,
                        name: "S".to_string(),
                    }),
                },
            ],
            fn_key: None,
            remaps: vec![],
            fn_rules: vec![],
        }
    }

    pub fn valorant_profile() -> Self {
        Self {
            id: "valorant".to_string(),
            name: "Valorant".to_string(),
            process_names: vec!["VALORANT-Win64-Shipping.exe".to_string(), "valorant.exe".to_string()],
            exe_path: None,
            enabled: true,
            pairs: vec![
                PairConfig {
                    name: "A/D".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x1E,
                        is_extended: false,
                        name: "A".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x20,
                        is_extended: false,
                        name: "D".to_string(),
                    }),
                },
                PairConfig {
                    name: "W/S".to_string(),
                    mode: SocdMode::LastInputPriority,
                    neg: Some(KeyBindingConfig {
                        scancode: 0x11,
                        is_extended: false,
                        name: "W".to_string(),
                    }),
                    pos: Some(KeyBindingConfig {
                        scancode: 0x1F,
                        is_extended: false,
                        name: "S".to_string(),
                    }),
                },
            ],
            fn_key: None,
            remaps: vec![],
            fn_rules: vec![],
        }
    }
}

/// Resolves a key name or ID into hardware (scancode, is_extended, canonical_name).
pub fn resolve_key_name(name: &str) -> Option<(u16, bool, String)> {
    let trimmed = name.trim();
    let upper = trimmed.to_uppercase();

    // Letters
    let res = match upper.as_str() {
        "A" => (0x1E, false, "A"),
        "B" => (0x30, false, "B"),
        "C" => (0x2E, false, "C"),
        "D" => (0x20, false, "D"),
        "E" => (0x12, false, "E"),
        "F" => (0x21, false, "F"),
        "G" => (0x22, false, "G"),
        "H" => (0x23, false, "H"),
        "I" => (0x17, false, "I"),
        "J" => (0x24, false, "J"),
        "K" => (0x25, false, "K"),
        "L" => (0x26, false, "L"),
        "M" => (0x32, false, "M"),
        "N" => (0x31, false, "N"),
        "O" => (0x18, false, "O"),
        "P" => (0x19, false, "P"),
        "Q" => (0x10, false, "Q"),
        "R" => (0x13, false, "R"),
        "S" => (0x1F, false, "S"),
        "T" => (0x14, false, "T"),
        "U" => (0x16, false, "U"),
        "V" => (0x2F, false, "V"),
        "W" => (0x11, false, "W"),
        "X" => (0x2D, false, "X"),
        "Y" => (0x15, false, "Y"),
        "Z" => (0x2C, false, "Z"),
        // Numbers
        "1" => (0x02, false, "1"),
        "2" => (0x03, false, "2"),
        "3" => (0x04, false, "3"),
        "4" => (0x05, false, "4"),
        "5" => (0x06, false, "5"),
        "6" => (0x07, false, "6"),
        "7" => (0x08, false, "7"),
        "8" => (0x09, false, "8"),
        "9" => (0x0A, false, "9"),
        "0" => (0x0B, false, "0"),
        "-" => (0x0C, false, "-"),
        "=" => (0x0D, false, "="),
        "`" => (0x29, false, "`"),
        "[" => (0x1A, false, "["),
        "]" => (0x1B, false, "]"),
        "\\" => (0x2B, false, "\\"),
        ";" => (0x27, false, ";"),
        "'" => (0x28, false, "'"),
        "," => (0x33, false, ","),
        "." => (0x34, false, "."),
        "/" => (0x35, false, "/"),
        // Navigation & Arrows
        "UP" | "UP ARROW" | "↑" => (0x48, true, "Up"),
        "DOWN" | "DOWN ARROW" | "↓" => (0x50, true, "Down"),
        "LEFT" | "LEFT ARROW" | "←" => (0x4B, true, "Left"),
        "RIGHT" | "RIGHT ARROW" | "→" => (0x4D, true, "Right"),
        "SPACE" => (0x39, false, "Space"),
        "TAB" => (0x0F, false, "Tab"),
        "CAPS" | "CAPSLOCK" => (0x3A, false, "CapsLock"),
        "ENTER" => (0x1C, false, "Enter"),
        "BKSP" | "BACKSPACE" => (0x0E, false, "Backspace"),
        "ESC" | "ESCAPE" => (0x01, false, "Escape"),
        "LSHIFT" | "SHIFT" => (0x2A, false, "L Shift"),
        "RSHIFT" => (0x36, false, "R Shift"),
        "LCTRL" | "CTRL" => (0x1D, false, "L Ctrl"),
        "RCTRL" => (0x1D, true, "R Ctrl"),
        "LALT" | "ALT" => (0x38, false, "L Alt"),
        "RALT" => (0x38, true, "R Alt"),
        "FN" => (0x3A, false, "Fn Key"),
        "WIN" | "WINDOWS" => (0x5B, true, "Windows"),
        "MENU" => (0x5D, true, "Menu"),
        "INS" | "INSERT" => (0x52, true, "Insert"),
        "DEL" | "DELETE" => (0x53, true, "Delete"),
        "HOME" => (0x47, true, "Home"),
        "END" => (0x4F, true, "End"),
        "PGUP" | "PAGEUP" => (0x49, true, "PageUp"),
        "PGDN" | "PAGEDOWN" => (0x51, true, "PageDown"),
        "PRTSC" | "PRT" | "PRINTSCREEN" => (0x37, true, "PrintScreen"),
        "SCRLK" | "SCR" | "SCROLLLOCK" => (0x46, false, "ScrollLock"),
        "PAUSE" | "PSE" => (0x45, false, "Pause"),
        // Function keys
        "F1" => (0x3B, false, "F1"),
        "F2" => (0x3C, false, "F2"),
        "F3" => (0x3D, false, "F3"),
        "F4" => (0x3E, false, "F4"),
        "F5" => (0x3F, false, "F5"),
        "F6" => (0x40, false, "F6"),
        "F7" => (0x41, false, "F7"),
        "F8" => (0x42, false, "F8"),
        "F9" => (0x43, false, "F9"),
        "F10" => (0x44, false, "F10"),
        "F11" => (0x57, false, "F11"),
        "F12" => (0x58, false, "F12"),
        // Numpad
        "NLK" | "NUMLOCK" | "NUM LOCK" => (0x45, false, "NumLock"),
        "N/" | "NUM /" | "NUM/" | "NUMPAD /" | "NUMPAD/" | "NUMPAD DIVIDE" | "NUMPADDIVIDE" | "NUM DIVIDE" => (0x35, true, "Num /"),
        "N*" | "NUM *" | "NUM*" | "NUMPAD *" | "NUMPAD*" | "NUMPAD MULTIPLY" | "NUMPADMULTIPLY" | "NUM MULTIPLY" => (0x37, false, "Num *"),
        "N-" | "NUM -" | "NUM-" | "NUMPAD -" | "NUMPAD-" | "NUMPAD SUBTRACT" | "NUMPADSUBTRACT" | "NUM SUBTRACT" => (0x4A, false, "Num -"),
        "N+" | "NUM +" | "NUM+" | "NUMPAD +" | "NUMPAD+" | "NUMPAD ADD" | "NUMPADADD" | "NUM ADD" => (0x4E, false, "Num +"),
        "NENTER" | "NUM ENTER" | "NUMENTER" | "NUMPAD ENTER" | "NUMPADENTER" => (0x1C, true, "Num Enter"),
        "N0" | "NUM 0" | "NUM0" | "NUMPAD 0" | "NUMPAD0" => (0x52, false, "Num 0"),
        "N1" | "NUM 1" | "NUM1" | "NUMPAD 1" | "NUMPAD1" => (0x4F, false, "Num 1"),
        "N2" | "NUM 2" | "NUM2" | "NUMPAD 2" | "NUMPAD2" => (0x50, false, "Num 2"),
        "N3" | "NUM 3" | "NUM3" | "NUMPAD 3" | "NUMPAD3" => (0x51, false, "Num 3"),
        "N4" | "NUM 4" | "NUM4" | "NUMPAD 4" | "NUMPAD4" => (0x4B, false, "Num 4"),
        "N5" | "NUM 5" | "NUM5" | "NUMPAD 5" | "NUMPAD5" => (0x4C, false, "Num 5"),
        "N6" | "NUM 6" | "NUM6" | "NUMPAD 6" | "NUMPAD6" => (0x4D, false, "Num 6"),
        "N7" | "NUM 7" | "NUM7" | "NUMPAD 7" | "NUMPAD7" => (0x47, false, "Num 7"),
        "N8" | "NUM 8" | "NUM8" | "NUMPAD 8" | "NUMPAD8" => (0x48, false, "Num 8"),
        "N9" | "NUM 9" | "NUM9" | "NUMPAD 9" | "NUMPAD9" => (0x49, false, "Num 9"),
        "N." | "NUM ." | "NUM." | "NUMPAD ." | "NUMPAD." | "NUMPAD DECIMAL" | "NUMPADDECIMAL" => (0x53, false, "Num ."),
        // Mouse Buttons (for macro trigger & action)
        "MOUSE 4" | "MOUSE4" | "M4" | "XBUTTON1" => (0xF001, false, "Mouse 4"),
        "MOUSE 5" | "MOUSE5" | "M5" | "XBUTTON2" => (0xF002, false, "Mouse 5"),
        "MIDDLE CLICK" | "MIDDLECLICK" | "MOUSE 3" | "MOUSE3" | "M3" | "MBUTTON" => (0xF003, false, "Middle Click"),
        "RIGHT CLICK" | "RIGHTCLICK" | "MOUSE 2" | "MOUSE2" | "M2" | "RBUTTON" => (0xF004, false, "Right Click"),
        "LEFT CLICK" | "LEFTCLICK" | "MOUSE 1" | "MOUSE1" | "M1" | "LBUTTON" => (0xF005, false, "Left Click"),
        _ => return None,
    };
    Some((res.0, res.1, res.2.to_string()))
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AppConfig {
    pub version: u32,
    pub enabled: bool,
    pub filter: DeviceFilter,
    pub disclaimer_accepted: bool,
    pub auto_profile_switch: bool,
    pub active_profile_id: String,
    pub backend_mode: BackendMode,
    pub profiles: Vec<ProfileConfig>,
    pub macros: Vec<MacroConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            enabled: true,
            filter: DeviceFilter::All,
            disclaimer_accepted: false,
            auto_profile_switch: true,
            active_profile_id: "default".to_string(),
            backend_mode: BackendMode::Auto,
            profiles: vec![
                ProfileConfig::default_profile(),
                ProfileConfig::cs2_profile(),
                ProfileConfig::valorant_profile(),
            ],
            macros: vec![
                MacroConfig::quick_reload(KeyBindingConfig {
                    scancode: 0x3F, // F5
                    is_extended: false,
                    name: "F5".to_string(),
                }),
            ],
        }
    }
}

impl AppConfig {
    pub fn get_active_profile(&self) -> &ProfileConfig {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .unwrap_or(&self.profiles[0])
    }

    pub fn get_active_profile_mut(&mut self) -> &mut ProfileConfig {
        let active_id = self.active_profile_id.clone();
        if let Some(pos) = self.profiles.iter().position(|p| p.id == active_id) {
            &mut self.profiles[pos]
        } else {
            &mut self.profiles[0]
        }
    }

    pub fn find_profile_by_process(&self, proc_name: &str) -> Option<&ProfileConfig> {
        let lower = proc_name.to_lowercase();
        self.profiles.iter().find(|p| {
            p.process_names.iter().any(|pn| {
                let pn_clean = pn.trim().to_lowercase();
                if pn_clean.is_empty() {
                    return false;
                }
                let pn_file = pn_clean
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or(&pn_clean);

                pn_file == lower
                    || format!("{pn_file}.exe") == lower
                    || pn_file.trim_end_matches(".exe") == lower.trim_end_matches(".exe")
            })
        })
    }
}


pub fn get_config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let arvane_dir = PathBuf::from(&appdata).join("Arvane");
        let arvane_path = arvane_dir.join("config.json");
        let legacy_path = PathBuf::from(&appdata).join("KeyForge").join("config.json");
        if !arvane_path.exists() && legacy_path.exists() {
            let _ = fs::create_dir_all(&arvane_dir);
            let _ = fs::copy(&legacy_path, &arvane_path);
        }
        arvane_path
    } else {
        PathBuf::from("config.json")
    }
}

pub fn load_config() -> AppConfig {
    let path = get_config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&content) {
            if cfg.profiles.is_empty() {
                cfg.profiles = vec![
                    ProfileConfig::default_profile(),
                    ProfileConfig::cs2_profile(),
                    ProfileConfig::valorant_profile(),
                ];
            }
            return cfg;
        }
    }
    AppConfig::default()
}


pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = get_config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write config file: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auto_detect_matches_game_process_case_insensitive() {
        let cfg = AppConfig::default();
        let matched_cs2 = cfg.find_profile_by_process("cs2.exe");
        assert!(matched_cs2.is_some());
        assert_eq!(matched_cs2.unwrap().id, "cs2");

        let matched_cs2_upper = cfg.find_profile_by_process("CS2.EXE");
        assert!(matched_cs2_upper.is_some());
        assert_eq!(matched_cs2_upper.unwrap().id, "cs2");

        let matched_val = cfg.find_profile_by_process("VALORANT.exe");
        assert!(matched_val.is_some());
        assert_eq!(matched_val.unwrap().id, "valorant");

        let unknown = cfg.find_profile_by_process("notepad.exe");
        assert!(unknown.is_none());
    }

    #[test]
    fn test_auto_detect_matches_game_with_full_path_or_no_ext() {
        let mut cfg = AppConfig::default();
        cfg.profiles.push(ProfileConfig {
            id: "apex".to_string(),
            name: "Apex Legends".to_string(),
            process_names: vec!["D:\\Games\\Steam\\steamapps\\common\\Apex Legends\\r5apex.exe".to_string()],
            exe_path: Some("D:\\Games\\Steam\\steamapps\\common\\Apex Legends\\r5apex.exe".to_string()),
            enabled: true,
            pairs: vec![],
            fn_key: None,
            remaps: vec![],
            fn_rules: vec![],
        });

        // Matches bare foreground name "r5apex.exe"
        let matched = cfg.find_profile_by_process("r5apex.exe");
        assert!(matched.is_some());
        assert_eq!(matched.unwrap().id, "apex");

        // Matches uppercase "R5APEX.EXE"
        let matched_up = cfg.find_profile_by_process("R5APEX.EXE");
        assert!(matched_up.is_some());
        assert_eq!(matched_up.unwrap().id, "apex");
    }

    #[test]
    fn test_auto_profile_switch_is_enabled_by_default() {
        let cfg = AppConfig::default();
        assert!(cfg.auto_profile_switch);
    }

    #[test]
    fn test_resolve_numpad_keys_distinguishes_from_arrow_and_digits() {
        // Numpad 4 vs Left Arrow vs Digit 4
        let num4 = resolve_key_name("Num 4").expect("Num 4 should resolve");
        assert_eq!(num4, (0x4B, false, "Num 4".to_string()));

        let num4_alias = resolve_key_name("Numpad 4").expect("Numpad 4 should resolve");
        assert_eq!(num4_alias, (0x4B, false, "Num 4".to_string()));

        let num4_n4 = resolve_key_name("N4").expect("N4 should resolve");
        assert_eq!(num4_n4, (0x4B, false, "Num 4".to_string()));

        let left = resolve_key_name("Left").expect("Left should resolve");
        assert_eq!(left, (0x4B, true, "Left".to_string()));

        let digit4 = resolve_key_name("4").expect("4 should resolve");
        assert_eq!(digit4, (0x05, false, "4".to_string()));

        // Numpad 0-9
        assert_eq!(resolve_key_name("Num 0").unwrap(), (0x52, false, "Num 0".to_string()));
        assert_eq!(resolve_key_name("Num 1").unwrap(), (0x4F, false, "Num 1".to_string()));
        assert_eq!(resolve_key_name("Num 2").unwrap(), (0x50, false, "Num 2".to_string()));
        assert_eq!(resolve_key_name("Num 3").unwrap(), (0x51, false, "Num 3".to_string()));
        assert_eq!(resolve_key_name("Num 5").unwrap(), (0x4C, false, "Num 5".to_string()));
        assert_eq!(resolve_key_name("Num 6").unwrap(), (0x4D, false, "Num 6".to_string()));
        assert_eq!(resolve_key_name("Num 7").unwrap(), (0x47, false, "Num 7".to_string()));
        assert_eq!(resolve_key_name("Num 8").unwrap(), (0x48, false, "Num 8".to_string()));
        assert_eq!(resolve_key_name("Num 9").unwrap(), (0x49, false, "Num 9".to_string()));
        assert_eq!(resolve_key_name("Num Enter").unwrap(), (0x1C, true, "Num Enter".to_string()));
        assert_eq!(resolve_key_name("Num +").unwrap(), (0x4E, false, "Num +".to_string()));
        assert_eq!(resolve_key_name("Num -").unwrap(), (0x4A, false, "Num -".to_string()));
        assert_eq!(resolve_key_name("Num *").unwrap(), (0x37, false, "Num *".to_string()));
        assert_eq!(resolve_key_name("Num /").unwrap(), (0x35, true, "Num /".to_string()));
        assert_eq!(resolve_key_name("Num .").unwrap(), (0x53, false, "Num .".to_string()));
    }
}

