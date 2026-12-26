# PRD: Bilikode

**Satu proyek, satu bilik.**

| | |
|---|---|
| Versi dokumen | 1.4, 26 Desember 2026 |
| Status | Rancangan, menunggu persetujuan pemilik |
| Sistem | Windows 10/11 64-bit |
| Teknologi | Nuxt 4, Nuxt UI, Tauri 2, Rust |

## 1. Ringkasan

Bilikode adalah aplikasi desktop untuk menjalankan banyak proyek di satu laptop tanpa saling mengganggu. Setiap proyek mendapat "bilik": versi Bun, Node, Rust, Go, PHP, Python, atau Flutter sendiri, port sendiri, dan log sendiri. Pengguna cukup membuka aplikasi, memilih proyek, lalu menekan **Nyalakan**.

Cara pakainya sesederhana Laragon, tetapi tidak terbatas pada PHP.

## 2. Masalah

Hasil pemeriksaan folder folder kerja pemilik pada 26 Desember 2026: ada 21 folder dengan `package.json`, dan 12 di antaranya aplikasi Tauri.

| Temuan | Akibat |
|---|---|
| Laptop hanya punya Bun 1.3.14, padahal 4 folder meminta 1.3.6, satu meminta 1.2.15, dan satu meminta 1.4.4 | Proyek berjalan dengan versi yang bukan permintaannya, sehingga hasil di laptop bisa berbeda dengan di CI |
| Lima folder memakai port 3001 | Tidak bisa dinyalakan bersamaan |
| Satu proyek meminta pnpm, tetapi menyimpan `pnpm-lock.yaml` dan `bun.lock` sekaligus | Mudah salah memilih pemasang paket |
| Disk C tersisa 20 GB, disk E 70 GB | Alat dan cache harus bisa disimpan di luar C |
| PHP, Composer, dan MySQL belum terpasang | Proyek PHP belum bisa dijalankan |

## 3. Tujuan

1. Menyalakan proyek apa pun dengan satu tombol dan versi alat yang benar.
2. Menjalankan beberapa proyek sekaligus tanpa bentrok versi atau port.
3. Menjaga folder proyek dan alat yang sudah terpasang tetap utuh.
4. Menyimpan semua alat, cache, dan data di satu folder yang dipilih pengguna.
5. Menunjukkan pemakaian disk dan membantu mengosongkannya dengan aman.

### Ukuran keberhasilan

- Pemindaian folder kerja pemilik menemukan ke-21 folder dan menampilkan versi yang diminta masing-masing dengan benar.
- Proyek Bun 1.2.15 dan proyek Bun 1.4.4 menyala bersamaan, masing-masing dengan versinya sendiri.
- Setelah **Matikan**, tidak ada proses anak yang tertinggal dan port-nya bebas lagi.
- Setelah memindai dan menyalakan proyek, `git status` proyek tidak berubah akibat Bilikode. Perubahan dari skrip proyek itu sendiri tidak dihitung.
- Setelah alat dipasang dan proyek dijalankan, cache Bun, npm, pnpm, Cargo, Go, Composer, pip, Pub, dan Gradle hanya bertambah di folder Bilikode, bukan di `C:\Users`.
- PATH dan pengaturan Windows tetap sama sebelum dan sesudah Bilikode dipakai.

## 4. Batas isolasi

Yang dipisahkan per proyek:

- versi alat (Node, Bun, npm, pnpm, Rust, Go, PHP, Composer, Python, Flutter);
- paket global yang dipasang dari dalam bilik;
- variabel lingkungan, port, proses, dan log;
- basis data dan akun basis datanya.

Cache unduhan paket dipakai bersama oleh semua bilik agar hemat disk, dan letaknya selalu di dalam folder Bilikode (bagian 9.3). Isi `node_modules`, `vendor`, `.venv`, dan `target` tetap berada di folder proyek seperti biasa.

