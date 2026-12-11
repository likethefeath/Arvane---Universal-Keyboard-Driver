#![windows_subsystem = "windows"]

// Arvane v0.1.0 — Desktop Application (Native Slint UI)
use std::env;

#[cfg(windows)]
use arvane as keyforge;
#[cfg(windows)]
use arvane::device::{detect_interactive, enumerate_keyboards, DeviceFilter};

#[cfg(windows)]
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
#[cfg(windows)]
use windows::Win32::System::Threading::CreateMutexW;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE,
};

#[cfg(windows)]
static SINGLE_INSTANCE_HANDLE: std::sync::atomic::AtomicIsize =
    std::sync::atomic::AtomicIsize::new(0);

// Include Slint generated modules
slint::include_modules!();

fn print_help() {
    println!("Arvane — Universal Keyboard Software Driver (Slint Native)");
    println!();
    println!("PENGGUNAAN:");
    println!("  arvane [OPSI]");
    println!();
    println!("OPSI:");
    println!("  (tanpa argumen)      Buka UI desktop interaktif (Slint)");
    println!("  --ui                 Buka UI desktop interaktif (Slint)");
    println!("  --cli                Jalankan engine di terminal tanpa UI (Headless)");
    println!("  -l, --devices        Daftar semua keyboard terdeteksi (nama, VID/PID, built-in vs USB)");
    println!("  -d, --detect         Mode deteksi interaktif: tekan tombol untuk identifikasi device");
    println!("  --device <TARGET>    Filter keyboard yang di-override oleh SOCD:");
    println!("                         all               : Semua keyboard (default)");
    println!("                         builtin           : Hanya keyboard bawaan laptop");
    println!("                         external          : Hanya keyboard USB / Bluetooth external");
    println!("                         <INDEX>           : Berdasarkan nomor index dari --devices (misal: 1, 2)");
    println!("                         <VID:PID>         : Berdasarkan VID:PID (misal: 1D57:FA60)");
    println!("                         0x<HANDLE>        : Berdasarkan handle perangkat (misal: 0x10043)");
    println!("  -h, --help           Tampilkan bantuan ini");
}

