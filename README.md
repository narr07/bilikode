# Bilikode

Satu proyek, satu bilik. Aplikasi desktop Windows untuk menjalankan banyak proyek dengan versi alat yang terpisah.

- Membaca versi Bun, Node, pnpm, Rust, Go, PHP, Python, dan Flutter dari berkas proyek.
- Mengunduh versi yang belum ada dari sumber resmi dan mencocokkan SHA-256-nya.
- Menyalakan dan mematikan proyek beserta semua proses turunannya, dengan log per proyek.
- Membuat proyek baru dari nama dan stack.
- Menampilkan status Git, serta clone, tarik, dan dorong lewat GitHub CLI.
- Menghapus folder yang bisa dibuat ulang tanpa menyentuh berkas yang dilacak Git.
- Menghapus satu proyek sampai bersih, termasuk paket, data bilik, dan cache.

Alat, cache, dan paket global disimpan di satu folder pilihan Anda. PATH Windows tidak diubah.

Situs, panduan, dan unduhan: https://bilikode.permadi.dev

## Batasan

- Bilikode memisahkan versi dan proses, bukan kotak pasir keamanan. Kode proyek berjalan dengan hak akun Anda.
- Proyek Rust dan Tauri memerlukan Visual Studio Build Tools.
- Installer belum ditandatangani sertifikat, sehingga SmartScreen menampilkan peringatan.
- Basis data, Java, dan Yarn belum didukung.

## Mengembangkan

Perlu Bun, Rust, dan Visual Studio Build Tools.

```bash
bun install
bun run desktop:dev      # aplikasi
bun run dev              # tampilan saja, memakai data contoh
bun run lint
bun run typecheck
bun run test:rust
bun run clippy
bun run desktop:build    # installer
```

`cargo test --manifest-path src-tauri/Cargo.toml -- --ignored` memeriksa sumber unduhan resmi dan memerlukan internet.

Situs ada di `website/`. Rancangan ada di [PRD.md](PRD.md), hasil uji teknis di [HASIL-UJI-KELAYAKAN.md](HASIL-UJI-KELAYAKAN.md), dan logo di [branding/](branding/PANDUAN-LOGO.md).

## Merilis

1. Samakan versi di `package.json`, `src-tauri/tauri.conf.json`, dan `src-tauri/Cargo.toml`.
2. Tambahkan bagian `## x.y.z` di `CHANGELOG.md`.
3. Dorong tag `vx.y.z`. GitHub Actions menguji, membangun, menandatangani, dan menerbitkan installernya.

## Lisensi

MIT. Kerangka awal memakai [Nuxtor](https://github.com/NicolaSpadari/nuxtor) (MIT).
