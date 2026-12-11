//! Command handlers and business logic.
//! Bridges UI frontend requests with the background SOCD engine and device enumeration.

use crate::config::{load_config, save_config, AppConfig, KeyBindingConfig, PairConfig, ProfileConfig};
use crate::device::{detect_interactive, enumerate_keyboards, DeviceFilter, DeviceInfo};
use crate::remap::RemapRuleConfig;
use crate::socd::{LatencyStatsDto, SocdMode, SocdPairDto};

pub fn get_devices() -> Result<Vec<DeviceInfo>, String> {
    enumerate_keyboards()
}

pub fn detect_device() -> Result<Option<DeviceInfo>, String> {
    detect_interactive()
}

pub fn cancel_detect() -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};
        if let Ok(hwnd) = FindWindowW(
            windows::core::w!("ArvaneDetectWndClass"),
            windows::core::w!("ArvaneDetectWindow"),
        ) {
            if !hwnd.is_invalid() {
                let _ = PostMessageW(
                    Some(hwnd),
                    WM_CLOSE,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );
            }
        }
    }
    Ok(())
}

pub fn get_config() -> AppConfig {
    load_config()
}

pub fn get_profiles() -> Vec<ProfileConfig> {
    crate::win::get_profiles()
}

pub fn get_active_profile() -> ProfileConfig {
    let cfg = load_config();
    cfg.get_active_profile().clone()
}

pub fn switch_profile(profile_id: String) -> Result<ProfileConfig, String> {
    if crate::win::switch_to_profile(&profile_id) {
        let cfg = load_config();
        Ok(cfg.get_active_profile().clone())
    } else {
        Err(format!("Profile '{profile_id}' not found"))
    }
}

pub fn save_profile(profile: ProfileConfig) -> Result<(), String> {
    crate::win::save_profile(profile)
}

pub fn create_profile(name: String, process_names: Vec<String>) -> Result<ProfileConfig, String> {
    let id = name.to_lowercase().replace(' ', "_");
    let mut new_prof = ProfileConfig::default_profile();
    new_prof.id = id;
    new_prof.name = name;
    new_prof.process_names = process_names;
    crate::win::save_profile(new_prof.clone())?;
    Ok(new_prof)
}

pub fn delete_profile(profile_id: String) -> Result<(), String> {
    crate::win::delete_profile(&profile_id)
}

pub fn set_auto_profile_switch(enabled: bool) -> Result<(), String> {
    crate::win::set_auto_profile_switch(enabled);
    Ok(())
}

pub fn get_pairs() -> Vec<SocdPairDto> {
    crate::win::get_engine_pairs()
}

pub fn update_pair_mode(pair_name: String, mode: SocdMode, profile_id: Option<String>) -> Result<(), String> {
    let mut cfg = load_config();
    let target_prof = if let Some(ref id) = profile_id {
        if let Some(pos) = cfg.profiles.iter().position(|p| p.id == *id) {
            &mut cfg.profiles[pos]
        } else {
            cfg.get_active_profile_mut()
        }
    } else {
        cfg.get_active_profile_mut()
    };

    if let Some(pair) = target_prof.pairs.iter_mut().find(|p| p.name == pair_name) {
        pair.mode = mode;
    } else {
        let parts: Vec<&str> = pair_name.split('/').collect();
        let (neg, pos) = if parts.len() == 2 {
            let neg_k = crate::config::resolve_key_name(parts[0]).map(|(sc, ext, nm)| KeyBindingConfig {
                scancode: sc,
                is_extended: ext,
                name: nm,
            });
            let pos_k = crate::config::resolve_key_name(parts[1]).map(|(sc, ext, nm)| KeyBindingConfig {
                scancode: sc,
                is_extended: ext,
                name: nm,
            });
            (neg_k, pos_k)
        } else {
            (None, None)
        };

        target_prof.pairs.push(PairConfig {
            name: pair_name,
            mode,
            neg,
            pos,
        });
    }
    let updated = target_prof.clone();
    crate::win::save_profile(updated)
}

pub fn set_fn_key(profile_id: String, fn_key: Option<KeyBindingConfig>) -> Result<(), String> {
    let mut cfg = load_config();
    if let Some(p) = cfg.profiles.iter_mut().find(|p| p.id == profile_id) {
        p.fn_key = fn_key;
        let updated = p.clone();
        crate::win::save_profile(updated)
    } else {
        Err("Profile not found".to_string())
    }
}