fn main() {
    #[cfg(not(windows))]
    {
        eprintln!("Arvane hanya berjalan di Windows.");
        std::process::exit(1);
    }

    #[cfg(windows)]
    {
        let args: Vec<String> = env::args().collect();
        let is_cli = args.len() > 1 && args[1] != "--ui";

        #[cfg(windows)]
        unsafe {
            windows::core::link!("shell32.dll" "system" fn SetCurrentProcessExplicitAppUserModelID(AppID: windows::core::PCWSTR) -> windows::core::HRESULT);
            let _ = SetCurrentProcessExplicitAppUserModelID(windows::core::w!("Arvane.Keyboard.Driver.App.2026"));
        }

        if is_cli {
            unsafe {
                let _ = AttachConsole(ATTACH_PARENT_PROCESS);
            }
        } else {
            // UI launch mode: enforce single-instance
            let mutex_name = windows::core::w!("Arvane_SingleInstance_Mutex_2026");
            let h_mutex = unsafe { CreateMutexW(None, true, mutex_name) };
            let is_mutex_held = match &h_mutex {
                Ok(h) => {
                    let already_exists = unsafe { GetLastError() == ERROR_ALREADY_EXISTS };
                    if !already_exists {
                        SINGLE_INSTANCE_HANDLE.store(h.0 as isize, std::sync::atomic::Ordering::Relaxed);
                    }
                    already_exists
                }
                Err(_) => false,
            };

            if is_mutex_held {
                let existing_hwnd = unsafe {
                    FindWindowW(
                        windows::core::w!("KeyForgeRawInputClass"),
                        windows::core::w!("KeyForgeRawInputWindow"),
                    )
                };

                if let Ok(hwnd) = existing_hwnd {
                    if !hwnd.is_invalid() {
                        unsafe {
                            let _ = PostMessageW(
                                Some(hwnd),
                                keyforge::win::WM_KEYFORGE_SHOW,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                }

                // Also find and restore the window
                if let Ok(hwnd) = unsafe {
                    FindWindowW(
                        None,
                        windows::core::w!("Arvane — Universal Keyboard Software Driver (Native Slint)"),
                    )
                } {
                    if !hwnd.is_invalid() {
                        unsafe {
                            let _ = ShowWindow(hwnd, SW_RESTORE);
                            let _ = SetForegroundWindow(hwnd);
                        }
                    }
                }

                return;
            }
        }

        if args.len() > 1 {
            match args[1].as_str() {
                "-h" | "--help" => {
                    print_help();
                    return;
                }
                "-l" | "--devices" => {
                    match enumerate_keyboards() {
                        Ok(devices) => {
                            println!("================================================================");
                            println!(" Daftar Keyboard Terdeteksi (Raw Input)");
                            println!("================================================================");
                            if devices.is_empty() {
                                println!(" Tidak ada keyboard yang terdeteksi.");
                            } else {
                                for (i, dev) in devices.iter().enumerate() {
                                    println!(" [{}] {}", i + 1, dev);
                                    println!("     Path: {}", dev.path);
                                }
                            }
                            println!("================================================================");
                        }
                        Err(e) => {
                            eprintln!("Gagal membaca daftar keyboard: {e}");
                            std::process::exit(1);
                        }
                    }
                    return;
                }
                "-d" | "--detect" => {
                    match detect_interactive() {
                        Ok(Some(dev)) => {
                            println!();
                            println!(">> Perangkat Berhasil Dideteksi!");
                            println!("   Info   : {dev}");
                            println!("   Handle : 0x{:X}", dev.handle);
                            if let (Some(v), Some(p)) = (dev.vid, dev.pid) {
                                println!("   VID:PID: {v:04X}:{p:04X}");
                            }
                            println!("   Path   : {}", dev.path);
                        }
                        Ok(None) => {
                            println!("Tidak ada perangkat yang terdeteksi (dibatalkan).");
                        }
                        Err(e) => {
                            eprintln!("Gagal mendeteksi keyboard: {e}");
                            std::process::exit(1);
                        }
                    }
                    return;
                }
                "--device" => {
                    if args.len() < 3 {
                        eprintln!("Error: argumen --device membutuhkan parameter target.");
                        print_help();
                        std::process::exit(1);
                    }
                    let target_str = &args[2];
                    let filter = parse_filter(target_str);
                    if let Err(err) = keyforge::run_with_filter(filter) {
                        eprintln!("Arvane berhenti dengan error: {err}");
                        std::process::exit(1);
                    }
                    return;
                }
                "--cli" => {
                    if let Err(err) = keyforge::run_with_filter(DeviceFilter::All) {
                        eprintln!("Arvane berhenti dengan error: {err}");
                        std::process::exit(1);
                    }
                    return;
                }
                "--ui" => {
                    run_slint_app();
                    return;
                }
                other => {
                    eprintln!("Opsi tidak dikenal: {other}");
                    print_help();
                    std::process::exit(1);
                }
            }
        }

        // Default: Run Slint Native Desktop UI
        run_slint_app();
    }
}

#[cfg(windows)]
fn run_slint_app() {
    let initial_config = keyforge::config::load_config();
    keyforge::win::start_background_engine(initial_config.filter.clone());

    let app = AppWindow::new().expect("Gagal menginisialisasi Slint AppWindow");
    let app_weak = app.as_weak();

    // 1. Single-instance wakeup listener: unhide & focus window
    let app_weak_for_show = app_weak.clone();
    keyforge::win::set_show_window_listener(move || {
        let app_weak = app_weak_for_show.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = app_weak.upgrade() {
                let _ = app.show();
            }
        });
    });

    // 2. Stream real-time key events from engine to Slint UI for Live Test
    let app_weak_for_events = app_weak.clone();
    keyforge::win::set_event_emitter(move |dto| {
        let app_weak = app_weak_for_events.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = app_weak.upgrade() {
                match dto.scancode {
                    0x1E => { // 'A'
                        app.set_phys_a(dto.is_physical_down);
                        app.set_clean_a(dto.is_cleaned_down);
                    }
                    0x20 => { // 'D'
                        app.set_phys_d(dto.is_physical_down);
                        app.set_clean_d(dto.is_cleaned_down);
                    }
                    0x11 => { // 'W'
                        app.set_phys_w(dto.is_physical_down);
                        app.set_clean_w(dto.is_cleaned_down);
                    }
                    0x1F => { // 'S'
                        app.set_phys_s(dto.is_physical_down);
                        app.set_clean_s(dto.is_cleaned_down);
                    }
                    _ => {}
                }
            }
        });
    });

    // 3. Profile switch listener
    let app_weak_for_profile = app_weak.clone();
    keyforge::win::set_profile_switch_listener(move |profile_id| {
        let app_weak = app_weak_for_profile.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = app_weak.upgrade() {
                let cfg = keyforge::config::load_config();
                if let Some(p) = cfg.profiles.iter().find(|p| p.id == profile_id) {
                    app.set_active_profile_name(p.name.clone().into());
                }
            }
        });
    });

    // 4. Set initial UI state from config
    app.set_engine_enabled(initial_config.enabled);
    app.set_active_profile_name(initial_config.get_active_profile().name.clone().into());
    app.set_auto_profile_switch(initial_config.auto_profile_switch);

    // Initial pair modes
    for pair in &initial_config.get_active_profile().pairs {
        let mode_str = format!("{:?}", pair.mode);
        if pair.name.contains('A') && pair.name.contains('D') {
            app.set_ad_mode(mode_str.into());
        } else if pair.name.contains('W') && pair.name.contains('S') {
            app.set_ws_mode(mode_str.into());
        } else if pair.name.contains("Left") && pair.name.contains("Right") {
            app.set_arrow_lr_mode(mode_str.into());
        }
    }

    // 5. Connect UI Callbacks
    let app_weak_for_toggle = app_weak.clone();
    app.on_toggle_engine(move || {
        let new_state = keyforge::commands::toggle_engine();
        if let Some(app) = app_weak_for_toggle.upgrade() {
            app.set_engine_enabled(new_state);
        }
    });

    app.on_set_pair_mode(move |pair_name, mode_str| {
        let mode = match mode_str.as_str() {
            "Neutral" => keyforge::socd::SocdMode::Neutral,
            "FirstInputPriority" => keyforge::socd::SocdMode::FirstInputPriority,
            "AbsolutePriority" => keyforge::socd::SocdMode::AbsolutePriority,
            _ => keyforge::socd::SocdMode::LastInputPriority,
        };
        let _ = keyforge::commands::update_pair_mode(pair_name.to_string(), mode, None);
    });

    let app_weak_for_prof_switch = app_weak.clone();
    app.on_switch_profile(move |profile_id| {
        if let Ok(prof) = keyforge::commands::switch_profile(profile_id.to_string()) {
            if let Some(app) = app_weak_for_prof_switch.upgrade() {
                app.set_active_profile_name(prof.name.into());
            }
        }
    });

    let app_weak_for_filter = app_weak.clone();
    app.on_set_device_filter(move |filter_str| {
        let filter = match filter_str.as_str() {
            "builtin" => {
                if let Some(app) = app_weak_for_filter.upgrade() {
                    app.set_active_device_text("Built-in Laptop Only".into());
                }
                keyforge::device::DeviceFilter::BuiltinOnly
            }
            "external" => {
                if let Some(app) = app_weak_for_filter.upgrade() {
                    app.set_active_device_text("External Keyboards Only".into());
                }
                keyforge::device::DeviceFilter::ExternalOnly
            }
            _ => {
                if let Some(app) = app_weak_for_filter.upgrade() {
                    app.set_active_device_text("All Keyboards (Global)".into());
                }
                keyforge::device::DeviceFilter::All
            }
        };
        let _ = keyforge::commands::update_filter(filter);
    });

    let app_weak_for_detect = app_weak.clone();
    app.on_trigger_detect_device(move || {
        let app_weak = app_weak_for_detect.clone();
        std::thread::spawn(move || {
            let _ = slint::invoke_from_event_loop({
                let app_weak = app_weak.clone();
                move || {
                    if let Some(app) = app_weak.upgrade() {
                        app.set_detect_status_text("Sedang mendeteksi... Silakan tekan tombol di keyboard target.".into());
                    }
                }
            });

            match keyforge::commands::detect_device() {
                Ok(Some(dev)) => {
                    let msg = format!("Terdeteksi: {} (0x{:X})", dev.name, dev.handle);
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(app) = app_weak.upgrade() {
                            app.set_detect_status_text(msg.into());
                            app.set_active_device_text(format!("Device: {}", dev.name).into());
                        }
                    });
                    let _ = keyforge::commands::update_filter(DeviceFilter::ByHandle(dev.handle));
                }
                Ok(None) => {
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(app) = app_weak.upgrade() {
                            app.set_detect_status_text("Deteksi dibatalkan / waktu habis.".into());
                        }
                    });
                }
                Err(e) => {
                    let msg = format!("Error: {e}");
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(app) = app_weak.upgrade() {
                            app.set_detect_status_text(msg.into());
                        }
                    });
                }
            }
        });
    });

    app.on_toggle_auto_profile(move |enabled| {
        let _ = keyforge::commands::set_auto_profile_switch(enabled);
    });

    // 6. Periodic Timer for Latency stats update (every 500ms)
    let app_weak_for_timer = app_weak.clone();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
        if let Some(app) = app_weak_for_timer.upgrade() {
            let stats = keyforge::commands::get_latency_stats();
            let txt = format!("{:.2} ms (p99: {:.2} ms)", stats.avg_latency_us as f64 / 1000.0, stats.p99_latency_us as f64 / 1000.0);
            app.set_latency_text(txt.into());
        }
    });

    app.run().expect("Slint event loop error");
}

#[cfg(windows)]
fn parse_filter(s: &str) -> DeviceFilter {
    match s.to_ascii_lowercase().as_str() {
        "all" => DeviceFilter::All,
        "builtin" => DeviceFilter::BuiltinOnly,
        "external" => DeviceFilter::ExternalOnly,
        other => {
            if let Ok(idx) = other.parse::<usize>() {
                if let Ok(list) = enumerate_keyboards() {
                    if idx >= 1 && idx <= list.len() {
                        return DeviceFilter::ByHandle(list[idx - 1].handle);
                    }
                }
            }
            if let Some(hex) = other.strip_prefix("0x") {
                if let Ok(h) = isize::from_str_radix(hex, 16) {
                    return DeviceFilter::ByHandle(h);
                }
            }
            if let Some((v_str, p_str)) = other.split_once(':') {
                if let (Ok(v), Ok(p)) = (
                    u16::from_str_radix(v_str, 16),
                    u16::from_str_radix(p_str, 16),
                ) {
                    return DeviceFilter::ByVidPid(v, p);
                }
            }
            eprintln!("Peringatan: format target '{s}' tidak dikenali. Menggunakan filter ALL.");
            DeviceFilter::All
        }
    }
}