**Bilikode bukan pengaman dari kode berbahaya.** Program tetap berjalan dengan hak akses pengguna Windows dan bisa membaca file lain. Aplikasi harus menyatakan ini dengan jujur, dan proyek dari sumber yang tidak dipercaya tetap perlu mesin virtual.

## 5. Bukan tujuan

- Mendukung Java, Deno, .NET, dan Ruby. Java bisa dipertimbangkan setelah Fase 3.
- Menggantikan Docker, mesin virtual, atau server produksi.
- Menjadi editor kode. Commit dan penyelesaian konflik Git tetap di editor; Bilikode hanya menampilkan status, clone, tarik (`--ff-only`), dan dorong.
- Mendukung macOS dan Linux.
- Memasang Android Studio, Android SDK, atau Visual Studio Build Tools. Bilikode hanya memeriksa dan memberi petunjuk.
- Mengirim data proyek atau statistik pemakaian ke internet.

## 6. Pengguna

**Utama:** pengembang yang mengelola belasan proyek di satu laptop, dengan campuran Nuxt, Tauri, PHP, dan Flutter.

**Berikutnya:** guru, siswa, dan pengembang pemula yang ingin mulai tanpa memasang alat satu per satu.

Contoh pemakaian:

1. **Membuka proyek lama.** Pengguna memilih `guru`. Bilikode memberi tahu bahwa Bun 1.2.15 belum ada, menampilkan ukuran unduhan, lalu memasang setelah disetujui. Proyek menyala dan alamatnya muncul.
2. **Port bentrok.** SiLajur sedang memakai 3001 saat NILAPOR dinyalakan. Bilikode menyebut proyek yang memakai port itu dan menawarkan port lain atau mematikan SiLajur.
3. **Proyek PHP baru.** Pengguna memilih PHP 8.4, menekan **Nyalakan**, lalu membuka `http://proyekku.localhost`.
4. **Disk penuh.** Pengguna melihat proyek dengan `target` terbesar, memeriksa daftarnya, lalu menghapus yang tidak diperlukan.

## 7. Fitur

Kode **W** wajib di fase tersebut, **S** sebaiknya ada.

### 7.1 Daftar proyek (Fase 1)

- **W** Memilih satu atau beberapa folder induk untuk dipindai. `node_modules`, `target`, `vendor`, `.git`, dan hasil build dilewati.
- **W** Mengenali jenis proyek dari berkasnya: Nuxt/Node, Tauri, Rust, Go, PHP/Laravel, Python, Flutter.
- **W** Satu proyek yang berisi beberapa aplikasi, seperti folder `docs` di dalam NILUJI, tampil sebagai satu bilik dengan beberapa bagian.
- **W** Mencari, menyaring menurut jenis dan status, serta menyembunyikan proyek.
- **S** Membuka folder proyek di Explorer dan VS Code.

### 7.2 Versi alat (Fase 1)

Bilikode membaca berkas yang sudah ada, dengan urutan prioritas dari atas:

| Alat | Sumber versi |
|---|---|
| Semua alat | Pilihan pengguna di Bilikode |
| Bun, npm, pnpm | `packageManager` di `package.json`, lalu jenis berkas kunci |
| Node | `.nvmrc`, `.node-version`, `engines.node` |
| Rust | `rust-toolchain.toml`, lalu `rust-version` sebagai batas minimum |
| Go | `toolchain` di `go.mod`, lalu baris `go` sebagai batas minimum |
| PHP | `config.platform.php`, lalu `require.php` di `composer.json` |
| Python | `.python-version`, lalu `requires-python` di `pyproject.toml` sebagai batas minimum |
| Flutter | `.fvmrc`, lalu `environment.flutter` di `pubspec.yaml` |

