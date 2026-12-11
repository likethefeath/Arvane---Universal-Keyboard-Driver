//! Backend A: WH_KEYBOARD_LL capture + SendInput scancode injection + Raw Input device correlation.
//! Features:
//! - Full 4-mode SOCD cleaning on WASD + Arrow keys (customizable pairs)
//! - Extended scancode support (Arrow keys)
//! - Per-device filtering via Raw Input (Built-in vs External USB/BT)
//! - Focus loss cleanup via SetWinEventHook(EVENT_SYSTEM_FOREGROUND)
//! - Hotkey toggle: Ctrl+Shift+F11 (On/Off)
//! - Emergency stop: Ctrl+Shift+F12 (or Ctrl+C)
//! - Microsecond latency tracking with avg and p99 reporting

use std::mem::size_of;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use windows::core::BOOL;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Console::{
    SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_CLOSE_EVENT, CTRL_C_EVENT, CTRL_LOGOFF_EVENT,
    CTRL_SHUTDOWN_EVENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, VIRTUAL_KEY, VK_CONTROL, VK_F11, VK_F12,
    VK_LCONTROL, VK_LSHIFT, VK_RCONTROL, VK_RSHIFT, VK_SHIFT, MapVirtualKeyW, MAPVK_VSC_TO_VK_EX,
};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEKEYBOARD,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageW, GetWindowThreadProcessId, PeekMessageW, PostThreadMessageW, RegisterClassExW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, UnregisterClassW, EVENT_SYSTEM_FOREGROUND, HC_ACTION,
    HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_UP, MSG, MSLLHOOKSTRUCT, PM_REMOVE,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WINEVENT_OUTOFCONTEXT, WM_INPUT, WM_QUIT, WNDCLASSEXW, WS_EX_LEFT,
    WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_RBUTTONDOWN, WM_XBUTTONDOWN,
};

use crate::config::{load_config, resolve_key_name, save_config, PairConfig, ProfileConfig};
use crate::device::{enumerate_keyboards, DeviceFilter, DeviceInfo};
use crate::remap::{RemapAction, RemapEngine, RemapOutput, RemapOutputList};
use crate::socd::{
    ApplyKind, KeyBinding, OutputEvent, OutputList, PhysicalEvent, SocdEngine, SocdPair,
};


/// Tag our SendInput events to avoid feedback loops. Hook also filters LLKHF_INJECTED.
const EXTRA_INFO: usize = 0x4B465247; // "KFRG"

/// Tracks the most recent device handle observed by Raw Input (lock-free for hot path).
static ACTIVE_DEVICE: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone, Copy)]
struct SendHook(HHOOK);
unsafe impl Send for SendHook {}

#[derive(Clone, Copy)]
struct SendWinEventHook(HWINEVENTHOOK);
unsafe impl Send for SendWinEventHook {}

#[derive(Clone, Copy)]
struct SendHwnd(HWND);
unsafe impl Send for SendHwnd {}

struct App {
    engine: SocdEngine,
    remap_engine: RemapEngine,
    filter: DeviceFilter,
    devices: Vec<DeviceInfo>,
    started: Instant,
    keyboard_hook: SendHook,
    mouse_hook: Option<SendHook>,
    focus_hook: SendWinEventHook,
    raw_input_hwnd: SendHwnd,
    thread_id: u32,
    ctrl_left: bool,
    ctrl_right: bool,
    shift_left: bool,
    shift_right: bool,
    stopping: bool,
    active_profile_id: String,
    auto_profile_switch: bool,
    macros: Vec<crate::macro_engine::MacroConfig>,
}


static STATE: Mutex<Option<App>> = Mutex::new(None);

pub fn run() -> Result<(), String> {
    run_with_filter(DeviceFilter::All)
}

