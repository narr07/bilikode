// Data contoh untuk menilai tampilan. Diganti data asli saat mesin Rust tersambung.
import type { AlatTerpasang, Bilik, NamaAlat, Paket, Repo, Stack } from '~/types/bilik'

const D = 'D:\\proyek\\'
const js = [
  { nama: 'dev', perintah: 'nuxt dev' },
  { nama: 'build', perintah: 'nuxt build' },
  { nama: 'lint', perintah: 'eslint .' },
]
const env = [
  { nama: 'NUXT_PUBLIC_SITE_URL', nilai: 'http://localhost:3000', rahasia: false },
  { nama: 'NUXT_SESSION_PASSWORD', nilai: 'contoh-bukan-kunci-asli', rahasia: true },
]

export function buatBilikContoh(): Bilik[] {
  const kini = Date.now()
  const daftar: Omit<Bilik, 'mb'>[] = [
    { id: 'toko-online', git: { cabang: 'main', perubahan: 3, depan: 0, belakang: 0, punya_hulu: true, github: 'contoh/toko-online' }, nama: 'toko-online', jalur: `${D}toko-online`, jenis: ['Nuxt'], status: 'menyala', port: 3000, sejak: kini - 47 * 60000, skrip: js, lingkungan: env,
      alat: [{ alat: 'bun', versi: '1.3.6', asal: 'package.json' }, { alat: 'node', versi: '24.19.0', asal: '.nvmrc' }], folder: [{ nama: 'node_modules', mb: 612 }, { nama: '.nuxt', mb: 48 }] },
    { id: 'api-kasir', git: { cabang: 'main', perubahan: 0, depan: 2, belakang: 0, punya_hulu: true, github: 'contoh/api-kasir' }, nama: 'api-kasir', jalur: `${D}api-kasir`, jenis: ['Go'], status: 'menyala', port: 8080, sejak: kini - 134 * 60000, skrip: [{ nama: 'jalankan', perintah: 'go run .' }, { nama: 'uji', perintah: 'go test ./...' }], lingkungan: [{ nama: 'PORT', nilai: '8080', rahasia: false }],
      alat: [{ alat: 'go', versi: '1.27.5', asal: 'go.mod' }], folder: [{ nama: 'bin', mb: 18 }] },
    { id: 'catatan-desktop', git: { cabang: 'fitur-ekspor', perubahan: 0, depan: 0, belakang: 0, punya_hulu: true, github: 'contoh/catatan-desktop' }, nama: 'catatan-desktop', jalur: `${D}catatan-desktop`, jenis: ['Tauri', 'Nuxt'], status: 'padam', port: 3000, sejak: null, skrip: [{ nama: 'desktop:dev', perintah: 'tauri dev' }, ...js], lingkungan: env,
      alat: [{ alat: 'bun', versi: '1.4.4', asal: 'package.json' }, { alat: 'rust', versi: '1.94.1', asal: 'rust-toolchain.toml' }], folder: [{ nama: 'src-tauri\\target', mb: 6840 }, { nama: 'node_modules', mb: 734 }] },
    { id: 'blog-lama', git: { cabang: 'main', perubahan: 0, depan: 0, belakang: 4, punya_hulu: true, github: 'contoh/blog-lama' }, nama: 'blog-lama', jalur: `${D}blog-lama`, jenis: ['Nuxt'], status: 'padam', port: 3001, sejak: null, skrip: js, lingkungan: env,
      alat: [{ alat: 'bun', versi: '1.2.15', asal: 'package.json' }], folder: [{ nama: 'node_modules', mb: 480 }] },
    { id: 'galeri-foto', nama: 'galeri-foto', jalur: `${D}galeri-foto`, jenis: ['Nuxt'], status: 'padam', port: 3002, sejak: null, skrip: js, lingkungan: env, peringatan: 'Ada pnpm-lock.yaml dan bun.lock sekaligus. Bilikode mengikuti pnpm dari package.json.',
      alat: [{ alat: 'pnpm', versi: '12.9.1', asal: 'package.json' }, { alat: 'node', versi: '24.19.0', asal: '.nvmrc' }], folder: [{ nama: 'node_modules', mb: 566 }] },
    { id: 'perpustakaan', nama: 'perpustakaan', jalur: `${D}perpustakaan`, jenis: ['PHP'], status: 'padam', port: 8000, sejak: null, skrip: [{ nama: 'layani', perintah: 'php artisan serve' }, { nama: 'migrasi', perintah: 'php artisan migrate' }], lingkungan: [{ nama: 'APP_ENV', nilai: 'local', rahasia: false }, { nama: 'DB_PASSWORD', nilai: 'contoh-bukan-kunci-asli', rahasia: true }],
      alat: [{ alat: 'php', versi: '8.4.29', asal: 'composer.json' }], folder: [{ nama: 'vendor', mb: 142 }], basisdata: { nama: 'perpustakaan', akun: 'perpustakaan', mb: 64 } },
    { id: 'rekap-nilai', nama: 'rekap-nilai', jalur: `${D}rekap-nilai`, jenis: ['Python'], status: 'padam', port: 5000, sejak: null, skrip: [{ nama: 'jalankan', perintah: 'python app.py' }], lingkungan: [],
      alat: [{ alat: 'python', versi: '3.14.11', asal: '.python-version' }], folder: [{ nama: '.venv', mb: 210 }] },
    { id: 'absensi-hp', nama: 'absensi-hp', jalur: `${D}absensi-hp`, jenis: ['Flutter'], status: 'padam', port: null, sejak: null, skrip: [{ nama: 'jalankan', perintah: 'flutter run' }], lingkungan: [],
      alat: [{ alat: 'flutter', versi: '3.50.4', asal: '.fvmrc' }], folder: [{ nama: 'build', mb: 1320 }, { nama: '.dart_tool', mb: 96 }] },
    { id: 'pengolah-csv', nama: 'pengolah-csv', jalur: `${D}pengolah-csv`, jenis: ['Rust'], status: 'gagal', port: null, sejak: null, galat: 'cargo run berhenti dengan kode 101. Baris terakhir log: berkas data.csv tidak ditemukan.', skrip: [{ nama: 'jalankan', perintah: 'cargo run' }], lingkungan: [],
      alat: [{ alat: 'rust', versi: '1.90.0', asal: 'Cargo.toml (minimum)' }], folder: [{ nama: 'target', mb: 1980 }] },
  ]
  // Kode sumber contoh dianggap 12 MB.
  return daftar.map(b => ({ ...b, mb: b.folder.reduce((n, f) => n + (f.mb ?? 0), 12) }))
}