- **W** Asal versi selalu ditampilkan, misalnya "1.3.6 dari package.json".
- **W** Jika berkas tidak menyebut versi, sarankan versi stabil dan pasang di folder Bilikode.
- **W** Alat yang sudah ada di laptop tidak dipakai diam-diam. Pengguna boleh memilihnya, dan alat itu diberi label "di luar Bilikode".
- **W** Versi mengambang seperti `lts/*` diubah menjadi versi pasti saat pertama dipakai, lalu dikunci sampai pengguna memperbarui.
- **W** Jika ada dua berkas kunci, tampilkan peringatan dan ikuti `packageManager`. Tidak ada berkas yang dihapus.
- **W** Unduhan baru dimulai setelah pengguna melihat versi, ukuran, dan lokasi penyimpanannya.
- **W** Kemajuan unduhan ditampilkan, bisa dibatalkan, dan bisa dilanjutkan jika terputus.

### 7.3 Nyalakan dan Matikan (Fase 1)

- **W** Tombol menjalankan skrip milik proyek, misalnya `dev`. Pengguna bisa memilih skrip lain dari daftar.
- **W** Status: Padam, Menyiapkan, Menyala, Gagal.
- **W** Status "Menyala" baru tampil setelah port menjawab. Untuk skrip tanpa port, setelah prosesnya berjalan stabil.
- **W** Log langsung dengan pencarian, salin, dan bersihkan. Log disimpan di laptop dan dibatasi 10 MB per proyek.
- **W** **Matikan** menghentikan seluruh proses anak milik bilik itu saja.
- **W** Port diperiksa sebelum proyek dinyalakan. Jika bentrok, nama pemakainya ditampilkan.
- **W** Saat aplikasi ditutup, pengguna memilih: matikan semua bilik atau tetap jalan di baki sistem.
- **S** Tombol **Pasang paket** jika `node_modules` belum ada.

Port Nuxt diganti lewat variabel `PORT`. Untuk Tauri, ditambah `tauri dev --config` dengan alamat baru. Keduanya sudah terbukti di Fase 0 tanpa mengubah berkas proyek. Jika proyek mengunci port dengan cara lain, Bilikode menawarkan mematikan proyek yang bentrok.

### 7.4 Terminal bilik (Fase 1)

- **W** Membuka Windows Terminal atau PowerShell di folder proyek dengan versi alat yang benar.
- **W** Membuka VS Code lewat berkas `.code-workspace` di folder Bilikode, sehingga terminalnya memakai versi yang benar dan proyek tidak berubah.

### 7.5 PHP dan basis data (Fase 2)

- **W** PHP resmi untuk Windows, bisa beberapa versi berdampingan. Versi yang sudah tidak menerima perbaikan keamanan diberi peringatan.
- **W** Pengaturan `php.ini` dan ekstensi per proyek, disimpan di folder data Bilikode.
- **W** Composer mengikuti versi PHP proyek.
- **W** MariaDB versi dukungan jangka panjang. Satu server untuk setiap versi, dengan basis data dan akun terpisah per proyek.
- **W** Server basis data hanya menerima koneksi dari laptop itu sendiri.
- **W** Alamat `http://namaproyek.localhost`. Peramban umum mengarahkannya ke laptop sendiri, sehingga tidak perlu mengubah berkas `hosts` atau meminta hak admin.
- **W** Ekspor dan impor basis data.
- **S** Pengelola basis data lewat Adminer.
- **S** HTTPS lokal.

Akhiran `.test` seperti Laragon tidak dipakai karena membutuhkan perubahan berkas `hosts` dengan hak admin.

### 7.6 Python (Fase 2)

- **W** Beberapa versi Python berdampingan.
- **W** Setiap proyek memakai `.venv` di foldernya sendiri. Bilikode membuatnya hanya setelah pengguna setuju.
- **W** Memasang paket dari `requirements.txt` atau `pyproject.toml`.
- **W** Mengenali skrip umum seperti Django, Flask, dan FastAPI.

### 7.7 Flutter (Fase 3)

