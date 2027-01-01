<div align="center">
  <img src="icon.png" width="92" height="92" alt="NZora Logo" />
  <h1>NZora</h1>
  <p><strong>Asisten Perencana Harian &amp; To-Do List Real-time Berbasis Gemini AI</strong></p>
  <p>
    <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Android-0d6e5d?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/Engine-Tauri%20v2%20%2B%20Rust-141c1a?style=flat-square" alt="Tauri" />
    <img src="https://img.shields.io/badge/AI-Google%20Gemini-4285F4?style=flat-square" alt="Gemini" />
    <img src="https://img.shields.io/badge/Waktu-Real--time%20%26%20Adzan-d97706?style=flat-square" alt="Realtime" />
  </p>

  <br />

  <a href="https://github.com/IDN-NettZine/NZora-App/releases/latest/download/nzora-android.apk">
    <img src="https://img.shields.io/badge/Download%20Android-APK%20Terbaru-3DDC84?style=for-the-badge&logo=android&logoColor=white" alt="Download Android APK" />
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/IDN-NettZine/NZora-App/releases/latest/download/nzora-windows.exe">
    <img src="https://img.shields.io/badge/Download%20Windows-Installer%20EXE-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Download Windows EXE" />
  </a>

  <p><sub>Semua rilis terbaru tersedia otomatis di halaman <a href="https://github.com/IDN-NettZine/NZora-App/releases">GitHub Releases</a>.</sub></p>
</div>

---

## Tentang NZora

**NZora** bukan sekadar aplikasi to-do list biasa—ini adalah **aplikasi native** (Windows Desktop & Android) yang dirancang untuk membantu kamu menata hari secara **real-time, disiplin, dan terarah**.

Kamu cukup menentukan tujuan jangka panjang, rutinitas wajib, serta mencurahkan kondisi harianmu ke **Coach Gemini**. Dari situ, NZora menyusun jadwal harian yang realistis dan menguncinya agar kamu fokus mengeksekusi rencana tanpa menunda-nunda.

---

## Unduh & Instalasi