export const buatAlatContoh = (): AlatTerpasang[] => [
  { alat: 'bun', versi: '1.4.4', mb: 118 },
  { alat: 'bun', versi: '1.3.6', mb: 112 },
  { alat: 'node', versi: '24.19.0', mb: 102 },
  { alat: 'pnpm', versi: '12.9.1', mb: 24 },
  { alat: 'rust', versi: '1.94.1', mb: 640 },
  { alat: 'rust', versi: '1.90.0', mb: 610 },
  { alat: 'go', versi: '1.27.5', mb: 262 },
  { alat: 'go', versi: '1.26.12', mb: 254 },
  { alat: 'php', versi: '8.4.29', mb: 86 },
  { alat: 'python', versi: '3.14.11', mb: 92 },
]

export const CACHE_CONTOH = [
  { nama: 'Bun', mb: 1240 },
  { nama: 'npm', mb: 310 },
  { nama: 'pnpm', mb: 820 },
  { nama: 'Cargo', mb: 1460 },
  { nama: 'Go', mb: 390 },
  { nama: 'Composer', mb: 58 },
]

/** Perkiraan ukuran unduhan (MB). */
export const UNDUHAN_CONTOH: Record<NamaAlat, number> = { bun: 40, node: 37, pnpm: 22, rust: 180, go: 79, php: 35, python: 23, flutter: 1875 }

export const RUANG_KOSONG_CONTOH = 64800

