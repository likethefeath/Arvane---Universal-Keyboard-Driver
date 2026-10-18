# 📋 Arvane — Future Roadmap & To-Do List

Dokumen ini berisi daftar fitur, peningkatan performa, dan rencana pengembangan yang akan ditambahkan ke **Arvane (Universal Keyboard Driver)** di masa mendatang.

---

## 🚀 Fase 1: Peningkatan Fitur & Profil (Near-Term)

- [ ] **Import & Export Profil (.arvane / .json)**
  - Kemudahan berbagi konfigurasi SOCD dan remapping antar-pengguna dengan satu klik.
- [ ] **Community & Pre-configured Presets**
  - Menyediakan preset bawaan siap pakai untuk game populer (*CS2, Valorant, Apex Legends, Overwatch 2, Fortnite, Osu!*).
- [ ] **Visual Live Input Monitor di UI**
  - Tampilan visual keyboard interaktif di dashboard untuk melihat perbandingan real-time antara *Physical Input* vs *SOCD Cleaned Output*.
- [ ] **Automatic Update Notification**
  - Notifikasi otomatis di dalam aplikasi ketika ada rilis versi `arvane.exe` terbaru di GitHub.

---

## ⚡ Fase 2: Core Engine & Driver-Level Interception

- [ ] **Backend B: Driver-Level Interception**
  - Opsi interception tingkat rendah (kernel filter driver) untuk membedakan perangkat keyboard secara absolut dan kompatibilitas game yang memblokir `LLKHF_INJECTED`.
- [ ] **Sub-Millisecond Polling & Latency Optimization**
  - Optimasi hot-path processing untuk mempertahankan rata-rata latensi pemrosesan di bawah 0.5 ms (sub-millisecond).
- [ ] **Watchdog & Anti-Stuck Key Recovery**
  - Mekanisme proteksi darurat jika game atau sistem mengalami freeze mendadak, memastikan semua tombol otomatis dilepas (*key release*).
- [ ] **Mode SOCD Tambahan**
  - Penambahan mode SOCD lanjutan seperti *Diagonal Priority*, *Custom Priority Weighting*, dan *Circular Input Normalizer*.

---

## 🎨 Fase 3: UI / UX & Kustomisasi Pengguna

- [ ] **Soundpack / Mechanical Switch Feedback**
  - Efek audio opsional saat tombol ditekan (simulasi suara switch *Clicky, Tactile, Linear, Lubed mechanical*).
- [ ] **Tema Kustom (Dark Mode, OLED, Cyberpunk)**
  - Pilihan tema antarmuka visual sesuai selera pengguna.
- [ ] **System Tray Quick Control & OSD (On-Screen Display)**
  - Mini overlay di layar untuk menampilkan status SOCD (ON/OFF) atau profil game yang sedang aktif tanpa harus membuka dashboard.
- [ ] **Perekaman Makro Tingkat Lanjut**
  - Dukungan loop berulang dengan tombol interupsi darurat, random delay jitter (anti-deteksi bot), dan integrasi klik mouse presisi.

---

## 🌐 Fase 4: Ekosistem & Multi-Platform

- [ ] **Cross-Platform Compatibility Evaluation (Linux / SteamOS)**
  - Eksplorasi implementasi backend menggunakan `uinput` untuk pemain di Linux dan Steam Deck.
- [ ] **Dukungan Multi-Layer FN (FN1, FN2, Tap-vs-Hold)**
  - Fitur *Dual-Role Keys* (misalnya: tap cepat tombol CapsLock menjadi Escape, tahan menjadi FN Layer).
- [ ] **Dokumentasi Lengkap & Panduan Komunitas**
  - Wiki dan panduan tuning SOCD untuk berbagai genre game kompetitif (FPS, Fighting Games, Rhythm Games).

---

## 💡 Usulan & Feedback Fitur Baru
Punya ide atau permintaan fitur baru? Jangan ragu untuk membuat usulan melalui [GitHub Issues](https://github.com/feath41/Arvane---Universal-Keyboard-Driver/issues)!