- **W** Flutter resmi, bisa beberapa versi berdampingan.
- **W** Pengguna boleh memilih SDK yang sudah ada, seperti `E:\website\android\flutter`, agar tidak mengunduh ulang. SDK itu diberi label "di luar Bilikode".
- **W** Menampilkan hasil `flutter doctor` dalam bahasa yang mudah dipahami.
- **W** Memilih perangkat: HP, emulator, Windows, atau Chrome.
- **W** Tombol hot reload dan hot restart.

### 7.8 Pemakaian disk (Fase 1 menampilkan, Fase 2 menghapus)

- **W** Ukuran `node_modules`, `target`, `vendor`, hasil build, alat terpasang, dan cache.
- **W** Hanya folder yang bisa dibuat ulang yang boleh dipilih untuk dihapus.
- **W** Konfirmasi memuat daftar lengkap, ukuran, dan cara membuatnya kembali.
- **W** Alat yang masih dipakai proyek tidak bisa dihapus, dan nama proyeknya ditampilkan.

## 8. Tampilan

Semua komponen memakai Nuxt UI, dan aplikasi tetap bisa dibuka tanpa internet.

| Halaman | Isi |
|---|---|
| **Bilik** | Daftar proyek, status, versi, port, dan tombol Nyalakan/Matikan |
| **Detail bilik** | Tab Ringkasan, Log, Alat, Lingkungan, dan Basis data |
| **Alat** | Versi terpasang, dipakai oleh siapa, ukuran, pasang, dan hapus |
| **Disk** | Pemakaian per proyek dan pembersihan |
| **Pengaturan** | Folder proyek, lokasi penyimpanan, tema, dan pembaruan |

- Warna utama hijau `#0F766E`, aksen kuning `#FBBF24`. Tersedia tema terang dan gelap.
- Huruf Geist untuk antarmuka dan Geist Mono untuk log, versi, dan alamat folder.
- Istilah tetap: **bilik**, **Nyalakan**, **Matikan**, **menyala**, **padam**.
- Status selalu ditulis dengan kata dan ikon, tidak hanya warna.
- Nilai yang mungkin rahasia di tab Lingkungan disembunyikan sampai pengguna memilih melihatnya.

Logo dan panduannya ada di [branding/PANDUAN-LOGO.md](branding/PANDUAN-LOGO.md).

## 9. Rancangan teknis

### 9.1 Sumber alat

Semua sumber di bawah sudah diperiksa pada 26 Desember 2026.

| Alat | Sumber | Cara |
|---|---|---|
| Node dan npm | nodejs.org | ZIP |
| Bun | Rilis GitHub resmi, sekitar 82 MB | ZIP |
| Go | go.dev, sekitar 75 sampai 80 MB | ZIP |
| PHP 7.4 sampai 8.6 | downloads.php.net, 25 sampai 38 MB | ZIP |
| Python 3.11 sampai 3.15 | Rilis GitHub `python-build-standalone`, 22 sampai 25 MB | TAR.GZ |
| Flutter | Penyimpanan rilis resmi Flutter | ZIP |
| MariaDB | downloads.mariadb.org | ZIP |
| Composer | getcomposer.org | PHAR |
| Caddy (alamat `.localhost`) | Rilis GitHub resmi, sekitar 18 MB | ZIP |
| Rust | `rustup` resmi | Dipasang di folder Bilikode, tidak menyentuh Rust yang sudah ada |

Satu fungsi umum menangani semua arsip: unduh, cocokkan SHA-256, ekstrak ke folder sementara, lalu pindahkan ke lokasi akhir. Unduhan yang gagal tidak meninggalkan alat setengah jadi.

**Mengapa tidak memakai mise?** Alat itu bisa mengelola banyak bahasa, tetapi menambah berkas unduhan sekitar 102 MB dan satu ketergantungan besar. Dukungan PHP-nya di Windows juga lewat plugin yang belum teruji. Mengunduh langsung dari sumber resmi lebih sederhana untuk jumlah alat yang tetap.

### 9.2 Cara isolasi bekerja