pub fn add_remap(profile_id: String, is_fn_layer: bool, rule: RemapRuleConfig) -> Result<(), String> {
    let mut cfg = load_config();
    if let Some(p) = cfg.profiles.iter_mut().find(|p| p.id == profile_id) {
        let list = if is_fn_layer { &mut p.fn_rules } else { &mut p.remaps };
        list.retain(|r| !(r.from_scancode == rule.from_scancode && r.from_is_extended == rule.from_is_extended));
        list.push(rule);
        let updated = p.clone();
        crate::win::save_profile(updated)
    } else {
        Err("Profile not found".to_string())
    }
}

pub fn remove_remap(profile_id: String, is_fn_layer: bool, from_scancode: u16, from_is_extended: bool) -> Result<(), String> {
    let mut cfg = load_config();
    if let Some(p) = cfg.profiles.iter_mut().find(|p| p.id == profile_id) {
        let list = if is_fn_layer { &mut p.fn_rules } else { &mut p.remaps };
        list.retain(|r| !(r.from_scancode == from_scancode && r.from_is_extended == from_is_extended));
        let updated = p.clone();
        crate::win::save_profile(updated)
    } else {
        Err("Profile not found".to_string())
    }
}

pub fn update_filter(filter: DeviceFilter) -> Result<(), String> {
    crate::win::set_active_filter(filter.clone());
    let mut cfg = load_config();
    cfg.filter = filter;
    save_config(&cfg)
}

pub fn toggle_engine() -> bool {
    let new_state = crate::win::toggle_engine_enabled();
    let mut cfg = load_config();
    cfg.enabled = new_state;
    let _ = save_config(&cfg);
    new_state
}

pub fn get_latency_stats() -> LatencyStatsDto {
    crate::win::get_stats()
}

pub fn accept_disclaimer() -> Result<(), String> {
    let mut cfg = load_config();
    cfg.disclaimer_accepted = true;
    save_config(&cfg)
}

pub fn get_driver_status() -> crate::backend_b::DriverStatusDto {
    let cfg = load_config();
    crate::backend_b::check_driver_status(cfg.backend_mode)
}

pub fn set_backend_mode(mode: crate::backend_b::BackendMode) -> Result<crate::backend_b::DriverStatusDto, String> {
    let mut cfg = load_config();
    cfg.backend_mode = mode;
    save_config(&cfg)?;
    Ok(crate::backend_b::check_driver_status(mode))
}

pub fn get_macros() -> Vec<crate::macro_engine::MacroConfig> {
    load_config().macros
}

pub fn save_macro(macro_cfg: crate::macro_engine::MacroConfig) -> Result<(), String> {
    let mut cfg = load_config();
    if let Some(idx) = cfg.macros.iter().position(|m| m.id == macro_cfg.id) {
        cfg.macros[idx] = macro_cfg;
    } else {
        cfg.macros.push(macro_cfg);
    }
    save_config(&cfg)?;
    #[cfg(windows)]
    crate::win::sync_macros(&cfg.macros);
    Ok(())
}

pub fn delete_macro(macro_id: String) -> Result<(), String> {
    let mut cfg = load_config();
    cfg.macros.retain(|m| m.id != macro_id);
    save_config(&cfg)?;
    #[cfg(windows)]
    crate::win::sync_macros(&cfg.macros);
    Ok(())
}

pub fn execute_macro(macro_id: String) -> Result<(), String> {
    let cfg = load_config();
    let macro_item = cfg.macros.into_iter().find(|m| m.id == macro_id)
        .ok_or_else(|| format!("Macro '{macro_id}' not found"))?;

    crate::win::play_macro_async(macro_item);
    Ok(())
}

pub fn abort_running_macro() {
    crate::win::abort_macro();
}

pub fn get_active_process() -> Option<String> {
    #[cfg(windows)]
    {
        crate::win::get_active_foreground_process()
    }
    #[cfg(not(windows))]
    None
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SelectedExeDto {
    pub file_path: String,
    pub file_name: String,
}

pub fn pick_executable_file() -> Result<Option<SelectedExeDto>, String> {
    let file = rfd::FileDialog::new()
        .set_title("Pilih File Game / Executable (.exe)")
        .add_filter("Game Executable (*.exe)", &["exe"])
        .pick_file();

    if let Some(path) = file {
        let file_path = path.to_string_lossy().to_string();
        let file_name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| file_path.clone());
        Ok(Some(SelectedExeDto {
            file_path,
            file_name,
        }))
    } else {
        Ok(None)
    }
}