export const REPO_CONTOH: Repo[] = [
  { nama: 'contoh/toko-online', keterangan: 'Toko online sederhana', privat: true, arsip: false, diperbarui: '2026-12-25T10:00:00Z' },
  { nama: 'contoh/api-kasir', keterangan: 'API kasir dengan Go', privat: true, arsip: false, diperbarui: '2026-12-24T10:00:00Z' },
  { nama: 'contoh/kamus-daerah', keterangan: 'Kamus bahasa daerah', privat: false, arsip: false, diperbarui: '2026-12-02T10:00:00Z' },
  { nama: 'contoh/tugas-lama', keterangan: null, privat: false, arsip: true, diperbarui: '2025-06-11T10:00:00Z' },
]

export const STACK_CONTOH: Stack[] = [
  { id: 'nuxt', nama: 'Nuxt', kelompok: 'Web', keterangan: 'Aplikasi web dengan Vue', alat: ['bun', 'node'] },
  { id: 'nuxt-ui', nama: 'Nuxt UI', kelompok: 'Web', keterangan: 'Nuxt dengan komponen siap pakai', alat: ['bun', 'node'] },
  { id: 'next', nama: 'Next.js', kelompok: 'Web', keterangan: 'Aplikasi web dengan React dan Tailwind', alat: ['bun', 'node'] },
  { id: 'sveltekit', nama: 'SvelteKit', kelompok: 'Web', keterangan: 'Aplikasi web dengan Svelte', alat: ['bun', 'node'] },
  { id: 'react-router', nama: 'React Router', kelompok: 'Web', keterangan: 'React dengan rute dan server', alat: ['bun', 'node'] },
  { id: 'angular', nama: 'Angular', kelompok: 'Web', keterangan: 'Kerangka lengkap dari Google', alat: ['bun', 'node'] },
  { id: 'vue', nama: 'Vue', kelompok: 'Web', keterangan: 'Vite, Vue, dan TypeScript', alat: ['bun', 'node'] },
  { id: 'react', nama: 'React', kelompok: 'Web', keterangan: 'Vite, React, dan TypeScript', alat: ['bun', 'node'] },
  { id: 'svelte', nama: 'Svelte', kelompok: 'Web', keterangan: 'Vite, Svelte, dan TypeScript', alat: ['bun', 'node'] },
  { id: 'solid', nama: 'Solid', kelompok: 'Web', keterangan: 'Vite, Solid, dan TypeScript', alat: ['bun', 'node'] },
  { id: 'preact', nama: 'Preact', kelompok: 'Web', keterangan: 'Vite dan React versi ringan', alat: ['bun', 'node'] },
  { id: 'lit', nama: 'Lit', kelompok: 'Web', keterangan: 'Vite dan Web Components', alat: ['bun', 'node'] },
  { id: 'vanilla', nama: 'TypeScript', kelompok: 'Web', keterangan: 'Vite tanpa kerangka', alat: ['bun', 'node'] },
  { id: 'astro', nama: 'Astro', kelompok: 'Situs konten', keterangan: 'Situs cepat untuk konten', alat: ['bun', 'node'] },
  { id: 'astro-blog', nama: 'Astro Blog', kelompok: 'Situs konten', keterangan: 'Blog dengan Markdown dan RSS', alat: ['bun', 'node'] },
  { id: 'starlight', nama: 'Starlight', kelompok: 'Situs konten', keterangan: 'Dokumentasi dengan Astro', alat: ['bun', 'node'] },
  { id: 'nuxt-content', nama: 'Nuxt Content', kelompok: 'Situs konten', keterangan: 'Situs Markdown dengan Vue', alat: ['bun', 'node'] },
  { id: 'vitepress', nama: 'VitePress', kelompok: 'Situs konten', keterangan: 'Dokumentasi ringan dengan Vue', alat: ['bun', 'node'] },
  { id: 'docusaurus', nama: 'Docusaurus', kelompok: 'Situs konten', keterangan: 'Dokumentasi dan blog dengan React', alat: ['bun', 'node'] },
  { id: 'eleventy', nama: 'Eleventy', kelompok: 'Situs konten', keterangan: 'Situs statis sederhana', alat: ['bun', 'node'] },
  { id: 'bun', nama: 'Bun', kelompok: 'Server', keterangan: 'Server TypeScript tanpa kerangka', alat: ['bun'] },
  { id: 'hono', nama: 'Hono', kelompok: 'Server', keterangan: 'API kecil dan cepat', alat: ['bun'] },
  { id: 'elysia', nama: 'Elysia', kelompok: 'Server', keterangan: 'API dengan tipe otomatis', alat: ['bun'] },
  { id: 'express', nama: 'Express', kelompok: 'Server', keterangan: 'Kerangka Node paling umum', alat: ['bun', 'node'] },
  { id: 'fastify', nama: 'Fastify', kelompok: 'Server', keterangan: 'API Node yang cepat', alat: ['bun', 'node'] },
  { id: 'nest', nama: 'NestJS', kelompok: 'Server', keterangan: 'API Node berstruktur modul', alat: ['bun', 'node'] },
  { id: 'laravel', nama: 'Laravel', kelompok: 'Server', keterangan: 'Aplikasi web PHP dengan SQLite', alat: ['php'] },
  { id: 'symfony', nama: 'Symfony', kelompok: 'Server', keterangan: 'Kerangka PHP modular', alat: ['php'] },
  { id: 'codeigniter', nama: 'CodeIgniter', kelompok: 'Server', keterangan: 'Kerangka PHP ringan', alat: ['php'] },
  { id: 'slim', nama: 'Slim', kelompok: 'Server', keterangan: 'API PHP kecil', alat: ['php'] },
  { id: 'php', nama: 'PHP', kelompok: 'Server', keterangan: 'Halaman PHP tanpa kerangka', alat: ['php'] },
  { id: 'python', nama: 'Flask', kelompok: 'Server', keterangan: 'Server web Python kecil', alat: ['python'] },
  { id: 'fastapi', nama: 'FastAPI', kelompok: 'Server', keterangan: 'API Python dengan dokumentasi otomatis', alat: ['python'] },
  { id: 'django', nama: 'Django', kelompok: 'Server', keterangan: 'Kerangka Python lengkap', alat: ['python'] },
  { id: 'streamlit', nama: 'Streamlit', kelompok: 'Server', keterangan: 'Dasbor data dengan Python', alat: ['python'] },
  { id: 'go', nama: 'Go', kelompok: 'Server', keterangan: 'Server web dari pustaka bawaan', alat: ['go'] },
  { id: 'gin', nama: 'Gin', kelompok: 'Server', keterangan: 'API Go yang populer', alat: ['go'] },
  { id: 'echo', nama: 'Echo', kelompok: 'Server', keterangan: 'API Go yang ringkas', alat: ['go'] },
  { id: 'axum', nama: 'Axum', kelompok: 'Server', keterangan: 'API Rust dengan Tokio', alat: ['rust'] },
  { id: 'tauri', nama: 'Tauri Vue', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi desktop dengan Vue dan Rust', alat: ['bun', 'node', 'rust'] },
  { id: 'tauri-react', nama: 'Tauri React', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi desktop dengan React dan Rust', alat: ['bun', 'node', 'rust'] },
  { id: 'tauri-svelte', nama: 'Tauri Svelte', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi desktop dengan Svelte dan Rust', alat: ['bun', 'node', 'rust'] },
  { id: 'electron', nama: 'Electron', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi desktop dengan Vue dan Node', alat: ['bun', 'node'] },
  { id: 'flutter', nama: 'Flutter', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi Android, web, dan desktop', alat: ['flutter'] },
  { id: 'expo', nama: 'Expo', kelompok: 'Desktop dan HP', keterangan: 'Aplikasi HP dengan React Native', alat: ['bun', 'node'] },
  { id: 'wxt', nama: 'WXT', kelompok: 'Desktop dan HP', keterangan: 'Ekstensi Chrome, Edge, dan Firefox', alat: ['bun', 'node'] },
  { id: 'rust', nama: 'Rust', kelompok: 'Desktop dan HP', keterangan: 'Program baris perintah', alat: ['rust'] },
]

export const PAKET_CONTOH: Paket[] = [
  { sumber: 'npm', nama: 'nuxt', versi: '4.6.4', dev: false },
  { sumber: 'npm', nama: 'pinia', versi: '^3.0.4', dev: false },
  { sumber: 'npm', nama: 'eslint', versi: '^10.1.0', dev: true },
]