pub fn run_with_filter(filter: DeviceFilter) -> Result<(), String> {
    eprintln!("================================================================");
    eprintln!(" Arvane — Universal Keyboard Software Driver (Backend A)");
    eprintln!("================================================================");
    eprintln!(" [!] Software-level SOCD is NOT a hardware feature.");
    eprintln!(" [!] Some anti-cheat systems/tournaments may disallow software SOCD.");
    eprintln!(" [!] No ban-safety claim is made or implied.");
    eprintln!("----------------------------------------------------------------");

    // 1. Enumerate connected keyboards
    let devices = enumerate_keyboards().unwrap_or_default();
    eprintln!(" Detected Keyboard Devices:");
    if devices.is_empty() {
        eprintln!("   (No standard keyboard devices enumerated via Raw Input)");
    } else {
        for (i, dev) in devices.iter().enumerate() {
            let is_target = filter.matches(dev);
            let target_badge = if is_target {
                "[TARGET: OVERRIDE]"
            } else {
                "[NORMAL / BYPASS]"
            };
            eprintln!("   [{}] {dev} {target_badge}", i + 1);
        }
    }
    eprintln!("----------------------------------------------------------------");
    eprintln!(" Active Filter Mode: {filter}");
    eprintln!(" Active Pairs & Modes:");
    eprintln!("   - A / D       : Last Input Priority (LIP)");
    eprintln!("   - W / S       : Last Input Priority (LIP)");
    eprintln!("   - Left / Right: Last Input Priority (LIP)");
    eprintln!("   - Up / Down   : Last Input Priority (LIP)");
    eprintln!(" Shortcuts:");
    eprintln!("   - Ctrl + Shift + F11 : Toggle SOCD On / Off");
    eprintln!("   - Ctrl + Shift + F12 : Emergency Stop");
    eprintln!("   - Ctrl + C           : Exit");
    eprintln!(" Features active: Raw Input tracking, repeat filter, focus cleanup.");
    eprintln!("================================================================");
    eprintln!();

    let thread_id = unsafe { GetCurrentThreadId() };
    let hinstance = unsafe { GetModuleHandleW(None) }.map_err(|e| e.to_string())?;

    // 2. Setup message-only window for Raw Input tracking
    let wnd_class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(raw_input_wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: windows::core::w!("KeyForgeRawInputClass"),
        ..Default::default()
    };
    unsafe {
        let _ = RegisterClassExW(&wnd_class);
    }

    let raw_hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LEFT,
            windows::core::w!("KeyForgeRawInputClass"),
            windows::core::w!("KeyForgeRawInputWindow"),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

    // 3. Register Raw Input for keyboard
    let rid = RAWINPUTDEVICE {
        usUsagePage: 0x01,
        usUsage: 0x06,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: raw_hwnd,
    };
    unsafe {
        RegisterRawInputDevices(&[rid], size_of::<RAWINPUTDEVICE>() as u32)
            .map_err(|e| format!("RegisterRawInputDevices failed: {e}"))?;
    }

    // 4. Setup WH_KEYBOARD_LL hook
    let keyboard_hook = unsafe {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0)
            .map_err(|e| format!("SetWindowsHookExW(WH_KEYBOARD_LL) gagal: {e}"))?
    };

    // 4b. Setup WH_MOUSE_LL hook for mouse button macro triggers
    let mouse_hook = unsafe {
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), None, 0).ok().map(SendHook)
    };

    // 5. Setup WinEvent hook for focus loss
    let focus_hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(focus_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };

    {
        let mut guard = STATE.lock().map_err(|_| "state mutex poisoned")?;
        let cfg = load_config();
        let mut app = App {
            engine: SocdEngine::new(),
            remap_engine: RemapEngine::new(),
            filter,
            devices,
            started: Instant::now(),
            keyboard_hook: SendHook(keyboard_hook),
            mouse_hook,
            focus_hook: SendWinEventHook(focus_hook),
            raw_input_hwnd: SendHwnd(raw_hwnd),
            thread_id,
            ctrl_left: false,
            ctrl_right: false,
            shift_left: false,
            shift_right: false,
            stopping: false,
            active_profile_id: cfg.active_profile_id.clone(),
            auto_profile_switch: cfg.auto_profile_switch,
            macros: cfg.macros.clone(),
        };
        apply_profile_to_app(&mut app, cfg.get_active_profile());
        *guard = Some(app);
    }


    unsafe {
        SetConsoleCtrlHandler(Some(ctrl_handler), true)
            .map_err(|e| format!("SetConsoleCtrlHandler gagal: {e}"))?;
    }

    let mut msg = MSG::default();
    loop {
        let status = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if status.0 == 0 || status.0 == -1 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    shutdown_and_unhook();
    eprintln!("Arvane stopped. Injected keys released.");
    Ok(())
}

fn shutdown_and_unhook() {
    let (kb_hook, mouse_hook, focus_hook, raw_hwnd, events, remap_events, started) = {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let Some(app) = guard.as_mut() else {
            return;
        };
        app.stopping = true;
        let events = app.engine.release_all();
        let remap_events = app.remap_engine.flush_releases();
        (
            app.keyboard_hook,
            app.mouse_hook,
            app.focus_hook,
            app.raw_input_hwnd,
            events,
            remap_events,
            app.started,
        )
    };

    inject(&events);
    inject_remap(&remap_events);
    if !events.is_empty() {
        log_line(
            started,
            "STOP",
            &format!("cleanup {}", events.format_log()),
            None,
            None,
        );
    }

    unsafe {
        let _ = UnhookWindowsHookEx(kb_hook.0);
        if let Some(m_hook) = mouse_hook {
            let _ = UnhookWindowsHookEx(m_hook.0);
        }
        if !focus_hook.0 .0.is_null() {
            let _ = UnhookWinEvent(focus_hook.0);
        }

        let rid_remove = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: RIDEV_REMOVE,
            hwndTarget: HWND::default(),
        };
        let _ = RegisterRawInputDevices(&[rid_remove], size_of::<RAWINPUTDEVICE>() as u32);
        let _ = DestroyWindow(raw_hwnd.0);
        let _ = UnregisterClassW(
            windows::core::w!("KeyForgeRawInputClass"),
            None,
        );
    }

    if let Ok(mut guard) = STATE.lock() {
        *guard = None;
    }
}

fn request_stop() {
    let snapshot = {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let Some(app) = guard.as_mut() else {
            return;
        };
        if app.stopping {
            return;
        }
        app.stopping = true;
        abort_macro();
        let events = app.engine.release_all();
        let remap_events = app.remap_engine.flush_releases();
        Some((app.thread_id, app.started, events, remap_events))
    };

    let Some((thread_id, started, events, remap_events)) = snapshot else {
        return;
    };
    inject(&events);
    inject_remap(&remap_events);
    if !events.is_empty() {
        log_line(
            started,
            "STOP",
            &format!("cleanup {}", events.format_log()),
            None,
            None,
        );
    } else {
        log_line(started, "STOP", "cleanup (no keys held)", None, None);
    }
    unsafe {
        let _ = PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
    }
}

