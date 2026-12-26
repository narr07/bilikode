# Hasil Uji Kelayakan Bilikode (Fase 0)

Diuji 26 Desember 2026 di laptop pemilik, tanpa hak admin, dengan proyek contoh. Folder pilihan: `E:\Bilikode`.

| Yang diuji | Hasil | Bukti |
|---|---|---|
| Unduhan resmi diperiksa SHA-256 | Berhasil | Bun, Node, PHP, Go, Python, Flutter, Composer, Caddy, dan rustup |
| Dua Bun bersamaan | Berhasil | 1.2.15 dan 1.4.4 menjawab di port berbeda |
| Dua Go bergantian versi | Berhasil | 1.26.12 dan 1.27.5 membangun program yang sama |
| Rust terpisah | Berhasil | 1.90.0 dan 1.94.1 terpasang; 1.94.1 membangun aplikasi Tauri |
| Dua PHP lewat `.localhost` | Berhasil | 8.3.38 dan 8.4.29, port 80, terbuka di Edge |
| Dua Python berdampingan | Berhasil | 3.13.18 dan 3.14.11, masing-masing dengan `.venv` dan paket sendiri |
| Ganti port Nuxt | Berhasil | Variabel `PORT` mengalahkan 3001 di `nuxt.config.ts` |
| Ganti port Tauri | Berhasil | `PORT` ditambah `tauri dev --config` |
| Menghentikan `tauri dev` | Berhasil | 19 proses berhenti dan port bebas |
| Pengelola mati mendadak | Berhasil | Aplikasi contoh ikut berhenti dan port bebas |
| VS Code, lewat variabel proses | Gagal | Terminal di jendela kedua tetap memakai Bun bawaan laptop |
| VS Code, lewat berkas `.code-workspace` | Berhasil | Terminal memakai Bun 1.2.15 |
| Cache npm, Bun, Go, dan Composer di folder pilihan | Berhasil | Tidak ada cache paket baru di `C:\Users` |
| Flutter berdampingan | Berhasil | 3.50.4 di folder Bilikode membangun aplikasi web contoh; 3.47.5 yang lama tidak berubah |

## Yang masih menulis ke C

| Program | Lokasi | Isi | Penanganan |
|---|---|---|---|
| Go | `AppData\Roaming\go\telemetry` | Hitungan pemakaian, sekitar 130 KB | Tidak bisa dialihkan lewat variabel. Ditampilkan di halaman Alat |
| Caddy | `AppData\Roaming\Caddy` | Satu berkas nomor pengenal | Dampaknya kecil. Dicari pengaturannya di Fase 2 |
| Aplikasi Tauri milik proyek | `AppData\Local\<id aplikasi>` | Data aplikasi itu sendiri | Wajar, bukan bagian dari Bilikode |

Flutter dan Python tidak terlihat menambah berkas di `C:\Users`. Pemeriksaannya mencari folder yang namanya terkait, bukan seluruh isi disk.
## Pelajaran untuk aplikasi

1. **Kode Node tidak mengenali `.localhost`.** Peramban bisa membukanya, tetapi `fetch` di Node gagal dengan `ENOTFOUND`. Alamat `127.0.0.1` beserta port harus selalu ditampilkan.
2. **Proses harus masuk Job Object sebelum mulai berjalan**, supaya tidak ada proses anak yang lolos.
3. **Folder Bilikode sebaiknya satu disk dengan proyek.** Bun menautkan `node_modules` ke cache, sehingga paket 229 MB hanya menambah 2,9 MB di proyek contoh.
4. **Unduhan bisa lama.** Kecepatan saat pengujian rendah, jadi aplikasi perlu menampilkan kemajuan dan bisa melanjutkan unduhan yang terputus.
5. **Rust butuh Visual Studio Build Tools**, dan itu tetap berada di luar folder.
6. **Kompilasi pertama Tauri memakan 7 menit 34 detik.** Status "Menyiapkan" harus menampilkan log supaya tidak dikira macet.

## Belum diuji

- Flutter untuk Windows dan Android. Yang diuji baru web.
- Dua server Python menyala bersamaan. Yang diuji baru pemasangan dan paketnya.
- Cache pnpm, Corepack, dan Gradle.
- Proyek asli pemilik. Semua uji memakai proyek contoh.
- Laptop lain, Windows 10, dan antivirus selain yang terpasang di sini.