Setiap proses diberi `PATH` dan variabel sendiri saat dinyalakan. PATH Windows tidak diubah. Alat bilik ditempatkan paling depan, lalu diikuti PATH bawaan agar Git dan alat lain tetap tersedia.

Proses bilik dimasukkan ke satu Windows Job Object, sehingga seluruh proses anaknya bisa dihentikan bersama tanpa mencari berdasarkan nama.

### 9.3 Satu folder untuk semuanya

Saat pertama dibuka, Bilikode meminta pengguna memilih satu folder, misalnya `E:\Bilikode`. Lokasi yang disarankan adalah disk NTFS yang sama dengan proyek, karena Bun bisa menautkan paket dari cache tanpa menyalinnya. Tidak ada yang diunduh sebelum folder ini dipilih.

```text
E:\Bilikode\              dipilih pengguna
  alat\bun\1.3.6\         versi alat
  cache\bun\              cache paket, satu folder per alat
  cache\unduhan\          berkas unduhan sementara
  bilik\<id>\             php.ini, paket global, log
  basisdata\              data MariaDB
  sementara\              berkas sementara proses
```

Setiap proses bilik diberi variabel berikut, sehingga cache tidak jatuh ke `C:\Users`:

| Alat | Variabel |
|---|---|
| Bun | `BUN_INSTALL`, `BUN_INSTALL_CACHE_DIR` |
| npm | `npm_config_cache`, `npm_config_prefix` |
| pnpm dan Corepack | `PNPM_HOME`, `npm_config_store_dir`, `COREPACK_HOME` |
| Rust | `RUSTUP_HOME`, `CARGO_HOME` |
| Go | `GOROOT`, `GOPATH`, `GOMODCACHE`, `GOCACHE`, `GOENV`, `GOTOOLCHAIN=local` |
| Composer | `COMPOSER_HOME`, `COMPOSER_CACHE_DIR` |
| Python | `PIP_CACHE_DIR`, `PYTHONUSERBASE` |
| Flutter dan Dart | `PUB_CACHE` |
| Gradle | `GRADLE_USER_HOME` |
| Berkas sementara | `TEMP`, `TMP` |

Aturannya:

- Variabel hanya berlaku untuk proses bilik. Pengaturan Windows dan cache lama milik pengguna tidak diubah atau dihapus.
- Folder tujuan harus berada di disk NTFS lokal, bisa ditulis, dan bukan folder sistem atau folder proyek.
- Folder bisa dipindahkan lewat Pengaturan. Semua bilik dimatikan, isi disalin dan diperiksa, lalu lokasi diganti. Folder lama baru dihapus setelah pengguna setuju.
- Jika disk tujuan tidak tersambung, aplikasi memberi tahu dan tidak membuat folder pengganti di C.
- Saat aplikasi dicopot, folder ini tetap ada kecuali pengguna memilih menghapusnya. Basis data selalu disebut terpisah dalam konfirmasi.

**Yang tetap berada di luar folder:**

- program Bilikode, catatan kecil berisi lokasi folder pilihan, dan data tampilan WebView2;
- `node_modules`, `vendor`, `.venv`, dan `target`, karena berada di folder proyek;
- komponen Windows seperti Visual C++ dan Android SDK;
- berkas dari program pihak ketiga yang menulis langsung ke `AppData` tanpa bisa diatur. Alat yang ketahuan melakukannya dicatat dan ditampilkan di halaman Alat.

`APPDATA` dan `USERPROFILE` tidak dialihkan, karena bisa membuat Git, kunci SSH, dan akun pengguna tidak terbaca.

Berkas pengaturan ditulis ke salinan sementara dulu supaya tidak rusak saat laptop mati mendadak. SQLite baru dipertimbangkan jika data riwayat memang diperlukan.

### 9.4 Pembagian kode

