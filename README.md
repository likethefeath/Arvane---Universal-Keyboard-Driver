<p align="center">
  <img src="https://raw.githubusercontent.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/main/assets/banner.png" alt="Arvane Banner" width="100%" />
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/main/assets/logo.png" alt="Arvane Logo" width="128" height="128" />
</p>

<h1 align="center">Arvane — Universal Keyboard Driver</h1>

<p align="center">
  <strong>High-performance, ultra-low-latency universal keyboard software driver with SOCD cleaning, hardware remapping, Fn layers, and macro automation.</strong>
</p>

<p align="center">
  <a href="https://github.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/releases/latest/download/arvane.exe">
    <img src="https://img.shields.io/badge/⚡_Download_Latest-arvane.exe_(Windows_x64)-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Download arvane.exe" />
  </a>
  &nbsp;
  <a href="https://github.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/releases">
    <img src="https://img.shields.io/badge/📦_All_Releases-GitHub-24292e?style=for-the-badge&logo=github&logoColor=white" alt="GitHub Releases" />
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011%20(x64)-0078D6?logo=windows&logoColor=white" alt="Platform Windows" />
  <img src="https://img.shields.io/badge/Language-Rust%202021-DEA584?logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Framework-Tauri%20v2-24C8DB?logo=tauri&logoColor=white" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Latency-%3C%201ms%20(Sub--millisecond)-brightgreen" alt="Latency" />
  <img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License MIT" />
</p>

---

## 📖 Overview

**Arvane** is a lightweight, high-performance desktop application and input engine that intercepts keyboard inputs at the operating system level. It equips **any keyboard**—including standard built-in laptop keyboards, membrane office keyboards, and standard mechanical keyboards—with advanced features typically restricted to high-end Hall Effect / Rapid Trigger gaming keyboards.

Without requiring proprietary manufacturer software or specialized firmware, Arvane brings **Simultaneous Opposing Cardinal Directions (SOCD)** resolution, per-device filtering, customizable Fn layers, profile auto-switching based on active games, and macro recording directly to your desktop.

---

## Features

### 1. Advanced SOCD Cleaning (Simultaneous Opposing Cardinal Directions)
Resolve simultaneous opposing keystrokes (e.g., `A` + `D` or `W` + `S`) instantly for snappy counter-strafing and precision movement in competitive FPS titles:
- **Last Input Priority (LIP)**: The most recent key pressed wins. When the winning key is released while the opposing key is still held, the held key reactivates immediately without lifting your finger.
- **First Input Priority (FIP)**: The first key pressed retains control until released.
- **Neutral**: Opposing inputs cancel each other out completely (zero output sent to the game).
- **Absolute Priority**: Designate a specific key to always override the opposing key.
- Supports arbitrary custom pairs (e.g., `Q`/`E`, Arrow keys, or custom binds).

### 2. Dual-Engine Input Architecture (EndCoder)
Switch seamlessly between two interception backends depending on your system and compatibility requirements:
- **Backend A (UserMode Engine - Zero Driver)**:
  - Uses `SetWindowsHookEx(WH_KEYBOARD_LL)` combined with Win32 Raw Input (`RegisterRawInputDevices`) and high-precision `SendInput` scancodes.
  - Runs out of the box with **no driver installation or reboot required**.
- **Backend B (Kernel Driver-Level)**:
  - Dynamically links to the Interception Driver (`interception.dll`) when installed.
  - Intercepts and filters inputs at the kernel driver layer for maximum game compatibility and native hardware-level packet injection.

### 3. 🎯 Per-Device Keyboard Filtering
- Enumerate and distinguish physical keyboard devices via Windows Raw Input device handles (`RIDEV_INPUTSINK`).
- Target only your desired keyboard (e.g., isolate a built-in laptop keyboard or a specific external USB keyboard by VID/PID).
- Interactive **"Detect"** tool: simply tap a key to automatically identify and lock onto your target keyboard.

### 4. 🔀 Remap & Dedicated Fn Layer
- 1:1 hardware key remapping and single-key to combo translation.
- Configurable **Fn Modifier Key** (e.g., `CapsLock` acting as Fn):
  - Access secondary layouts on compact keyboards (e.g., `Fn + WASD` to Arrow keys, or media controls).

### 5. 🎮 Game Profiles & Automatic Process Switching
- Create custom profiles tailored to specific games (e.g., Counter-Strike 2, Valorant, Apex Legends).
- **Auto-Switching**: Detects foreground window processes in real time and activates the corresponding profile instantaneously, automatically reverting to Default when switching tasks.

### 6. ⏱️ Precision Macro Engine
- Record and playback sequential keystroke actions with microsecond-level timing control.
- Safety-first architecture: enforced step limits, emergency abort bindings, and prevention of infinite loops.