| Platform | Format | Link Download Langsung | Keterangan |
| :--- | :---: | :--- | :--- |
| **Android** | `.apk` | [**nzora-android.apk**](https://github.com/IDN-NettZine/NZora-App/releases/latest/download/nzora-android.apk) | Aktifkan *Install from unknown sources* saat memasang APK |
| **Windows** | `.exe` | [**nzora-windows.exe**](https://github.com/IDN-NettZine/NZora-App/releases/latest/download/nzora-windows.exe) | Installer NSIS siap pakai untuk Windows 10/11 |

---

## Alur Penggunaan Harian

```text
Buka Aplikasi ──▶ Login (Lokal / Google) ──▶ Verifikasi Lokasi Real-time
                                                        │
   Eksekusi (Mulai / Selesai) ◀── Kunci Program ◀── Susun / Rekomendasi Gemini
             │
             ▼
   Progres & Streak Reward (≥ 3 Hari Berturut-turut)
```

1. **Login Terlebih Dahulu**: Masuk menggunakan **Akun Lokal** atau **Masuk dengan Google** (OAuth), lalu kamu akan disambut di halaman utama dengan panggilan namamu.
2. **Verifikasi Lokasi Real-time**: Sebelum mengunci jadwal atau memakai rekomendasi AI, lakukan verifikasi lokasi agar waktu dan jadwal ibadah/adzan akurat sesuai daerahmu.
3. **Susun & Kunci Program**: Di hari baru, kamu bisa menyusun jadwal otomatis atau meminta **Rekomendasi Gemini**. Setelah yakin, klik **Oke, Kunci Program Hari Ini**—program tidak bisa diubah lagi sampai hari baru tiba.
4. **Kerjakan & Kumpulkan Streak**: Jalankan timer **Mulai → Selesai** pada setiap tugas, rutinitas, hal wajib, dan ibadah. Jaga konsistensi minimal **3 hari tanpa putus** untuk membuka kalimat reward yang menyentuh.

---

## Fitur Lengkap

### 1. Autentikasi & Profil
- **Login Biasa (Lokal)**: Daftar dan masuk menggunakan nama panggilan, email/username, dan password yang tersimpan aman per akun di perangkat.
- **Google Cloud OAuth**: Masuk dengan akun Google secara langsung (PKCE + loopback) tanpa perlu mengatur Client ID di aplikasi.
- **Logout Aman**: Data setiap akun tersimpan terpisah dan tidak hilang saat keluar.

### 2. Waktu Real-time, Lokasi & Ibadah
- **Jam Real-time**: Menampilkan waktu berjalan detik demi detik dan otomatis mereset program saat pergantian hari tengah malam.
- **Verifikasi Lokasi**: Menggunakan GPS/Geolocation dengan fallback deteksi IP otomatis untuk memastikan akurasi lokasi.
- **Preferensi Ibadah / Agama (Opsional)**:
  - **Islam**: Otomatis menarik **jadwal adzan 5 waktu** (*Subuh, Dzuhur, Ashar, Maghrib, Isya*) sesuai koordinat daerahmu (metode Kemenag RI via Aladhan API).
  - **Kristen, Katolik, Hindu, Buddha, Konghucu**: Menyediakan pengingat ibadah harian sesuai keyakinan masing-masing.
  - Tidak wajib dipilih—bisa dikosongkan atau diubah kapan saja di menu **Atur**.

### 3. Perencanaan Ketat & Hal Wajib
- **Kunci Program Harian**: Mencegah kebiasaan mengubah-ubah rencana di tengah jalan. Setelah dikunci, jadwal hanya bisa dikerjakan hingga hari berganti.
- **Hal Wajib & Rutinitas**: Aktivitas wajib (mis. olahraga, membaca) dan kewajiban tetap (mis. kuliah, makan) selalu hadir di jadwal dan dapat dicentang **Selesai**.

### 4. Coach & Rekomendasi Gemini AI
- **Teman Curhat & Motivasi**: Tempat bercerita santai dengan **Coach Gemini** yang empatik dan mengingat konteks obrolanmu.
- **Rekomendasi Program Personal**: Gemini membaca tujuan, tingkat energi, hal wajib, jadwal ibadah, serta riwayat curhatmu untuk menyarankan aktivitas harian yang paling pas.
- **Deteksi Model Otomatis**: Setelah memasukkan **Gemini API Key** di menu **Atur**, aplikasi otomatis memuat daftar model Gemini yang tersedia untuk API Key tersebut.

### 5. Progres & Streak Reward
- **Grafik Fokus 7 Hari**: Memantau total menit fokus harian dan akumulasi waktu per tujuan.
- **Streak Reward**: Konsistensi **minimal 3 hari berturut-turut** tanpa putus akan membuka kartu **Reward Streak** berisi pesan menyentuh dan motivasi (bisa juga dibuatkan versi spesial oleh Gemini).

---

## Pengaturan Tersedia
- **Tema Tampilan**: Mode Terang (*Light*), Mode Gelap (*Dark*), atau ikuti sistem perangkat.
- **Notifikasi Jadwal**: Aktifkan atau nonaktifkan pengingat otomatis saat waktu aktivitas dimulai.
- **Jam Bangun, Jam Tidur, Kewajiban Tetap & Hal Wajib**.
- **Pengaturan Gemini API Key & Pilihan Model**.

---

## Teknologi

| Komponen | Teknologi |
| :--- | :--- |
| **App Framework** | Tauri v2 (Windows & Android) |
| **Backend** | Rust (`reqwest`, `serde_json`, `tauri-plugin-opener`) |
| **Frontend** | HTML5, CSS3 (Glassmorphism & Bento UI), Vanilla JS, Three.js |
| **AI & API** | Google Gemini API, Google OAuth 2.0 (PKCE), Aladhan Prayer Times API |
| **CI/CD** | GitHub Actions (Auto-build `.exe` & `.apk` + Auto-publish Release) |