- Antarmuka hanya mengirim ID proyek dan ID skrip. Alamat folder dan perintah ditentukan di sisi Rust.
- Pekerjaan disk, jaringan, dan proses berjalan di latar agar jendela tidak membeku.
- Modul Rust: `pindai`, `versi`, `unduh`, `proses`, `port`, `penjaga`, `basisdata`.

## 10. Keamanan dan keselamatan data

1. Aplikasi berjalan sebagai pengguna biasa, tanpa hak admin.
2. Skrip proyek hanya berjalan setelah tombolnya ditekan. Memindai folder tidak menjalankan kode apa pun.
3. Semua unduhan memakai HTTPS dan wajib lolos pemeriksaan SHA-256.
4. Ekstraksi menolak berkas yang mencoba keluar dari folder tujuan.
5. Penghapusan melewati satu fungsi penjaga. Fungsi ini menolak folder sistem, folder pengguna, folder induk proyek, dan sasaran yang berupa tautan.
6. `node_modules`, `target`, dan `vendor` dihapus permanen supaya ruang disk benar-benar kosong. Syaratnya, berkas kunci tersedia dan pengguna sudah menyetujui daftarnya. Penghapusan lain masuk ke Recycle Bin.
7. Basis data diekspor lebih dulu sebelum dihapus. Jika ekspor gagal, penghapusan dibatalkan.
8. Isi `.env` tidak disalin ke pengaturan, log Bilikode, atau laporan masalah.
9. Program di luar bilik tidak dimatikan otomatis. Bilikode hanya menyebut nama program dan port-nya.

## 11. Kebutuhan mutu

| Hal | Sasaran |
|---|---|
| Aplikasi siap dipakai | Kurang dari 3 detik |
| Memindai folder kerja pemilik | Kurang dari 5 detik, di luar hitungan ukuran disk |
| Log ramai | 1.000 baris per detik tanpa membuat jendela membeku |
| Setelah aplikasi berhenti mendadak | Proses bilik ikut berhenti dan status kembali benar saat dibuka |
| Tanpa internet | Semua proyek yang alatnya sudah terpasang tetap bisa menyala |

Angka di atas adalah sasaran dan perlu diukur di laptop sungguhan.

## 12. Fase pengerjaan

### Fase 0: uji kelayakan

Program kecil tanpa tampilan untuk membuktikan bagian yang paling berisiko:

- dua versi Bun menyala bersamaan;
- seluruh proses `tauri dev` berhenti bersih;
- port Nuxt dan Tauri bisa diganti tanpa mengubah berkas proyek;
- PHP melayani halaman lewat alamat `.localhost`;
- Flutter versi kedua berjalan berdampingan dengan yang sudah ada;
- VS Code menerima lingkungan bilik;
- cache setiap alat masuk ke folder pilihan, dibuktikan dengan membandingkan isi `C:\Users` sebelum dan sesudah pemasangan paket.

**Selesai jika** setiap butir punya hasil berhasil atau gagal yang tercatat, dan PRD diperbarui sesuai hasilnya.

### Fase 1: Node, Bun, Rust, dan Go

Daftar proyek, versi alat, Nyalakan/Matikan, log, port, terminal, dan tampilan pemakaian disk.

**Selesai jika** semua ukuran keberhasilan di bagian 3 terpenuhi.

### Fase 2: PHP, Python, dan pembersihan disk

PHP, Composer, Python, MariaDB, alamat `.localhost`, serta penghapusan yang aman.

**Selesai jika** dua proyek contoh dengan versi PHP berbeda dan dua proyek Python berbeda versi menyala bersamaan, dan basis datanya berhasil diekspor lalu dipulihkan.

### Fase 3: Flutter

Versi Flutter, pemeriksaan kesiapan, pilihan perangkat, dan hot reload.

**Selesai jika** satu proyek contoh berjalan di Windows dan di HP Android sungguhan.

### Fase 4: rilis

Pemasang Windows, pembaruan otomatis, situs dokumentasi, dan video panduan.

## 13. Pengujian

