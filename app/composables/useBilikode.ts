// Satu-satunya pintu ke data aplikasi dan command Rust.
// Di peramban biasa (tanpa Tauri) semua isinya data contoh dan simulasi.
import { invoke, isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { CACHE_CONTOH, PAKET_CONTOH, REPO_CONTOH, STACK_CONTOH, RUANG_KOSONG_CONTOH, UNDUHAN_CONTOH, buatAlatContoh, buatBilikContoh } from '~/data/contoh'
import type { AlatKurang, AlatTerpasang, BarisLog, Bilik, NamaAlat, Paket, Repo, Stack, StatusGit, Tinjauan } from '~/types/bilik'

export type Halangan
  = { jenis: 'alat', bilik: string, skrip?: string, kurang: AlatKurang[] }
    | { jenis: 'port', bilik: string, skrip?: string, pemakai: string | null, port: number, usul: number | null }

interface Kebutuhan { alat: NamaAlat, minta: string }
type HasilNyala
  = { jenis: 'jalan', perintah: string }
    | { jenis: 'kurang', kurang: Kebutuhan[] }
    | { jenis: 'port', port: number, usul: number | null, pemakai: string | null }
type Kabar
  = { jenis: 'log', id: string, teks: string }
    | { jenis: 'menyala', id: string, port: number | null }
    | { jenis: 'berhenti', id: string, galat: string | null }

let mendengar = false
let mengukur = false

interface Pengaturan { lokasi: string | null, folder_proyek: string[] }
type ProyekAsli = Omit<Bilik, 'mb' | 'status' | 'sejak' | 'folder' | 'lingkungan'> & { folder: string[], lingkungan: string[] }

const jeda = (ms: number) => new Promise(r => setTimeout(r, ms))

export function useBilikode() {
  const asli = isTauri()
  const bilik = useState<Bilik[]>('bilik', () => asli ? [] : buatBilikContoh())
  const alat = useState<AlatTerpasang[]>('alat', () => asli ? [] : buatAlatContoh())
  const cache = useState('cache', () => asli ? [] : CACHE_CONTOH.map(c => ({ ...c })))
  const ruangKosong = useState<number | null>('ruang', () => asli ? null : RUANG_KOSONG_CONTOH)
  const lokasi = useState<string | null>('lokasi', () => asli ? null : 'E:\\Bilikode')
  const folderProyek = useState<string[]>('folder-proyek', () => asli ? [] : ['D:\\proyek'])
  const memindai = useState('memindai', () => false)
  const galatPindai = useState<string | null>('galat-pindai', () => null)
  const log = useState<Record<string, BarisLog[]>>('log', () => ({}))
  const halangan = useState<Halangan | null>('halangan', () => null)

  const cari = (id: string) => bilik.value.find(b => b.id === id)
  const terpasang = (a: NamaAlat, versi: string) => alat.value.some(x => x.alat === a && x.versi === versi)
  const pemakai = (a: NamaAlat, versi: string) => bilik.value.filter(b => b.alat.some(x => x.alat === a && (asli ? x.terpasang : x.versi) === versi))

  const hidup = (b?: Bilik) => b?.status === 'menyala' || b?.status === 'menyiapkan'

  function catat(id: string, teks: string, jenis: BarisLog['jenis'] = 'biasa') {
    const waktu = new Date().toLocaleTimeString('id-ID', { hour12: false }).replaceAll('.', ':')
    log.value[id] = [...(log.value[id] ?? []), { waktu, teks, jenis }].slice(-2000)
  }

  function pakai(p: Pengaturan) {
    lokasi.value = p.lokasi
    folderProyek.value = p.folder_proyek
  }

  async function segarkanGit(b: Bilik) {
    if (asli) b.git = await invoke<StatusGit | null>('status_git', { id: b.id })
  }

  /** Satu per satu di latar belakang supaya disk tidak kewalahan. */
  async function ukurProyek() {
    if (!asli || mengukur) return
    mengukur = true
    const gagal = new Set<string>()
    try {
      for (;;) {
        const b = bilik.value.find(x => x.mb === null && !gagal.has(x.id))
        if (!b) return
        const mb = await invoke<number>('ukuran_proyek', { id: b.id }).catch(() => null)
        if (mb === null) gagal.add(b.id)
        // Daftar bisa berganti selama menghitung, jadi biliknya dicari lagi.
        const kini = cari(b.id)
        if (kini) kini.mb = mb
      }
    }
    finally {
      mengukur = false
    }
  }

  /** `ukurUlang` membuang ukuran lama; tanpa itu hanya proyek baru yang dihitung. */
  async function pindai(ukurUlang = false) {
    if (!asli || memindai.value) return
    memindai.value = true
    galatPindai.value = null
    try {
      const lama = new Map(bilik.value.flatMap(b => b.folder.map(f => [`${b.id}|${f.nama}`, f.mb] as const)))
      const hasil = await invoke<ProyekAsli[]>('pindai_proyek')
      const sebelum = new Map(bilik.value.map(b => [b.id, b]))
      bilik.value = hasil.map(p => ({
        ...p,
        // Memindai ulang tidak mematikan bilik, jadi keadaannya dipertahankan.
        status: sebelum.get(p.id)?.status ?? 'padam',
        sejak: sebelum.get(p.id)?.sejak ?? null,
        galat: sebelum.get(p.id)?.galat,
        mb: ukurUlang ? null : sebelum.get(p.id)?.mb ?? null,
        port: (hidup(sebelum.get(p.id)) ? sebelum.get(p.id)?.port : null) ?? p.port,
        folder: p.folder.map(nama => ({ nama, mb: lama.get(`${p.id}|${nama}`) ?? null })),
        lingkungan: p.lingkungan.map(nama => ({ nama, nilai: null, rahasia: true })),
      }))
      // Kegagalan Git di satu proyek tidak boleh menghilangkan daftar.
      ukurProyek()
      await Promise.all(bilik.value.map(b => segarkanGit(b).catch((e) => {
        b.peringatan ??= `Status Git tidak terbaca: ${pesanGalat(e)}`
      })))
    }
    catch (e) {
      galatPindai.value = pesanGalat(e)
    }
    finally {
      memindai.value = false
    }
  }

  function terima(k: Kabar) {
    const b = cari(k.id)
    if (!b) return
    if (k.jenis === 'log') {
      catat(k.id, k.teks, /\b(error|galat|failed|panic)/i.test(k.teks) ? 'galat' : 'biasa')
    }
    else if (k.jenis === 'menyala') {
      b.status = 'menyala'
      b.sejak = Date.now()
      if (k.port) b.port = k.port
      catat(k.id, k.port ? `Siap di http://localhost:${k.port}` : 'Berjalan', 'baik')
    }
    else {
      b.status = k.galat ? 'gagal' : 'padam'
      b.galat = k.galat ?? undefined
      b.sejak = null
      catat(k.id, k.galat ?? 'Dimatikan. Semua proses bilik ini sudah berhenti.', k.galat ? 'galat' : 'biasa')
    }
  }

  async function muatAlat() {
    alat.value = await invoke<AlatTerpasang[]>('alat_terpasang')
  }
  async function muatDisk() {
    if (!asli || !lokasi.value) return
    const d = await invoke<{ kosong: number | null, cache: [string, number][] }>('keadaan_disk')
    ruangKosong.value = d.kosong
    cache.value = d.cache.map(([nama, mb]) => ({ nama, mb }))
  }

  async function mulai() {
    if (!asli) return
    if (!mendengar) {
      mendengar = true
      await listen<Kabar>('bilik', e => terima(e.payload))
    }
    pakai(await invoke<Pengaturan>('baca_pengaturan'))
    muatAlat()
    muatDisk()
    await pindai()
  }

  async function hitungUkuran() {
    if (!asli) return
    // Satu per satu supaya disk tidak kewalahan.
    for (const b of bilik.value) {
      if (b.folder.every(f => f.mb !== null)) continue
      const ukur = new Map(await invoke<[string, number][]>('ukuran_folder', { id: b.id }))
      for (const f of b.folder) f.mb = ukur.get(f.nama) ?? 0
    }
  }

  async function aturFolder(cara: 'pilih_lokasi' | 'tambah_folder' | 'lepas_folder', folder?: string) {
    if (!asli) return
    pakai(await invoke<Pengaturan>(cara, folder ? { folder } : undefined))
    if (cara === 'pilih_lokasi') await Promise.all([muatAlat(), muatDisk()])
    await pindai()
  }

  async function aksiGit(b: Bilik, aksi: 'git_ambil' | 'git_tarik' | 'git_dorong') {
    if (asli) await invoke(aksi, { id: b.id })
    else {
      await jeda(700)
      if (b.git && aksi === 'git_tarik') b.git.belakang = 0
      if (b.git && aksi === 'git_dorong') b.git.depan = 0
    }
    await segarkanGit(b)
  }

  const akunGithub = async () => asli ? invoke<string | null>('akun_github') : 'contoh'
  const masukGithub = async () => {
    if (asli) await invoke('masuk_github')
  }
  const daftarRepo = async () => asli ? invoke<Repo[]>('daftar_repo') : REPO_CONTOH
  async function klon(repo: string, folder: string) {
    if (!asli) {
      await jeda(900)
      return `${folder}\\${repo.split('/')[1]}`
    }
    const jalur = await invoke<string>('klon_repo', { repo, folder })
    await pindai()
    return jalur
  }

  /** Mencari versi dan ukuran unduhan di sumber resmi. */
  const rincikan = (kurang: Kebutuhan[]) => invoke<AlatKurang[]>('cari_alat', { kurang: kurang.map(k => [k.alat, k.minta]) })

  async function nyalakan(id: string, skrip?: string, port?: number) {
    const b = cari(id)
    if (!b || hidup(b)) return
    if (!asli) return nyalakanContoh(b, skrip, port)
    b.status = 'menyiapkan'
    b.galat = undefined
    try {
      const h = await invoke<HasilNyala>('nyalakan', { id, skrip, port })
      if (h.jenis === 'jalan') return catat(id, `$ ${h.perintah}`)
      if (h.jenis === 'port') halangan.value = { ...h, bilik: id, skrip }
      else halangan.value = { jenis: 'alat', bilik: id, skrip, kurang: await rincikan(h.kurang) }
      b.status = 'padam'
    }
    catch (e) {
      b.status = 'gagal'
      b.galat = pesanGalat(e)
      catat(id, b.galat, 'galat')
    }
  }

  async function nyalakanContoh(b: Bilik, skrip?: string, port?: number) {
    if (port) b.port = port
    const kurang = b.alat.filter(a => !terpasang(a.alat, a.versi))
    if (kurang.length) {
      halangan.value = { jenis: 'alat', bilik: b.id, skrip, kurang: kurang.map(a => ({ alat: a.alat, versi: a.versi, mb: UNDUHAN_CONTOH[a.alat] })) }
      return
    }
    const lain = b.port && bilik.value.find(x => x !== b && x.port === b.port && hidup(x))
    if (b.port && lain) {
      let usul = b.port + 1
      while (bilik.value.some(x => x.port === usul)) usul++
      halangan.value = { jenis: 'port', bilik: b.id, skrip, pemakai: lain.id, port: b.port, usul }
      return
    }
    const jalan = b.skrip.find(s => s.nama === skrip) ?? b.skrip[0]
    b.status = 'menyiapkan'
    b.galat = undefined
    catat(b.id, `$ ${jalan?.perintah ?? ''}`)
    await jeda(1600)
    if (b.status !== 'menyiapkan') return
    terima({ jenis: 'menyala', id: b.id, port: b.port })
  }

  /** Selesai setelah semua prosesnya benar-benar berhenti. */
  async function matikan(id: string) {
    if (!asli) return terima({ jenis: 'berhenti', id, galat: null })
    await invoke('matikan', { id })
    for (let i = 0; i < 50 && hidup(cari(id)); i++) await jeda(100)
  }

  async function pasang(daftar: AlatKurang[], kemajuan: (persen: number, tahap: string) => void, batal: () => boolean) {
    const total = jumlahMb(daftar) || 1
    let selesai = 0
    for (const d of daftar) {
      const kabar = (p: number, tahap: string) => kemajuan((selesai + d.mb * p / 100) / total * 100, `${tahap} ${ALAT[d.alat].label}`)
      if (asli) {
        const lepas = await listen<{ alat: NamaAlat, tahap: string, persen: number }>('pasang', e => kabar(e.payload.persen, e.payload.tahap))
        try {
          await invoke('pasang_alat', { alat: d.alat, versi: d.versi })
        }
        catch (e) {
          if (batal()) return false
          throw e
        }
        finally {
          lepas()
        }
      }
      else {
        for (let p = 0; p <= 100; p += 4) {
          if (batal()) return false
          kabar(p, 'Mengunduh')
          await jeda(40)
        }
        if (!terpasang(d.alat, d.versi)) alat.value.push({ ...d })
      }
      selesai += d.mb
    }
    if (asli) {
      await pindai()
      muatAlat()
      muatDisk()
    }
    return true
  }
  const batalPasang = async () => {
    if (asli) await invoke('batal_pasang')
  }

  async function buka(id: string, di: 'terminal' | 'vscode' | 'folder' | 'peramban') {
    if (asli) return invoke('buka', { id, di })
    const port = cari(id)?.port
    if (di === 'peramban' && port) window.open(`http://localhost:${port}`)
    else throw new Error('Tersedia di aplikasi desktop, bukan di pratinjau ini.')
  }
  async function bukaRepo(repo: string) {
    if (asli) await invoke('buka_repo', { repo })
    else window.open(urlGithub(repo))
  }

  async function hapusAlat(a: AlatTerpasang) {
    if (asli) {
      await invoke('hapus_alat', { alat: a.alat, versi: a.versi })
      muatDisk()
    }
    alat.value = alat.value.filter(x => x.alat !== a.alat || x.versi !== a.versi)
  }
  /** Mengembalikan pesan untuk folder yang tidak terhapus. */
  async function hapusFolder(pilihan: { bilik: string, nama: string, mb: number | null }[]) {
    const gagal = asli ? await invoke<[string, string, string][]>('hapus_folder', { pilihan: pilihan.map(p => [p.bilik, p.nama]) }) : []
    for (const p of pilihan) {
      const b = cari(p.bilik)
      if (!b || gagal.some(g => g[0] === p.bilik && g[1] === p.nama)) continue
      b.folder = b.folder.filter(f => f.nama !== p.nama)
      if (b.mb !== null) b.mb = Math.max(0, b.mb - (p.mb ?? 0))
    }
    if (asli) await muatDisk()
    else if (ruangKosong.value !== null) ruangKosong.value += jumlahMb(pilihan)
    return gagal.map(g => `${cari(g[0])?.nama ?? ''}: ${g[2]}`)
  }
  const tinjauHapus = async (b: Bilik): Promise<Tinjauan> => asli
    ? invoke<Tinjauan>('tinjau_hapus', { id: b.id })
    : { mb: b.mb ?? 0, bilik_mb: 3, cache: CACHE_CONTOH.slice(0, 1).map(c => [c.nama, c.mb]), belum_aman: b.git?.perubahan ? [`${b.git.perubahan} berkas diubah atau baru dan belum di-commit.`] : [], data_aplikasi: [] }
  /** Mengembalikan catatan untuk bagian yang tersisa. */
  async function hapusProyek(b: Bilik, nama: string, permanen: boolean, ikutCache: string[]) {
    if (hidup(b)) await matikan(b.id)
    const sisa = asli ? await invoke<string[]>('hapus_proyek', { id: b.id, nama, permanen, cache: ikutCache }) : []
    bilik.value = bilik.value.filter(x => x.id !== b.id)
    log.value = Object.fromEntries(Object.entries(log.value).filter(([id]) => id !== b.id))
    if (asli) muatDisk()
    else cache.value = cache.value.filter(c => !ikutCache.includes(c.nama))
    return sisa
  }
  async function hapusCache(nama: string) {
    if (asli) {
      await invoke('hapus_cache', { nama })
      return muatDisk()
    }
    cache.value = cache.value.filter(c => c.nama !== nama)
  }

  const daftarPaket = async (b: Bilik) => asli
    ? invoke<{ sumber: string[], paket: Paket[] }>('daftar_paket', { id: b.id })
    : { sumber: ['npm'], paket: PAKET_CONTOH }
  async function ubahPaket(b: Bilik, sumber: string, nama: string[], dev: boolean, hapus: boolean) {
    if (!asli) throw new Error('Paket hanya bisa diubah di aplikasi desktop.')
    await invoke('ubah_paket', { id: b.id, sumber, nama, dev, hapus })
    b.mb = null
    await pindai()
  }

  const daftarStack = async () => asli ? invoke<Stack[]>('daftar_stack') : STACK_CONTOH
  const alatStack = async (stack: string) => {
    if (!asli) return []
    const kurang = await invoke<Kebutuhan[]>('kebutuhan_stack', { stack })
    return kurang.length ? rincikan(kurang) : []
  }
  /** Mengembalikan id bilik yang baru dibuat. */
  async function buatProyek(stack: string, nama: string, folder: string, baris: (teks: string) => void) {
    if (!asli) throw new Error('Membuat proyek hanya tersedia di aplikasi desktop.')
    const lepas = await listen<string>('buat', e => baris(e.payload))
    try {
      const id = await invoke<string>('buat_proyek', { stack, nama, folder })
      await pindai()
      return id
    }
    finally {
      lepas()
    }
  }

  return { asli, memindai, galatPindai, mulai, pindai, hitungUkuran, aturFolder, aksiGit, akunGithub, masukGithub, daftarRepo, klon, bilik, alat, cache, ruangKosong, lokasi, folderProyek, log, halangan, cari, terpasang, pemakai, nyalakan, matikan, pasang, batalPasang, buka, bukaRepo, hapusAlat, hapusFolder, tinjauHapus, hapusProyek, hapusCache, muatDisk, daftarPaket, ubahPaket, daftarStack, alatStack, buatProyek }
}
