export type NamaAlat = 'bun' | 'node' | 'pnpm' | 'rust' | 'go' | 'php' | 'python' | 'flutter'
export type Jenis = 'Nuxt' | 'Next.js' | 'Astro' | 'SvelteKit' | 'Angular' | 'Electron' | 'Expo' | 'Node' | 'Tauri' | 'Rust' | 'Go' | 'PHP' | 'Python' | 'Flutter'
export type Status = 'padam' | 'menyiapkan' | 'menyala' | 'gagal'

export interface VersiAlat {
  alat: NamaAlat
  /** Kosong bila proyek tidak menyebut versi. */
  versi: string
  /** Dari mana versi ini diketahui, mis. "package.json". */
  asal: string
  /** Versi terpasang yang akan dipakai. */
  terpasang?: string | null
}

export interface Folder {
  nama: string
  /** Kosong selama ukurannya masih dihitung. */
  mb: number | null
}

export interface StatusGit {
  cabang: string
  perubahan: number
  depan: number
  belakang: number
  punya_hulu: boolean
  /** "pemilik/repo" bila tersambung ke GitHub. */
  github: string | null
}

export interface Repo {
  nama: string
  keterangan: string | null
  privat: boolean
  arsip: boolean
  diperbarui: string | null
}

export interface Bilik {
  id: string
  nama: string
  jalur: string
  /** Ukuran seluruh folder proyek. Kosong selama masih dihitung. */
  mb: number | null
  jenis: Jenis[]
  status: Status
  port: number | null
  alat: VersiAlat[]
  skrip: { nama: string, perintah: string }[]
  /** Waktu mulai menyala (ms). */
  sejak: number | null
  peringatan?: string
  galat?: string
  /** Folder yang bisa dibuat ulang. */
  folder: Folder[]
  lingkungan: { nama: string, nilai: string | null, rahasia: boolean }[]
  git?: StatusGit | null
  basisdata?: { nama: string, akun: string, mb: number }
}

export interface AlatTerpasang {
  alat: NamaAlat
  versi: string
  mb: number
}

/** Isi yang akan hilang bila proyek dihapus. */
export interface Tinjauan {
  mb: number
  bilik_mb: number
  cache: [nama: string, mb: number][]
  belum_aman: string[]
  data_aplikasi: string[]
}

export interface Paket {
  sumber: string
  nama: string
  versi: string
  dev: boolean
}

export interface Stack {
  id: string
  nama: string
  kelompok: string
  keterangan: string
  alat: NamaAlat[]
}

export interface AlatKurang {
  alat: NamaAlat
  versi: string
  mb: number
}

export interface BarisLog {
  waktu: string
  teks: string
  jenis: 'biasa' | 'baik' | 'galat'
}