- **Uji otomatis Rust:** pembacaan versi, pemilihan port, penjaga penghapusan, ekstraksi, dan pemeriksaan SHA-256.
- **Uji proses:** menyalakan dan mematikan proses bertingkat, lalu memastikan tidak ada yang tertinggal.
- **Uji pada salinan:** pembersihan disk diuji dengan proyek contoh, bukan proyek asli.
- **Uji tampilan:** tema terang dan gelap, jendela kecil, serta navigasi papan ketik.
- **Sebelum rilis:** lint, typecheck, clippy, uji Rust, dan build pemasang harus lolos.

## 14. Risiko

| Risiko | Penanganan |
|---|---|
| Alamat unduhan resmi berubah | Setiap sumber dipisah dan diuji berkala. Alat yang sudah terpasang tetap berfungsi |
| Ada proyek yang port-nya tidak bisa diganti | Tawarkan mematikan proyek lain. Jangan mengubah berkas diam-diam |
| Antivirus memperlambat atau menahan alat baru | Tampilkan pesan jelas. Jangan mematikan antivirus |
| Windows SmartScreen memberi peringatan | Jelaskan di halaman unduhan sampai ada sertifikat |
| Ada alat yang tetap menulis ke C | Uji per alat di Fase 0, atur jika bisa, dan tampilkan dengan jujur jika tidak bisa |
| Rust dan alat lain terpasang dua kali | Tampilkan ukurannya. Pengguna boleh memilih alat yang sudah ada |
| Disk tujuan cepat penuh | Tampilkan ukuran sebelum mengunduh dan tolak jika ruang tidak cukup |
| PHP membutuhkan komponen Visual C++ yang belum ada | Periksa sebelum menyalakan dan arahkan ke pemasang resmi Microsoft |
| Kode server di Windows tidak mengenali alamat `.localhost` | Sediakan juga alamat `127.0.0.1` beserta port-nya |

Belum ditemukan proyek PHP atau Flutter di folder kerja pemilik. Fase 2 dan 3 perlu proyek contoh atau lokasi proyek dari pemilik.

## 15. Keputusan

### Sudah ditetapkan

- Nama Bilikode dan logo huruf B dengan penghuni yang mengintip.
- Aplikasi desktop Windows dengan Nuxt UI dan Tauri.
- Mendukung Rust, Go, Bun, npm, PHP, Python, dan Flutter dalam satu aplikasi.
- Semua alat, cache, dan data disimpan di satu folder yang dipilih pengguna.

### Ditetapkan saat pengerjaan 0.1.0

- Proyek baru dibuat dari nama dan stack, memakai pembuat proyek resmi masing-masing.
- GitHub memakai GitHub CLI; token tidak dibaca atau disimpan Bilikode.
- `pengaturan.json` hanya berisi letak folder dan disimpan di `%APPDATA%\com.narr07.bilikode`, karena lokasinya harus diketahui sebelum folder Bilikode dipilih.
- Versi alat diganti lewat berkas proyek, bukan lewat tombol di aplikasi.
- Ditunda setelah 0.1.0: MariaDB, alamat `.localhost` lewat Caddy, pilihan perangkat Flutter, tetap jalan di baki sistem, Yarn, dan Java.

### Usulan yang perlu disetujui

| Pertanyaan | Usulan |
|---|---|
| Folder untuk laptop ini? | `E:\Bilikode` |
| Apa yang dikerjakan lebih dulu? | Node, Bun, dan Rust karena semua proyek saat ini memakainya, ditambah Go karena cara pasangnya sama |
| Basis data apa yang dipakai? | MariaDB saja. MySQL ditambah jika ada proyek yang membutuhkannya |
| Dipakai sendiri atau dirilis umum? | Dipakai sendiri sampai Fase 2 stabil, lalu diputuskan |

Sebelum dirilis untuk umum, nama perlu dicek di PDKI dan logonya lewat pencarian gambar.