fn get_process_name(hwnd: HWND) -> Option<String> {
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 {
        return None;
    }

    let hprocess = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;

    let mut buf = [0u16; 1024];
    let mut size = buf.len() as u32;
    let success = unsafe {
        QueryFullProcessImageNameW(
            hprocess,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
    };
    let _ = unsafe { CloseHandle(hprocess) };

    if success.is_ok() && size > 0 {
        let full_path = String::from_utf16_lossy(&buf[..size as usize]);
        let exe_name = full_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(&full_path)
            .to_lowercase();
        Some(exe_name)
    } else {
        None
    }
}

fn handle_focus_change(hwnd: HWND) {
    let (started, events, remap_events, auto_switch, current_profile_id) = {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        let Some(app) = guard.as_mut() else {
            return;
        };
        if app.stopping {
            return;
        }
        let events = app.engine.release_all();
        let remap_events = app.remap_engine.flush_releases();
        let auto_switch = app.auto_profile_switch;
        let current_profile = app.active_profile_id.clone();
        (app.started, events, remap_events, auto_switch, current_profile)
    };

    if !events.is_empty() {
        inject(&events);
    }
    if !remap_events.is_empty() {
        inject_remap(&remap_events);
    }

    if !events.is_empty() || !remap_events.is_empty() {
        log_line(
            started,
            "FOCUS_LOST",
            &format!("released stuck keys: {}", events.format_log()),
            None,
            None,
        );
    }

    if auto_switch {
        if let Some(exe_name) = get_process_name(hwnd) {
            let cfg = load_config();
            if let Some(matched_prof) = cfg.find_profile_by_process(&exe_name) {
                if matched_prof.id != current_profile_id {
                    let new_id = matched_prof.id.clone();
                    let prof_name = matched_prof.name.clone();
                    switch_to_profile(&new_id);
                    log_line(
                        started,
                        "AUTO_PROFILE",
                        &format!("Switched to profile '{}' for {}", prof_name, exe_name),
                        None,
                        None,
                    );
                    if let Ok(guard) = PROFILE_SWITCH_LISTENER.lock() {
                        if let Some(listener) = guard.as_ref() {
                            listener(ProfileSwitchEvent {
                                new_profile_id: new_id,
                                profile_name: prof_name,
                                process_name: exe_name.clone(),
                            });
                        }
                    }
                }
            } else {
                let current_is_custom = cfg.profiles
                    .iter()
                    .find(|p| p.id == current_profile_id)
                    .map(|p| !p.process_names.is_empty())
                    .unwrap_or(false);

                let is_self_app = exe_name.eq_ignore_ascii_case("arvane.exe")
                    || exe_name.eq_ignore_ascii_case("keyforge.exe")
                    || exe_name.eq_ignore_ascii_case("software.exe");

                if !is_self_app && current_is_custom && current_profile_id != "default" {
                    switch_to_profile("default");
                    log_line(
                        started,
                        "AUTO_PROFILE",
                        &format!("Reverted to Default profile (focused {})", exe_name),
                        None,
                        None,
                    );
                    if let Ok(guard) = PROFILE_SWITCH_LISTENER.lock() {
                        if let Some(listener) = guard.as_ref() {
                            listener(ProfileSwitchEvent {
                                new_profile_id: "default".to_string(),
                                profile_name: "Default (Global)".to_string(),
                                process_name: exe_name.clone(),
                            });
                        }
                    }
                }
            }
        }
    }
}

unsafe extern "system" fn focus_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _event_time_ms: u32,
) {
    if event == EVENT_SYSTEM_FOREGROUND {
        handle_focus_change(hwnd);
    }
}

