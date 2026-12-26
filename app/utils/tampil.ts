import type { NamaAlat, Status } from '~/types/bilik'

export const ALAT: Record<NamaAlat, { label: string, ikon: string }> = {
  bun: { label: 'Bun', ikon: 'i-simple-icons-bun' },
  node: { label: 'Node', ikon: 'i-simple-icons-nodedotjs' },
  pnpm: { label: 'pnpm', ikon: 'i-simple-icons-pnpm' },
  rust: { label: 'Rust', ikon: 'i-simple-icons-rust' },
  go: { label: 'Go', ikon: 'i-simple-icons-go' },
  php: { label: 'PHP', ikon: 'i-simple-icons-php' },
  python: { label: 'Python', ikon: 'i-simple-icons-python' },
  flutter: { label: 'Flutter', ikon: 'i-simple-icons-flutter' },
}

export const STATUS: Record<Status, { label: string, ikon: string, warna: 'neutral' | 'warning' | 'success' | 'error' }> = {
  padam: { label: 'Padam', ikon: 'i-lucide-moon', warna: 'neutral' },
  menyiapkan: { label: 'Menyiapkan', ikon: 'i-lucide-loader-circle', warna: 'warning' },
  menyala: { label: 'Menyala', ikon: 'i-lucide-lamp', warna: 'success' },
  gagal: { label: 'Gagal', ikon: 'i-lucide-triangle-alert', warna: 'error' },
}

const angka = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 })
export const ukuran = (mb: number) => mb >= 1000 ? `${angka.format(mb / 1000)} GB` : `${angka.format(mb)} MB`
export const jumlahMb = (x: { mb: number | null }[]) => x.reduce((n, f) => n + (f.mb ?? 0), 0)
export const pesanGalat = (e: unknown) => e instanceof Error ? e.message : String(e)

export function lamaNyala(sejak: number, kini: number) {
  const menit = Math.max(0, Math.floor((kini - sejak) / 60000))
  if (menit < 1) return 'baru saja'
  return menit < 60 ? `${menit} menit` : `${Math.floor(menit / 60)} jam ${menit % 60} menit`
}
export const urlGithub = (repo: string) => `https://github.com/${repo}`
