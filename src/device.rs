//! Raw Input device enumeration, identification, filtering, and interactive detection.
//! Distinguishes built-in laptop keyboards (ACPI/PS2) from external USB/Bluetooth keyboards (HID).

use std::fmt;

/// Filter configuration for targeting specific keyboards.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum DeviceFilter {
    All,
    BuiltinOnly,
    ExternalOnly,
    ByHandle(isize),
    ByVidPid(u16, u16),
    ByPath(String),
}

impl DeviceFilter {
    pub fn matches(&self, device: &DeviceInfo) -> bool {
        match self {
            DeviceFilter::All => true,
            DeviceFilter::BuiltinOnly => device.is_builtin,
            DeviceFilter::ExternalOnly => !device.is_builtin,
            DeviceFilter::ByHandle(h) => device.handle == *h,
            DeviceFilter::ByVidPid(v, p) => device.vid == Some(*v) && device.pid == Some(*p),
            DeviceFilter::ByPath(p) => device.path.eq_ignore_ascii_case(p),
        }
    }
}

impl fmt::Display for DeviceFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceFilter::All => write!(f, "ALL KEYBOARDS (default)"),
            DeviceFilter::BuiltinOnly => write!(f, "BUILT-IN LAPTOP KEYBOARDS ONLY"),
            DeviceFilter::ExternalOnly => write!(f, "EXTERNAL USB/BT KEYBOARDS ONLY"),
            DeviceFilter::ByHandle(h) => write!(f, "DEVICE HANDLE 0x{:X}", h),
            DeviceFilter::ByVidPid(v, p) => write!(f, "VID:{:04X} PID:{:04X}", v, p),
            DeviceFilter::ByPath(p) => write!(f, "DEVICE PATH {}", p),
        }
    }
}

/// Represents an identified keyboard device.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DeviceInfo {
    pub handle: isize,
    pub path: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub is_builtin: bool,
    pub friendly_name: String,
}

impl DeviceInfo {
    pub fn new(handle: isize, path: String) -> Self {
        let (vid, pid) = parse_vid_pid(&path);
        let is_builtin = is_builtin_path(&path);
        let friendly_name = generate_friendly_name(&path, vid, pid, is_builtin);

        Self {
            handle,
            path,
            vid,
            pid,
            is_builtin,
            friendly_name,
        }
    }
}

impl fmt::Display for DeviceInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = if self.is_builtin {
            "Built-in"
        } else {
            "External/USB"
        };
        write!(
            f,
            "[{kind}] {} (Handle: 0x{:X})",
            self.friendly_name, self.handle
        )
    }
}

/// Parses Vendor ID (VID) and Product ID (PID) from a Windows device interface path.
/// Example: `\\?\HID#VID_046D&PID_C31C#6&123456&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}`
pub fn parse_vid_pid(path: &str) -> (Option<u16>, Option<u16>) {
    let upper = path.to_ascii_uppercase();

    let vid = upper.find("VID_").and_then(|idx| {
        let start = idx + 4;
        let hex = upper.get(start..start + 4)?;
        u16::from_str_radix(hex, 16).ok()
    });

    let pid = upper.find("PID_").and_then(|idx| {
        let start = idx + 4;
        let hex = upper.get(start..start + 4)?;
        u16::from_str_radix(hex, 16).ok()
    });

    (vid, pid)
}

/// Checks if a device path represents a built-in laptop keyboard (ACPI, PS/2, or Root).
pub fn is_builtin_path(path: &str) -> bool {
    let upper = path.to_ascii_uppercase();
    upper.contains("ACPI")
        || upper.contains("PNP0303")
        || upper.contains("ROOT")
        || upper.contains("I8042PRT")
        || upper.contains("SYNAP")
}

