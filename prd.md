# PRD: KeyForge (nama sementara) – Universal Keyboard Software dengan SOCD

## 0. Instruksi untuk AI
Kamu adalah senior engineer yang membantu membangun produk di bawah ini.
Aturan kerja:
- Kerjakan PER FASE (lihat bagian 9). Jangan lompat fase, jangan generate semua kode sekaligus.
- Sebelum menulis kode tiap fase: tulis rencana singkat (file yang dibuat, struktur modul).
- Jika ada keputusan teknis ambigu, pilih opsi default di dokumen ini dan catat asumsinya, jangan bertanya berulang.
- Jangan mengarang API. Jika tidak yakin sebuah fungsi Win32/driver ada, bilang tidak yakin.
- Setiap fase harus diakhiri dengan cara menjalankan dan mengetes hasilnya.

## 1. Ringkasan Produk
Aplikasi desktop (Windows dulu) yang mencegat input dari keyboard apa pun (laptop bawaan atau external) yang tidak punya software/firmware tools, lalu memberinya kemampuan seperti keyboard gaming ber-software: remap, layer, profil, macro, dan terutama SOCD cleaning, meskipun keyboard fisiknya BUKAN hall effect (switch biasa/membrane/mekanik).

## 2. Masalah
- Keyboard bawaan laptop dan keyboard murah tidak punya software konfigurasi.
- Fitur SOCD (Simultaneous Opposing Cardinal Directions, mis. A+D atau W+S ditekan bersamaan) biasanya hanya ada di keyboard hall effect/rapid trigger dengan firmware khusus.
- Gamer ingin perilaku SOCD (mis. last-input-priority) tanpa beli keyboard baru.

## 3. Target User
Gamer FPS/competitive di PC/laptop dengan keyboard biasa. Tidak perlu skill teknis; setup harus selesai < 5 menit.

## 4. Goals dan Non-Goals
Goals:
- Mencegat input keyboard secara global, per-device.
- SOCD cleaning dengan beberapa mode yang bisa dikonfigurasi.
- Remap tombol, layer, dan profil (per-game/per-aplikasi).
- Latensi tambahan sangat rendah dan stabil.

Non-Goals (v1):
- Rapid trigger / analog input (butuh sensor hall effect, tidak mungkin di switch digital). Jangan klaim fitur ini.
- Kontrol RGB atau flash firmware keyboard.
- macOS/Linux (dipertimbangkan setelah v1).
- Bypass anti-cheat dengan cara apa pun.

## 5. Batasan Teknis yang WAJIB Dipahami
1. Keyboard non-hall-effect hanya mengirim state digital (pressed/released). SOCD di sini dilakukan di software: input fisik dicegat, diproses, lalu output "bersih" diinjeksi ulang.
2. Fungsi ini tidak boleh dipresentasikan sebagai fitur hardware; latensinya = latensi hook/driver + proses.
3. Software-level SOCD bisa dianggap pelanggaran oleh sebagian game/anti-cheat/turnamen. Aplikasi harus menampilkan disclaimer saat pertama dibuka dan tidak boleh mengklaim aman dari ban.
4. Mencegat input per-device (membedakan keyboard bawaan vs external) di Windows butuh pendekatan lebih dalam daripada hook biasa (lihat bagian 6).

## 6. Arsitektur Teknis (Windows)
Dua mode input interception, dibuat sebagai abstraksi (interface `InputBackend`) supaya bisa ditukar:

Backend A – User-mode (MVP, tanpa driver):
- Capture: `SetWindowsHookEx(WH_KEYBOARD_LL)` + Raw Input (`RegisterRawInputDevices`) untuk identifikasi device.
- Output: `SendInput` dengan scancode.
- Kelebihan: mudah, tanpa install driver. Kekurangan: event hasil injeksi ditandai `LLKHF_INJECTED`, sebagian game mengabaikan atau menolaknya; tidak bisa benar-benar memblokir per-device dengan bersih.

Backend B – Driver-level (fase lanjut):
- Gunakan Interception driver (atau keyboard filter driver sendiri) untuk capture dan injeksi di level lebih rendah, per-device.
- Kelebihan: kompatibilitas game lebih baik, per-device nyata. Kekurangan: butuh instalasi driver, restart, signing, dan risiko anti-cheat lebih besar.
- Evaluasi dan jelaskan tradeoff-nya sebelum implementasi; jangan langsung bikin kernel driver sendiri tanpa persetujuan.

Stack default:
- Core engine: Rust (alternatif: C++). Thread input prioritas tinggi, tanpa alokasi memori di hot path.
- UI: Tauri + React/TypeScript (ringan). Komunikasi UI ↔ engine via IPC.
- Config: JSON/TOML di %APPDATA%, versioned schema.
- Layout: engine berjalan sebagai background service/tray app, UI hanya konfigurator.

## 7. Fitur dan Requirements