### 7. 📊 Real-Time Diagnostic Dashboard & Latency Monitor
- Interactive visual keyboard displaying active key states in real time.
- Input event logger comparing physical input vs. resolved injected output.
- Live statistical performance telemetry showing **average latency** and **p99 latency** in microseconds ($\mu\text{s}$).

### 8. 🛡️ Robust Fail-Safe Safeguards
- **Emergency Kill Switch**: Press `Ctrl + Shift + F12` at any time to instantly terminate the engine.
- **Toggle Hotkey**: Press `Ctrl + Shift + F11` to quickly enable or pause input processing.
- **Stuck-Key Release Watchdog**: Automatically releases all simulated keys on window focus loss, pause, or application exit.

---

## 🛠️ System Requirements

- **Operating System**: Windows 10 / Windows 11 (64-bit)
- **Privileges**: Standard user permissions for Backend A; Administrator permissions only required if installing the optional Interception Driver for Backend B.
- **Resource Usage**: Sub-1% CPU idle usage, < 100 MB RAM footprint.

---

## 🚀 Quick Start

### 📥 Download & Running Pre-Built Binary

<p align="left">
  <a href="https://github.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/releases/latest/download/arvane.exe">
    <img src="https://img.shields.io/badge/Download-arvane.exe%20(v1.0.0)-238636?style=for-the-badge&logo=windows&logoColor=white" alt="Download arvane.exe" />
  </a>
</p>

1. Download **`arvane.exe`** menggunakan tombol unduh di atas atau melalui bagian [Releases](https://github.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver/releases).
2. Jalankan `arvane.exe` (langsung jalan tanpa instalasi driver untuk Backend A).
3. Pilih perangkat keyboard Anda, konfigurasi mode SOCD yang diinginkan, dan langsung pakai!

### Optional: Enabling Backend B (Driver Mode)
If you wish to use the kernel-level Interception Driver:
1. Download the [Interception Driver](https://github.com/oblitum/Interception) command-line installer.
2. Run `install-interception.exe /install` in an elevated Administrator command prompt and restart your PC.
3. Place `interception.dll` (x64) into the `arvane.exe` folder or in `C:\Windows\System32\`.
4. Open Arvane, click the driver badge in the top bar, and switch to **EndCoder B (Driver)**.

---

## 💻 Building from Source

### Prerequisites
- [Rust](https://rustup.rs/) (1.75+ recommended, `x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu`)
- [Node.js](https://nodejs.org/) & npm (optional, for web UI development)

### Build Steps

1. **Clone the repository:**
   ```bash
   git clone https://github.com/dipoalfatiharyawibowo-sys/Arvane---Universal-Keyboard-Driver.git
   cd Arvane---Universal-Keyboard-Driver
   ```

2. **Check and run unit tests:**
   ```bash
   cargo test
   ```

3. **Build optimized release binary:**
   ```bash
   cargo build --release
   ```
   The compiled executable will be located at `target/release/arvane.exe`.

---

## 🕹️ CLI Usage

Arvane can also be launched directly from the command line or terminal:

```bash
# Launch interactive Tauri desktop UI (default)
arvane

# List all detected keyboard devices with VID/PID and classification
arvane --devices

# Interactive device detection mode (press any key to identify device handle)
arvane --detect

# Run headless background engine in terminal without GUI
arvane --cli

# Filter and bind exclusively to a specific keyboard VID/PID
arvane --device "HID\VID_046D&PID_C31C"
```

---

## 📁 Configuration File

All configurations, profiles, SOCD pairs, and macros are persisted in standard JSON format located at:
```text
%APPDATA%\Arvane\config.json
```
*Note: Any legacy configurations from KeyForge are migrated automatically on initial launch.*

---

## ⚠️ Anti-Cheat & Competitive Integrity Notice

> [!WARNING]
> - Software-level SOCD is performed on the operating system input layer and is **not** a hardware-embedded feature.
> - Certain game titles, leagues, or anti-cheat engines (e.g., Valve Anti-Cheat in CS2 premier matchmaking) have strict policies regarding automated SOCD / simultaneous counter-strafe inputs.
> - **Use at your own discretion.** Arvane makes no claims of ban immunity. Always consult the terms of service and competitive rules of the games you play.

---

## 🔒 Privacy Guarantee

Arvane is committed to user security and privacy:
- **100% Offline**: No network sockets, analytics, or outbound telemetry calls.
- **Zero Keystroke Logging**: Keystrokes are processed strictly in volatile memory and are never saved to disk.
- **Open Architecture**: Fully inspectable open-source Rust codebase.

---

## 📄 License

This project is licensed under the [MIT License](LICENSE).