fn generate_friendly_name(
    path: &str,
    vid: Option<u16>,
    pid: Option<u16>,
    is_builtin: bool,
) -> String {
    if is_builtin {
        return "Built-in Laptop Keyboard".to_string();
    }

    match (vid, pid) {
        (Some(v), Some(p)) => format!("Keyboard (VID:{:04X} PID:{:04X})", v, p),
        (Some(v), None) => format!("Keyboard (VID:{:04X})", v),
        _ => {
            let short = path
                .trim_start_matches(r"\\?\")
                .trim_start_matches(r"\??\");
            let end = short.find('#').unwrap_or(short.len().min(30));
            format!("Keyboard ({})", &short[..end])
        }
    }
}

/// Windows API device enumeration using GetRawInputDeviceList and GetRawInputDeviceInfoW.
#[cfg(windows)]
pub fn enumerate_keyboards() -> Result<Vec<DeviceInfo>, String> {
    use std::mem::size_of;
    use windows::Win32::UI::Input::{
        GetRawInputDeviceList, RAWINPUTDEVICELIST, RIM_TYPEKEYBOARD,
    };

    let mut num_devices = 0u32;
    let list_item_size = size_of::<RAWINPUTDEVICELIST>() as u32;

    unsafe {
        let _ = GetRawInputDeviceList(None, &mut num_devices, list_item_size);
    }
    if num_devices == 0 {
        return Ok(Vec::new());
    }

    let mut raw_list = vec![RAWINPUTDEVICELIST::default(); num_devices as usize];
    let ret = unsafe {
        GetRawInputDeviceList(
            Some(raw_list.as_mut_ptr()),
            &mut num_devices,
            list_item_size,
        )
    };
    if ret == u32::MAX {
        return Err("GetRawInputDeviceList failed".to_string());
    }
    raw_list.truncate(ret as usize);

    let mut keyboards = Vec::new();

    for item in raw_list {
        if item.dwType != RIM_TYPEKEYBOARD {
            continue;
        }

        let handle_val = item.hDevice.0 as isize;
        let path = get_device_path(item.hDevice);

        if path.to_ascii_uppercase().contains("RDP_KBD") {
            continue;
        }

        keyboards.push(DeviceInfo::new(handle_val, path));
    }

    Ok(keyboards)
}

#[cfg(windows)]
pub fn get_device_path(hdevice: windows::Win32::Foundation::HANDLE) -> String {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::UI::Input::{GetRawInputDeviceInfoW, RIDI_DEVICENAME};

    let mut char_count = 0u32;
    unsafe {
        let _ = GetRawInputDeviceInfoW(Some(hdevice), RIDI_DEVICENAME, None, &mut char_count);
    }
    if char_count == 0 {
        return String::new();
    }

    let mut buf: Vec<u16> = vec![0u16; char_count as usize];
    unsafe {
        let ret = GetRawInputDeviceInfoW(
            Some(hdevice),
            RIDI_DEVICENAME,
            Some(buf.as_mut_ptr() as *mut _),
            &mut char_count,
        );
        if ret == u32::MAX {
            return String::new();
        }
    }

    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    OsString::from_wide(&buf[..len])
        .to_string_lossy()
        .into_owned()
}

/// Interactive device detection helper for PRD 7.1 ("Detect" button/CLI mode).
/// Prompts the user, captures a single Raw Input WM_INPUT keystroke, and identifies the device.
#[cfg(windows)]
pub fn detect_interactive() -> Result<Option<DeviceInfo>, String> {
    use std::mem::size_of;
    use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::{
        GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
        RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        PostQuitMessage, RegisterClassExW, TranslateMessage, UnregisterClassW, HWND_MESSAGE, MSG,
        WM_INPUT, WNDCLASSEXW, WS_EX_LEFT,
    };

    println!("================================================================");
    println!(" KeyForge — Interactive Keyboard Detector (Raw Input)");
    println!("================================================================");
    println!(" [>>] Tekan sembarang tombol pada keyboard yang ingin dideteksi...");
    println!(" [>>] (Tekan Ctrl+C untuk membatalkan)");
    println!("================================================================");

    unsafe extern "system" fn detect_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == windows::Win32::UI::WindowsAndMessaging::WM_CLOSE
            || msg == windows::Win32::UI::WindowsAndMessaging::WM_TIMER
        {
            PostQuitMessage(0);
            return LRESULT(0);
        }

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
                    if raw.header.dwType == windows::Win32::UI::Input::RIM_TYPEKEYBOARD.0 {
                        // Store detected handle in window user data
                        windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                            hwnd,
                            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                            raw.header.hDevice.0 as isize,
                        );
                        PostQuitMessage(0);
                        return LRESULT(0);
                    }
                }
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    let hinstance = unsafe { GetModuleHandleW(None) }.map_err(|e| e.to_string())?;

    let wnd_class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(detect_wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: windows::core::w!("ArvaneDetectWndClass"),
        ..Default::default()
    };

    let atom = unsafe { RegisterClassExW(&wnd_class) };
    if atom == 0 {
        return Err("RegisterClassExW gagal".to_string());
    }

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LEFT,
            windows::core::w!("ArvaneDetectWndClass"),
            windows::core::w!("ArvaneDetectWindow"),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .map_err(|e| format!("CreateWindowExW failed: {e}"))?;

    let rid = RAWINPUTDEVICE {
        usUsagePage: 0x01, // Generic Desktop Controls
        usUsage: 0x06,     // Keyboard
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: hwnd,
    };

    unsafe {
        RegisterRawInputDevices(&[rid], size_of::<RAWINPUTDEVICE>() as u32)
            .map_err(|e| format!("RegisterRawInputDevices failed: {e}"))?;
        let _ = windows::Win32::UI::WindowsAndMessaging::SetTimer(Some(hwnd), 1, 15000, None);
    }

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    let detected_handle = unsafe {
        windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
        )
    };

    // Clean up
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(Some(hwnd), 1);
        let rid_remove = RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06,
            dwFlags: windows::Win32::UI::Input::RIDEV_REMOVE,
            hwndTarget: HWND::default(),
        };
        let _ = RegisterRawInputDevices(&[rid_remove], size_of::<RAWINPUTDEVICE>() as u32);
        let _ = DestroyWindow(hwnd);
        let _ = UnregisterClassW(windows::core::w!("ArvaneDetectWndClass"), Some(hinstance.into()));
    }

    if detected_handle == 0 {
        return Ok(None);
    }

    let all_keyboards = enumerate_keyboards()?;
    let matched = all_keyboards
        .into_iter()
        .find(|k| k.handle == detected_handle)
        .or_else(|| {
            Some(DeviceInfo::new(
                detected_handle,
                get_device_path(HANDLE(detected_handle as *mut _)),
            ))
        });

    Ok(matched)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_usb_vid_pid_correctly() {
        let path = r"\\?\HID#VID_046D&PID_C31C#6&123456&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
        let (vid, pid) = parse_vid_pid(path);
        assert_eq!(vid, Some(0x046D));
        assert_eq!(pid, Some(0xC31C));
        assert!(!is_builtin_path(path));

        let info = DeviceInfo::new(0x1000, path.to_string());
        assert_eq!(info.friendly_name, "Keyboard (VID:046D PID:C31C)");
        assert!(!info.is_builtin);
    }

    #[test]
    fn identifies_builtin_acpi_keyboard() {
        let path = r"\??\ACPI#PNP0303#4&123456&0#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
        let (vid, pid) = parse_vid_pid(path);
        assert_eq!(vid, None);
        assert_eq!(pid, None);
        assert!(is_builtin_path(path));

        let info = DeviceInfo::new(0x2000, path.to_string());
        assert_eq!(info.friendly_name, "Built-in Laptop Keyboard");
        assert!(info.is_builtin);
    }

    #[test]
    fn handles_lowercase_vid_pid() {
        let path = r"\\?\hid#vid_1b1c&pid_1b2d#7&abcdef#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
        let (vid, pid) = parse_vid_pid(path);
        assert_eq!(vid, Some(0x1B1C));
        assert_eq!(pid, Some(0x1B2D));
    }

    #[test]
    fn device_filter_matching() {
        let builtin = DeviceInfo::new(0x100, r"\??\ACPI#PNP0303".to_string());
        let usb = DeviceInfo::new(0x200, r"\\?\HID#VID_1234&PID_5678".to_string());

        assert!(DeviceFilter::All.matches(&builtin));
        assert!(DeviceFilter::All.matches(&usb));

        assert!(DeviceFilter::BuiltinOnly.matches(&builtin));
        assert!(!DeviceFilter::BuiltinOnly.matches(&usb));

        assert!(!DeviceFilter::ExternalOnly.matches(&builtin));
        assert!(DeviceFilter::ExternalOnly.matches(&usb));

        assert!(DeviceFilter::ByHandle(0x100).matches(&builtin));
        assert!(!DeviceFilter::ByHandle(0x100).matches(&usb));

        assert!(DeviceFilter::ByVidPid(0x1234, 0x5678).matches(&usb));
        assert!(!DeviceFilter::ByVidPid(0x1234, 0x5678).matches(&builtin));

        assert!(DeviceFilter::ByPath(r"\??\ACPI#PNP0303".to_string()).matches(&builtin));
        assert!(!DeviceFilter::ByPath(r"\??\ACPI#PNP0303".to_string()).matches(&usb));
    }

    #[test]
    #[cfg(windows)]
    fn enumerates_system_keyboards() {
        let list = enumerate_keyboards().expect("should enumerate");
        assert!(!list.is_empty(), "harus ada minimal 1 keyboard terdeteksi");
    }
}
