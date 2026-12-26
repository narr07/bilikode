import { getVersion } from '@tauri-apps/api/app'
import { isTauri } from '@tauri-apps/api/core'
import { check, type Update } from '@tauri-apps/plugin-updater'

const update = shallowRef<Update | null>(null)
const versi = ref('')
const buka = ref(false)
const tahap = ref<'diam' | 'memeriksa' | 'mengunduh' | 'memasang'>('diam')
const progres = ref(0)
const galat = ref('')

function pesan(e: unknown) {
  const t = pesanGalat(e)
  if (/signature/i.test(t)) return 'Tanda tangan berkas pembaruan tidak cocok, jadi pembaruan dibatalkan.'
  if (/network|connect|dns|timed? ?out|request|fetch|release json/i.test(t)) return 'Server pembaruan tidak bisa dihubungi. Periksa internet, lalu coba lagi.'
  return t
}

/** Pembaruan bertanda tangan dari GitHub Releases. Tidak ada yang diunduh sebelum disetujui. */
export function usePembaruan() {
  /** `diam`: dipakai saat aplikasi dibuka, dialog hanya muncul bila ada versi baru. */
  async function cek(diam = false) {
    if (!isTauri() || tahap.value !== 'diam') return
    if (!diam) buka.value = true
    tahap.value = 'memeriksa'
    galat.value = ''
    try {
      update.value = await check({ timeout: 15_000 })
      if (update.value) buka.value = true
    }
    catch (e) {
      if (!diam) galat.value = pesan(e)
    }
    finally {
      tahap.value = 'diam'
    }
  }

  async function pasang() {
    if (!update.value || tahap.value !== 'diam') return
    galat.value = ''
    progres.value = 0
    tahap.value = 'mengunduh'
    let total = 0
    let selesai = 0
    try {
      await update.value.download((e) => {
        if (e.event === 'Started') total = e.data.contentLength ?? 0
        if (e.event === 'Progress') selesai += e.data.chunkLength
        progres.value = total ? Math.round(selesai / total * 100) : 0
      })
      tahap.value = 'memasang'
      await update.value.install()
    }
    catch (e) {
      galat.value = pesan(e)
      tahap.value = 'diam'
    }
  }

  async function siapkan() {
    if (!isTauri()) return
    versi.value = await getVersion()
    if (!import.meta.dev) await cek(true)
  }

  return { update, versi, buka, tahap, progres, galat, cek, pasang, siapkan }
}