unsafe extern "system" fn raw_input_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_INPUT {
        let hraw = HRAWINPUT(lparam.0 as *mut _);
        let mut size = 0u32;
        let header_size = size_of::<RAWINPUTHEADER>() as u32;

        let _ = GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size);
        if size > 0 {
            let mut buf = vec![0u8; size as usize];
            let ret = GetRawInputData(
                hraw,
                RID_INPUT,
                Some(buf.as_mut_ptr() as *mut _),
                &mut size,
                header_size,
            );
            if ret != u32::MAX {
                let raw = &*(buf.as_ptr() as *const RAWINPUT);
                if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
                    let hdevice = raw.header.hDevice.0 as isize;
                    ACTIVE_DEVICE.store(hdevice, Ordering::Relaxed);
                }
            }
        }
        return LRESULT(0);
    }
    if msg == WM_KEYFORGE_SHOW {
        if let Ok(guard) = SHOW_WINDOW_LISTENER.lock() {
            if let Some(cb) = &*guard {
                cb();
            }
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn ctrl_handler(ctrl_type: u32) -> BOOL {
    match ctrl_type {
        CTRL_C_EVENT | CTRL_BREAK_EVENT | CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT
        | CTRL_SHUTDOWN_EVENT => {
            request_stop();
            BOOL(1)
        }
        _ => BOOL(0),
    }
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < HC_ACTION as i32 {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let mouse = unsafe { *(lparam.0 as *const MSLLHOOKSTRUCT) };
    let msg = wparam.0 as u32;

    let maybe_mouse_btn = match msg {
        WM_XBUTTONDOWN => {
            let xbutton = (mouse.mouseData >> 16) as u16;
            if xbutton == 1 {
                Some((0xF001, "Mouse 4"))
            } else if xbutton == 2 {
                Some((0xF002, "Mouse 5"))
            } else {
                None
            }
        }
        WM_MBUTTONDOWN => Some((0xF003, "Middle Click")),
        WM_RBUTTONDOWN => Some((0xF004, "Right Click")),
        WM_LBUTTONDOWN => Some((0xF005, "Left Click")),
        _ => None,
    };

    if let Some((scancode, btn_name)) = maybe_mouse_btn {
        // Emit live event for UI trigger detection and monitoring
        if let Ok(emitter_guard) = EVENT_EMITTER.lock() {
            if let Some(emit) = emitter_guard.as_ref() {
                emit(LiveEventDto {
                    key: btn_name.to_string(),
                    phys_display: btn_name.to_string(),
                    down: true,
                    out: btn_name.to_string(),
                    latency_us: 0,
                    dev: "Mouse".to_string(),
                    fn_active: false,
                    active_profile: String::new(),
                });
            }
        }

        // Trigger matching macros if not injected/synthetic
        if mouse.dwExtraInfo != EXTRA_INFO {
            if let Ok(guard) = STATE.lock() {
                if let Some(app) = guard.as_ref() {
                    if let Some(macro_item) = app.macros.iter().find(|m| {
                        m.enabled && (m.trigger.scancode == scancode || m.trigger.name.eq_ignore_ascii_case(btn_name))
                    }).cloned() {
                        play_macro_async(macro_item);
                    }
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < HC_ACTION as i32 {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let kbd = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
    let injected = kbd.flags.contains(LLKHF_INJECTED) || kbd.dwExtraInfo == EXTRA_INFO;
    if injected {
        return unsafe { CallNextHookEx(None, code, wparam, lparam) };
    }

    let down = !kbd.flags.contains(LLKHF_UP);
    let is_extended = kbd.flags.contains(LLKHF_EXTENDED);
    let vk = VIRTUAL_KEY(kbd.vkCode as u16);
    let scancode = kbd.scanCode as u16;

    struct OutcomeRecord {
        started: Instant,
        key_name: String,
        phys: String,
        kind: ApplyKind,
        events: OutputList,
        remap_events: RemapOutputList,
        stats: Option<(u32, f64, u32)>,
        device_tag: Option<String>,
        fn_active: bool,
        profile: String,
    }

    let mut eat = false;
    let mut outcome_log: Option<OutcomeRecord> = None;
    let mut stop_now = false;
    let mut toggle_event: Option<(bool, OutputList, Instant)> = None;

    let proc_start = Instant::now();

    {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return unsafe { CallNextHookEx(None, code, wparam, lparam) },
        };
        let Some(app) = guard.as_mut() else {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        };

        update_modifiers(app, vk, down);
        let active_prof_id = app.active_profile_id.clone();

        // Emergency Stop shortcut: Ctrl + Shift + F12
        if vk == VK_F12 && down && ctrl_held(app) && shift_held(app) {
            stop_now = true;
            eat = true;
        }
        // Toggle SOCD shortcut: Ctrl + Shift + F11
        else if vk == VK_F11 && down && ctrl_held(app) && shift_held(app) {
            let (new_state, cleanup_events) = app.engine.toggle_enabled();
            toggle_event = Some((new_state, cleanup_events, app.started));
            eat = true;
        } else if !app.stopping {
            // Drain any pending Raw Input WM_INPUT messages for raw_hwnd to ensure ACTIVE_DEVICE is strictly fresh
            unsafe {
                let mut raw_msg = MSG::default();
                while PeekMessageW(&mut raw_msg, Some(app.raw_input_hwnd.0), WM_INPUT, WM_INPUT, PM_REMOVE).as_bool() {
                    let hraw = HRAWINPUT(raw_msg.lParam.0 as *mut _);
                    let mut size = 0u32;
                    let header_size = size_of::<RAWINPUTHEADER>() as u32;
                    let _ = GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size);
                    if size > 0 {
                        let mut buf = vec![0u8; size as usize];
                        let ret = GetRawInputData(
                            hraw,
                            RID_INPUT,
                            Some(buf.as_mut_ptr() as *mut _),
                            &mut size,
                            header_size,
                        );
                        if ret != u32::MAX {
                            let raw = &*(buf.as_ptr() as *const RAWINPUT);
                            if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
                                let hdevice = raw.header.hDevice.0 as isize;
                                ACTIVE_DEVICE.store(hdevice, Ordering::Relaxed);
                            }
                        }
                    }
                }
            }

            let current_dev_handle = ACTIVE_DEVICE.load(Ordering::Relaxed);

            // Check if device matches target filter
            let device_match = match &app.filter {
                DeviceFilter::All => true,
                _ => {
                    if current_dev_handle != 0 {
                        if let Some(dev) = app.devices.iter().find(|d| d.handle == current_dev_handle) {
                            app.filter.matches(dev)
                        } else {
                            let path = crate::device::get_device_path(windows::Win32::Foundation::HANDLE(current_dev_handle as *mut _));
                            let dev = DeviceInfo::new(current_dev_handle, path);
                            let matched = app.filter.matches(&dev);
                            app.devices.push(dev);
                            matched
                        }
                    } else {
                        false
                    }
                }
            };

            // Check if key matches a macro trigger
            if device_match && down && !injected {
                let kn = key_name(scancode, is_extended);
                if let Some(macro_item) = app.macros.iter().find(|m| {
                    m.enabled && ((m.trigger.scancode == scancode && m.trigger.is_extended == is_extended) || m.trigger.name.eq_ignore_ascii_case(kn))
                }).cloned() {
                    play_macro_async(macro_item);
                }
            }

            if device_match {
                let binding =
                    KeyBinding::new(scancode, is_extended, key_name(scancode, is_extended));
                let phys_ev = PhysicalEvent {
                    key: binding,
                    down,
                };

                // 1. Evaluate through Remap and Layer engine
                let remap_action = app.remap_engine.process(phys_ev);
                let fn_active_now = app.remap_engine.is_fn_active();

                let latency_us = proc_start.elapsed().as_micros() as u32;
                app.engine.record_latency(latency_us);
                let stats = (
                    latency_us,
                    app.engine.stats().avg_micros(),
                    app.engine.stats().p99_micros(),
                );
                let dev_tag = get_dev_tag(&app.devices, current_dev_handle);
                let phys = format!(
                    "PHYS {} {}",
                    binding.name,
                    if down { "click" } else { "release" }
                );

                match remap_action {
                    RemapAction::Consumed => {
                        eat = true;
                        outcome_log = Some(OutcomeRecord {
                            started: app.started,
                            key_name: binding.name.to_string(),
                            phys,
                            kind: ApplyKind::NoChange,
                            events: OutputList::empty(),
                            remap_events: RemapOutputList::empty(),
                            stats: Some(stats),
                            device_tag: dev_tag,
                            fn_active: fn_active_now,
                            profile: active_prof_id,
                        });
                    }
                    RemapAction::Emit(remap_list) => {
                        eat = true;
                        let mut socd_events = OutputList::empty();
                        let mut direct_remaps = RemapOutputList::empty();

                        for out in &remap_list {
                            let k = out.key();
                            if app.engine.is_enabled()
                                && app.engine.find_pair(k.scancode, k.is_extended).is_some()
                            {
                                let ev = PhysicalEvent {
                                    key: k,
                                    down: !out.is_release(),
                                };
                                let outcome = app.engine.apply(ev);
                                for o in &outcome.events {
                                    socd_events.push(o);
                                }
                            } else {
                                direct_remaps.push(*out);
                            }
                        }

                        outcome_log = Some(OutcomeRecord {
                            started: app.started,
                            key_name: binding.name.to_string(),
                            phys,
                            kind: ApplyKind::Applied,
                            events: socd_events,
                            remap_events: direct_remaps,
                            stats: Some(stats),
                            device_tag: dev_tag,
                            fn_active: fn_active_now,
                            profile: active_prof_id,
                        });
                    }
                    RemapAction::PassThrough(ev) => {
                        if app.engine.is_enabled()
                            && app.engine.find_pair(ev.key.scancode, ev.key.is_extended).is_some()
                        {
                            let outcome = app.engine.apply(ev);
                            eat = true;
                            outcome_log = Some(OutcomeRecord {
                                started: app.started,
                                key_name: binding.name.to_string(),
                                phys,
                                kind: outcome.kind,
                                events: outcome.events,
                                remap_events: RemapOutputList::empty(),
                                stats: Some(stats),
                                device_tag: dev_tag,
                                fn_active: fn_active_now,
                                profile: active_prof_id,
                            });
                        } else {
                            eat = false;
                            outcome_log = Some(OutcomeRecord {
                                started: app.started,
                                key_name: binding.name.to_string(),
                                phys,
                                kind: ApplyKind::Bypassed,
                                events: OutputList::empty(),
                                remap_events: RemapOutputList::empty(),
                                stats: Some(stats),
                                device_tag: dev_tag,
                                fn_active: fn_active_now,
                                profile: active_prof_id,
                            });
                        }
                    }
                }
            }
        }
    }

    if stop_now {
        request_stop();
        return LRESULT(1);
    }

    if let Some((new_state, cleanup_events, started)) = toggle_event {
        if !cleanup_events.is_empty() {
            inject(&cleanup_events);
        }
        let status = if new_state {
            "[SOCD ACTIVE / ON] - Filtering enabled."
        } else {
            "[SOCD BYPASSED / OFF] - Inputs pass through normally."
        };
        log_line(started, "TOGGLE", status, None, None);
        return LRESULT(1);
    }

    if let Some(record) = outcome_log {
        if !record.events.is_empty() {
            inject(&record.events);
        }
        if !record.remap_events.is_empty() {
            inject_remap(&record.remap_events);
        }

        let out = if !record.events.is_empty() {
            record.events.format_log()
        } else if !record.remap_events.is_empty() {
            let mut s = String::new();
            for o in &record.remap_events {
                let (k, up) = match *o {
                    RemapOutput::Press(k) => (k, false),
                    RemapOutput::Release(k) => (k, true),
                };
                if !s.is_empty() {
                    s.push_str(", ");
                }
                s.push_str(&format!("{} {}", k.name, if up { "release" } else { "click" }));
            }
            s
        } else {
            match record.kind {
                ApplyKind::RepeatIgnored => "(repeat ignored)".to_string(),
                ApplyKind::NoChange => "(consumed/fn)".to_string(),
                ApplyKind::Bypassed => "(bypassed)".to_string(),
                _ => "(no change)".to_string(),
            }
        };

        log_line(
            record.started,
            &record.phys,
            &out,
            record.stats,
            record.device_tag.as_deref(),
        );

        if let Ok(emitter_guard) = EVENT_EMITTER.lock() {
            if let Some(emit) = emitter_guard.as_ref() {
                emit(LiveEventDto {
                    key: record.key_name,
                    phys_display: record.phys,
                    down,
                    out,
                    latency_us: record.stats.map(|s| s.0).unwrap_or(0),
                    dev: record.device_tag.unwrap_or_else(|| "All".to_string()),
                    fn_active: record.fn_active,
                    active_profile: record.profile,
                });
            }
        }
    }

    if eat {
        LRESULT(1)
    } else {
        unsafe { CallNextHookEx(None, code, wparam, lparam) }
    }
}

fn get_dev_tag(devices: &[DeviceInfo], handle: isize) -> Option<String> {
    if handle != 0 {
        devices
            .iter()
            .find(|d| d.handle == handle)
            .map(|d| {
                if d.is_builtin {
                    "Built-in".to_string()
                } else if let (Some(v), Some(p)) = (d.vid, d.pid) {
                    format!("Ext:{v:04X}:{p:04X}")
                } else {
                    "Ext".to_string()
                }
            })
    } else {
        None
    }
}

pub fn key_name(scancode: u16, is_extended: bool) -> &'static str {
    match (scancode, is_extended) {
        // Numbers row
        (0x01, false) => "Esc",
        (0x02, false) => "1",
        (0x03, false) => "2",
        (0x04, false) => "3",
        (0x05, false) => "4",
        (0x06, false) => "5",
        (0x07, false) => "6",
        (0x08, false) => "7",
        (0x09, false) => "8",
        (0x0A, false) => "9",
        (0x0B, false) => "0",
        (0x0C, false) => "-",
        (0x0D, false) => "=",
        (0x0E, false) => "Backspace",
        (0x29, false) => "`",

        // Row 2: QWERTY
        (0x0F, false) => "Tab",
        (0x10, false) => "Q",
        (0x11, false) => "W",
        (0x12, false) => "E",
        (0x13, false) => "R",
        (0x14, false) => "T",
        (0x15, false) => "Y",
        (0x16, false) => "U",
        (0x17, false) => "I",
        (0x18, false) => "O",
        (0x19, false) => "P",
        (0x1A, false) => "[",
        (0x1B, false) => "]",
        (0x2B, false) => "\\",

        // Row 3: ASDF
        (0x3A, false) => "CapsLock",
        (0x1E, false) => "A",
        (0x1F, false) => "S",
        (0x20, false) => "D",
        (0x21, false) => "F",
        (0x22, false) => "G",
        (0x23, false) => "H",
        (0x24, false) => "J",
        (0x25, false) => "K",
        (0x26, false) => "L",
        (0x27, false) => ";",
        (0x28, false) => "'",
        (0x1C, false) => "Enter",

        // Row 4: ZXCV
        (0x2A, false) => "LShift",
        (0x2C, false) => "Z",
        (0x2D, false) => "X",
        (0x2E, false) => "C",
        (0x2F, false) => "V",
        (0x30, false) => "B",
        (0x31, false) => "N",
        (0x32, false) => "M",
        (0x33, false) => ",",
        (0x34, false) => ".",
        (0x35, false) => "/",
        (0x36, false) => "RShift",

        // Row 5: Modifiers
        (0x1D, false) => "LCtrl",
        (0x1D, true) => "RCtrl",
        (0x38, false) => "LAlt",
        (0x38, true) => "RAlt",
        (0x39, false) => "Space",
        (0x5B, true) => "LWin",
        (0x5C, true) => "RWin",
        (0x5D, true) => "Menu",

        // Navigation & Arrows
        (0x48, true) => "Up",
        (0x4B, true) => "Left",
        (0x4D, true) => "Right",
        (0x50, true) => "Down",
        (0x52, true) => "Insert",
        (0x53, true) => "Delete",
        (0x47, true) => "Home",
        (0x4F, true) => "End",
        (0x49, true) => "PageUp",
        (0x51, true) => "PageDown",
        (0x37, true) => "PrintScreen",
        (0x46, false) => "ScrollLock",
        (0x45, false) => "NumLock",
        (0x45, true) => "Pause",

        // Function Keys
        (0x3B, false) => "F1",
        (0x3C, false) => "F2",
        (0x3D, false) => "F3",
        (0x3E, false) => "F4",
        (0x3F, false) => "F5",
        (0x40, false) => "F6",
        (0x41, false) => "F7",
        (0x42, false) => "F8",
        (0x43, false) => "F9",
        (0x44, false) => "F10",
        (0x57, false) => "F11",
        (0x58, false) => "F12",

        // Numpad
        (0x35, true) => "Num /",
        (0x37, false) => "Num *",
        (0x4A, false) => "Num -",
        (0x4E, false) => "Num +",
        (0x1C, true) => "Num Enter",
        (0x52, false) => "Num 0",
        (0x4F, false) => "Num 1",
        (0x50, false) => "Num 2",
        (0x51, false) => "Num 3",
        (0x4B, false) => "Num 4",
        (0x4C, false) => "Num 5",
        (0x4D, false) => "Num 6",
        (0x47, false) => "Num 7",
        (0x48, false) => "Num 8",
        (0x49, false) => "Num 9",
        (0x53, false) => "Num .",

        // Mouse buttons
        (0xF001, _) => "Mouse 4",
        (0xF002, _) => "Mouse 5",
        (0xF003, _) => "Middle Click",
        (0xF004, _) => "Right Click",
        (0xF005, _) => "Left Click",

        _ => "Custom",
    }
}

fn update_modifiers(app: &mut App, vk: VIRTUAL_KEY, down: bool) {
    match vk {
        VK_CONTROL | VK_LCONTROL => app.ctrl_left = down,
        VK_RCONTROL => app.ctrl_right = down,
        VK_SHIFT | VK_LSHIFT => app.shift_left = down,
        VK_RSHIFT => app.shift_right = down,
        _ => {}
    }
}

fn ctrl_held(app: &App) -> bool {
    app.ctrl_left || app.ctrl_right
}

fn shift_held(app: &App) -> bool {
    app.shift_left || app.shift_right
}

fn inject_raw(binding: KeyBinding, up: bool) {
    if binding.scancode >= 0xF001 && binding.scancode <= 0xF005 {
        let (flags, mouse_data) = match binding.scancode {
            0xF001 => (if up { MOUSEEVENTF_XUP } else { MOUSEEVENTF_XDOWN }, 0x0001),
            0xF002 => (if up { MOUSEEVENTF_XUP } else { MOUSEEVENTF_XDOWN }, 0x0002),
            0xF003 => (if up { MOUSEEVENTF_MIDDLEUP } else { MOUSEEVENTF_MIDDLEDOWN }, 0),
            0xF004 => (if up { MOUSEEVENTF_RIGHTUP } else { MOUSEEVENTF_RIGHTDOWN }, 0),
            0xF005 => (if up { MOUSEEVENTF_LEFTUP } else { MOUSEEVENTF_LEFTDOWN }, 0),
            _ => return,
        };

        let input = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: mouse_data,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: EXTRA_INFO,
                },
            },
        };

        unsafe {
            let sent = SendInput(&[input], size_of::<INPUT>() as i32);
            if sent == 0 {
                eprintln!("SendInput mouse gagal untuk {}", binding.name);
            }
        }
        return;
    }

    let mut flags = KEYEVENTF_SCANCODE;
    if binding.is_extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }

    let vk = unsafe {
        MapVirtualKeyW(
            binding.scancode as u32,
            MAPVK_VSC_TO_VK_EX,
        )
    };

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk as u16),
                wScan: binding.scancode,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: EXTRA_INFO,
            },
        },
    };

    unsafe {
        let sent = SendInput(&[input], size_of::<INPUT>() as i32);
        if sent == 0 {
            eprintln!(
                "SendInput gagal untuk {}:{}",
                binding.name,
                if up { "release" } else { "click" }
            );
        }
    }
}