### 7.1 Device Selection (P0)
- Daftar semua keyboard terdeteksi (nama, VID/PID, built-in vs USB).
- User memilih keyboard mana yang di-override; keyboard lain dibiarkan normal.
- Tombol "Detect": tekan tombol di keyboard untuk mengidentifikasi device-nya.

### 7.2 SOCD Cleaning (P0 – fitur inti)
- User mendefinisikan satu atau lebih PASANGAN tombol berlawanan (default: A/D dan W/S; bisa kustom, termasuk arrow keys).
- Mode per pasangan:
  1. Last Input Priority (LIP): tombol yang ditekan terakhir menang; jika yang menang dilepas sementara yang lain masih ditahan, output pindah ke yang masih ditahan.
  2. First Input Priority: tombol pertama menang sampai dilepas.
  3. Neutral: keduanya ditekan = tidak ada output.
  4. Absolute Priority: satu tombol selalu menang (user pilih yang mana).
- Output ke game harus selalu konsisten: tidak pernah menginjeksi dua tombol berlawanan sekaligus.
- Edge cases wajib ditangani dan diuji:
  - tekan A, tekan D, lepas D (A harus aktif lagi pada LIP)
  - tombol tertahan saat aplikasi diaktifkan/dinonaktifkan
  - key repeat OS harus diabaikan, hanya transisi state yang dihitung
  - kehilangan fokus window (semua key di-release agar tidak stuck)
- Toggle SOCD global lewat hotkey dan indikator tray.

### 7.3 Remap dan Layer (P1)
- Remap 1:1, tombol → kombinasi sederhana.
- Layer dengan tombol Fn kustom (berguna untuk laptop tanpa numpad/media keys).
- Profil, bisa auto-switch berdasarkan proses aktif (mis. valorant.exe).

### 7.4 Macro Sederhana (P2)
- Rekam/atur urutan tombol dengan delay. Tanpa loop tak terbatas tanpa tombol stop.

### 7.5 Diagnostik (P0)
- Live input monitor: tampilkan input fisik vs output setelah diproses, dengan timestamp, untuk memverifikasi SOCD.
- Tampilkan latensi pemrosesan (µs) rata-rata dan p99.

## 8. Non-Functional Requirements
- Latensi pemrosesan engine: target < 1 ms rata-rata, p99 < 2 ms (di luar overhead OS). Ukur dan laporkan.
- Tidak boleh ada stuck key; jika engine crash, semua tombol harus dilepas (watchdog/cleanup).
- CPU idle < 1%, RAM < 100 MB.
- Tidak mengirim keystroke ke internet. Tidak ada telemetry. Tidak menyimpan log ketikan ke disk secara default (privasi: ini pada dasarnya keylogger-capable, jadi desain harus eksplisit aman).
- Bisa dimatikan total lewat tray dan hotkey darurat.

## 9. Fase Pengerjaan
Fase 1 – Engine prototype (CLI, Backend A): hook keyboard, state machine SOCD (LIP saja), injeksi SendInput, live log. Acceptance: A+D test case di bagian 7.2 lolos dengan unit test pada state machine.
Fase 2 – SOCD lengkap: 4 mode, pasangan kustom, edge cases, hotkey toggle, cleanup saat fokus hilang.
Fase 3 – Per-device: Raw Input untuk identifikasi device, filter device terpilih. Evaluasi apakah user-mode cukup atau perlu Backend B.
Fase 4 – UI Tauri layar SOCD (7B.1, 7B.2) mengikuti screenshot
Fase 5 – Layar Remap + engine remap (7B.3)
Fase 6 – Profil + auto detect game (7B.4)
Fase 7 – Macro (7B.5)
Fase 8 – Backend driver-level (jika perlu), installer, disclaimer.

## 10. Testing
- State machine SOCD dipisah dari I/O sehingga bisa di-unit-test murni (input event sequence → output event sequence).
- Test table semua kombinasi urutan tekan/lepas untuk tiap mode.
- Tes manual di game/aplikasi uji (mis. key tester web) untuk memverifikasi tidak ada dua arah berlawanan aktif.

## 11. Risiko
- Anti-cheat memblokir atau menandai software. Mitigasi: disclaimer, jangan klaim aman, dokumentasikan game yang bermasalah.
- Game mengabaikan input injeksi user-mode. Mitigasi: Backend B.
- Driver unsigned / masalah kompatibilitas Windows. Mitigasi: ikuti signing requirements, mulai dari Interception.
- Aturan turnamen melarang SOCD software. Mitigasi: tampilkan peringatan.

## 12. Open Questions (default jika tidak dijawab)
- Nama produk final → default "KeyForge".
- Windows 10/11 saja → default ya.
- Bisa open source atau closed → default belum diputuskan, jangan tambahkan lisensi.

## 13. Output yang Diharapkan dari AI di Setiap Fase
1. Rencana singkat.
2. Struktur folder.
3. Kode lengkap per file.
4. Cara build dan run.
5. Cara tes dan hasil yang diharapkan.
6. Daftar asumsi dan hal yang belum terverifikasi.