fn inject(events: &OutputList) {
    for event in events {
        let (binding, up) = match event {
            OutputEvent::Press(k) => (k, false),
            OutputEvent::Release(k) => (k, true),
        };
        inject_raw(binding, up);
    }
}

fn inject_remap(events: &RemapOutputList) {
    for event in events {
        let (binding, up) = match *event {
            RemapOutput::Press(k) => (k, false),
            RemapOutput::Release(k) => (k, true),
        };
        inject_raw(binding, up);
    }
}

static MACRO_ABORT_FLAG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn play_macro_async(macro_cfg: crate::macro_engine::MacroConfig) {
    MACRO_ABORT_FLAG.store(false, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("keyforge-macro-player".to_string())
        .spawn(move || {
            let mut player = crate::macro_engine::MacroPlayer::new();
            player.start(macro_cfg.repeat_count);

            while player.is_running() {
                if MACRO_ABORT_FLAG.load(Ordering::Relaxed) {
                    let cleanup = player.abort();
                    for k in cleanup {
                        inject_raw(k, true);
                    }
                    break;
                }

                if let Some(action) = player.next_action(&macro_cfg) {
                    match action {
                        crate::macro_engine::MacroOutput::Press(k) => inject_raw(k, false),
                        crate::macro_engine::MacroOutput::Release(k) => inject_raw(k, true),
                        crate::macro_engine::MacroOutput::Wait(ms) => {
                            std::thread::sleep(std::time::Duration::from_millis(ms as u64));
                        }
                    }
                }
            }
        })
        .expect("Failed to spawn macro player thread");
}

pub fn abort_macro() {
    MACRO_ABORT_FLAG.store(true, Ordering::Relaxed);
}

pub fn sync_macros(macros: &[crate::macro_engine::MacroConfig]) {
    if let Ok(mut guard) = STATE.lock() {
        if let Some(app) = guard.as_mut() {
            app.macros = macros.to_vec();
        }
    }
}

fn log_line(
    started: Instant,
    tag: &str,
    out: &str,
    stats: Option<(u32, f64, u32)>,
    dev: Option<&str>,
) {
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    let dev_str = if let Some(d) = dev {
        format!("[{d}] ")
    } else {
        String::new()
    };

    if let Some((cur, avg, p99)) = stats {
        eprintln!(
            "{ms:10.3}ms  {tag:<16} {dev_str}| OUT {out:<24} [proc: {cur:>3}µs | avg: {avg:>4.1}µs | p99: {p99:>3}µs]"
        );
    } else {
        eprintln!("{ms:10.3}ms  {tag:<16} {dev_str}| OUT {out}");
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct LiveEventDto {
    pub key: String,
    pub phys_display: String,
    pub down: bool,
    pub out: String,
    pub latency_us: u32,
    pub dev: String,
    pub fn_active: bool,
    pub active_profile: String,
    pub scancode: u16,
    pub is_physical_down: bool,
    pub is_cleaned_down: bool,
}

type EmitterFn = Box<dyn Fn(LiveEventDto) + Send + Sync>;
static EVENT_EMITTER: Mutex<Option<EmitterFn>> = Mutex::new(None);

pub fn set_event_emitter<F>(f: F)
where
    F: Fn(LiveEventDto) + Send + Sync + 'static,
{
    if let Ok(mut guard) = EVENT_EMITTER.lock() {
        *guard = Some(Box::new(f));
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProfileSwitchEvent {
    pub new_profile_id: String,
    pub profile_name: String,
    pub process_name: String,
}

pub type ProfileSwitchFn = Box<dyn Fn(ProfileSwitchEvent) + Send + Sync>;
static PROFILE_SWITCH_LISTENER: Mutex<Option<ProfileSwitchFn>> = Mutex::new(None);

pub fn set_profile_switch_listener<F>(f: F)
where
    F: Fn(ProfileSwitchEvent) + Send + Sync + 'static,
{
    if let Ok(mut guard) = PROFILE_SWITCH_LISTENER.lock() {
        *guard = Some(Box::new(f));
    }
}

pub const WM_KEYFORGE_SHOW: u32 = windows::Win32::UI::WindowsAndMessaging::WM_USER + 100;
type ShowWindowFn = Box<dyn Fn() + Send + Sync>;
static SHOW_WINDOW_LISTENER: Mutex<Option<ShowWindowFn>> = Mutex::new(None);

pub fn set_show_window_listener<F>(f: F)
where
    F: Fn() + Send + Sync + 'static,
{
    if let Ok(mut guard) = SHOW_WINDOW_LISTENER.lock() {
        *guard = Some(Box::new(f));
    }
}

pub fn get_active_foreground_process() -> Option<String> {
    unsafe {
        let hwnd = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        get_process_name(hwnd)
    }
}

fn build_socd_pair(p: &PairConfig) -> Option<SocdPair> {
    // 1. Try to use p.neg and p.pos
    let neg_binding = if let Some(neg_cfg) = &p.neg {
        let name_static = Box::leak(neg_cfg.name.clone().into_boxed_str());
        KeyBinding::new(neg_cfg.scancode, neg_cfg.is_extended, name_static)
    } else {
        // Fallback: parse from name (e.g. "A/D")
        let parts: Vec<&str> = p.name.split('/').collect();
        if parts.len() == 2 {
            let (scancode, ext, name) = resolve_key_name(parts[0])?;
            let name_static = Box::leak(name.into_boxed_str());
            KeyBinding::new(scancode, ext, name_static)
        } else {
            return None;
        }
    };

    let pos_binding = if let Some(pos_cfg) = &p.pos {
        let name_static = Box::leak(pos_cfg.name.clone().into_boxed_str());
        KeyBinding::new(pos_cfg.scancode, pos_cfg.is_extended, name_static)
    } else {
        let parts: Vec<&str> = p.name.split('/').collect();
        if parts.len() == 2 {
            let (scancode, ext, name) = resolve_key_name(parts[1])?;
            let name_static = Box::leak(name.into_boxed_str());
            KeyBinding::new(scancode, ext, name_static)
        } else {
            return None;
        }
    };

    Some(SocdPair::new(p.name.clone(), neg_binding, pos_binding, p.mode))
}

fn apply_profile_to_app(app: &mut App, profile: &ProfileConfig) {
    app.active_profile_id = profile.id.clone();
    let is_globally_enabled = load_config().enabled;
    let _ = app.engine.set_enabled(is_globally_enabled);
    app.remap_engine.enabled = is_globally_enabled;

    // Dynamically rebuild SOCD engine pairs from the profile
    let mut new_pairs = Vec::new();
    for pair_cfg in &profile.pairs {
        if let Some(pair) = build_socd_pair(pair_cfg) {
            new_pairs.push(pair);
        }
    }
    let cleanup = app.engine.set_pairs(new_pairs);
    inject(&cleanup);

    if let Some(fn_cfg) = &profile.fn_key {
        let name_static = Box::leak(fn_cfg.name.clone().into_boxed_str());
        app.remap_engine.set_fn_key(Some(KeyBinding::new(
            fn_cfg.scancode,
            fn_cfg.is_extended,
            name_static,
        )));
    } else {
        app.remap_engine.set_fn_key(None);
    }

    app.remap_engine.clear_rules();
    for r in &profile.remaps {
        app.remap_engine.add_base_rule(r.to_rule());
    }
    for r in &profile.fn_rules {
        app.remap_engine.add_fn_rule(r.to_rule());
    }
}

pub fn switch_to_profile(profile_id: &str) -> bool {
    let mut cfg = load_config();
    let profile = match cfg.profiles.iter().find(|p| p.id == profile_id) {
        Some(p) => p.clone(),
        None => return false,
    };

    let (socd_cleanup, remap_cleanup) = {
        let mut guard = match STATE.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let Some(app) = guard.as_mut() else {
            return false;
        };

        let socd_cleanup = app.engine.release_all();
        let remap_cleanup = app.remap_engine.flush_releases();
        apply_profile_to_app(app, &profile);
        (socd_cleanup, remap_cleanup)
    };

    inject(&socd_cleanup);
    inject_remap(&remap_cleanup);

    cfg.active_profile_id = profile_id.to_string();
    let _ = save_config(&cfg);
    true
}

pub fn get_active_profile_id() -> String {
    if let Ok(guard) = STATE.lock() {
        if let Some(app) = guard.as_ref() {
            return app.active_profile_id.clone();
        }
    }
    load_config().active_profile_id
}

pub fn set_auto_profile_switch(enabled: bool) {
    if let Ok(mut guard) = STATE.lock() {
        if let Some(app) = guard.as_mut() {
            app.auto_profile_switch = enabled;
        }
    }
    let mut cfg = load_config();
    cfg.auto_profile_switch = enabled;
    let _ = save_config(&cfg);
}

pub fn is_auto_profile_switch() -> bool {
    if let Ok(guard) = STATE.lock() {
        if let Some(app) = guard.as_ref() {
            return app.auto_profile_switch;
        }
    }
    load_config().auto_profile_switch
}

pub fn get_profiles() -> Vec<ProfileConfig> {
    load_config().profiles
}

pub fn save_profile(profile: ProfileConfig) -> Result<(), String> {
    let mut cfg = load_config();
    if let Some(idx) = cfg.profiles.iter().position(|p| p.id == profile.id) {
        cfg.profiles[idx] = profile.clone();
    } else {
        cfg.profiles.push(profile.clone());
    }

    let is_active = {
        if let Ok(guard) = STATE.lock() {
            if let Some(app) = guard.as_ref() {
                app.active_profile_id == profile.id || cfg.active_profile_id == profile.id
            } else {
                cfg.active_profile_id == profile.id
            }
        } else {
            cfg.active_profile_id == profile.id
        }
    };

    if is_active {
        if let Ok(mut guard) = STATE.lock() {
            if let Some(app) = guard.as_mut() {
                apply_profile_to_app(app, &profile);
            }
        }
    }

    save_config(&cfg)
}

pub fn delete_profile(profile_id: &str) -> Result<(), String> {
    if profile_id == "default" {
        return Err("Cannot delete the Default profile".to_string());
    }

    let mut cfg = load_config();
    let was_active = cfg.active_profile_id == profile_id;
    cfg.profiles.retain(|p| p.id != profile_id);

    if was_active {
        cfg.active_profile_id = "default".to_string();
        if let Ok(mut guard) = STATE.lock() {
            if let Some(app) = guard.as_mut() {
                let default_prof = cfg.get_active_profile().clone();
                apply_profile_to_app(app, &default_prof);
            }
        }
    }

    save_config(&cfg)
}

pub fn get_engine_pairs() -> Vec<crate::socd::SocdPairDto> {
    if let Ok(guard) = STATE.lock() {
        if let Some(app) = guard.as_ref() {
            return app.engine.to_dto();
        }
    }
    crate::socd::SocdEngine::new().to_dto()
}

pub fn set_pair_mode(pair_name: &str, mode: crate::socd::SocdMode) {
    if let Ok(mut guard) = STATE.lock() {
        if let Some(app) = guard.as_mut() {
            let flush = app.engine.set_pair_mode(pair_name, mode);
            inject(&flush);
        }
    }
}

pub fn set_active_filter(filter: DeviceFilter) {
    if let Ok(mut guard) = STATE.lock() {
        if let Some(app) = guard.as_mut() {
            if let Ok(devs) = crate::device::enumerate_keyboards() {
                app.devices = devs;
            }
            app.filter = filter;
        }
    }
}

pub fn toggle_engine_enabled() -> bool {
    if let Ok(mut guard) = STATE.lock() {
        if let Some(app) = guard.as_mut() {
            let (new_state, cleanup) = app.engine.toggle_enabled();
            inject(&cleanup);
            return new_state;
        }
    }
    false
}

pub fn get_stats() -> crate::socd::LatencyStatsDto {
    if let Ok(guard) = STATE.lock() {
        if let Some(app) = guard.as_ref() {
            return app.engine.stats_dto();
        }
    }
    crate::socd::LatencyStatsDto {
        count: 0,
        min_micros: 0,
        max_micros: 0,
        avg_micros: 0.0,
        p99_micros: 0,
    }
}

pub fn start_background_engine(filter: DeviceFilter) {
    std::thread::Builder::new()
        .name("keyforge-input-thread".to_string())
        .spawn(move || {
            unsafe {
                let current_thread = windows::Win32::System::Threading::GetCurrentThread();
                let _ = windows::Win32::System::Threading::SetThreadPriority(
                    current_thread,
                    windows::Win32::System::Threading::THREAD_PRIORITY_HIGHEST,
                );
            }
            let _ = run_with_filter(filter);
        })
        .expect("failed to spawn background engine thread");
}


