<script setup lang="ts">
const { bilik, alat, cache, ruangKosong, hapusFolder, hapusCache, hitungUkuran, muatDisk, memindai, pindai } = useBilikode()
const menghitung = ref(false)
// Folder baru muncul setelah paket dipasang, jadi daftar dibaca ulang saat halaman dibuka.
onMounted(async () => {
  menghitung.value = true
  try {
    while (memindai.value) await new Promise(r => setTimeout(r, 100))
    await pindai()
    await Promise.all([hitungUkuran(), muatDisk()])
  }
  finally {
    menghitung.value = false
  }
})
const dipilih = ref<string[]>([])
const konfirmasi = ref(false)
const toast = useToast()

const folder = computed(() => bilik.value
  .flatMap(b => b.folder.map(f => ({ kunci: `${b.id}|${f.nama}`, bilik: b.id, proyek: b.nama, nama: f.nama, mb: f.mb, hidup: b.status !== 'padam' && b.status !== 'gagal' })))
  .sort((a, z) => (z.mb ?? 0) - (a.mb ?? 0)))
const terbesar = computed(() => folder.value[0]?.mb || 1)
const pilihan = computed(() => folder.value.filter(f => dipilih.value.includes(f.kunci) && !f.hidup))
const ringkas = computed(() => [
  { nama: 'Folder proyek', mb: jumlahMb(folder.value), warna: 'bg-teal-600' },
  ...(cache.value.length ? [{ nama: 'Cache paket', mb: jumlahMb(cache.value), warna: 'bg-amber-400' }] : []),
  { nama: 'Alat', mb: jumlahMb(alat.value), warna: 'bg-zinc-500' },
])
const total = computed(() => jumlahMb(ringkas.value) || 1)

function pilih(k: string, v: boolean | 'indeterminate') {
  dipilih.value = v === true ? [...dipilih.value, k] : dipilih.value.filter(x => x !== k)
}
const menghapus = ref(false)
async function hapus() {
  menghapus.value = true
  const sebelum = jumlahMb(folder.value)
  try {
    const gagal = await hapusFolder(pilihan.value)
    const lega = sebelum - jumlahMb(folder.value)
    if (lega > 0) toast.add({ title: `${ukuran(lega)} dikosongkan`, icon: 'i-lucide-check', color: 'success' })
    if (gagal.length) toast.add({ title: `${gagal.length} folder tidak dihapus`, description: gagal.join(' '), icon: 'i-lucide-shield-alert', color: 'warning', duration: 0 })
  }
  catch (e) {
    toast.add({ title: 'Penghapusan gagal', description: pesanGalat(e), icon: 'i-lucide-triangle-alert', color: 'error' })
  }
  finally {
    menghapus.value = false
    dipilih.value = []
    konfirmasi.value = false
  }
}
const cacheDihapus = ref<{ nama: string, mb: number } | null>(null)
const bukaCache = computed({
  get: () => cacheDihapus.value !== null,
  set: (v) => {
    if (!v) cacheDihapus.value = null
  },
})
async function kosongkan() {
  if (!cacheDihapus.value) return
  menghapus.value = true
  try {
    await hapusCache(cacheDihapus.value.nama)
  }
  catch (e) {
    toast.add({ title: 'Cache tidak terhapus', description: pesanGalat(e), icon: 'i-lucide-triangle-alert', color: 'error' })
  }
  finally {
    menghapus.value = false
    cacheDihapus.value = null
  }
}
</script>

<template>
  <UDashboardPanel id="disk">
    <template #header>
      <UDashboardNavbar title="Disk">
        <template #leading><UDashboardSidebarCollapse /></template>
        <template #right>
          <UButton :label="pilihan.length ? `Hapus ${ukuran(jumlahMb(pilihan))}` : 'Hapus pilihan'" icon="i-lucide-trash-2" color="error" :disabled="!pilihan.length" @click="konfirmasi = true" />
        </template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <section>
        <p class="text-lg text-highlighted"><span class="font-semibold">{{ ukuran(total) }}</span> dipakai<template v-if="ruangKosong !== null">, {{ ukuran(ruangKosong) }} masih kosong</template></p>
        <p v-if="menghitung" class="mt-1 flex items-center gap-2 text-sm text-muted"><UIcon name="i-lucide-loader-circle" class="animate-spin" />Menghitung ukuran folder. Angkanya masih bertambah.</p>
        <div class="mt-4 flex h-3 gap-0.5 overflow-hidden rounded-full" aria-hidden="true">
          <div v-for="r in ringkas" :key="r.nama" :class="r.warna" :style="{ width: `${r.mb / total * 100}%` }" />
        </div>
        <ul class="mt-3 flex flex-wrap gap-x-6 gap-y-1 text-sm">
          <li v-for="r in ringkas" :key="r.nama" class="flex items-center gap-2"><span class="size-2.5 rounded-full" :class="r.warna" />{{ r.nama }} <span class="text-muted">{{ ukuran(r.mb) }}</span></li>
        </ul>
      </section>
      <section>
        <h2 class="font-semibold text-highlighted">Folder yang bisa dibuat ulang</h2>
        <p class="mb-3 max-w-prose text-sm text-muted">Kode Anda tidak termasuk. Folder ini dibuat lagi saat paket dipasang atau proyek dibangun.</p>
        <div class="divide-y divide-default">
          <div v-for="f in folder" :key="f.kunci" class="grid grid-cols-[1fr_minmax(6rem,14rem)_5rem] items-center gap-4 py-2.5">
            <UCheckbox
              :model-value="dipilih.includes(f.kunci) && !f.hidup"
              :disabled="f.hidup || f.mb === null"
              :label="f.proyek"
              :description="f.hidup ? `${f.nama}, matikan bilik dulu` : f.nama"
              :ui="{ description: 'font-mono text-xs' }"
              @update:model-value="pilih(f.kunci, $event)"
            />
            <div class="h-1.5 rounded-full bg-elevated" aria-hidden="true"><div class="h-full rounded-full bg-teal-600" :style="{ width: `${Math.max(1, (f.mb ?? 0) / terbesar * 100)}%` }" /></div>
            <span class="text-right text-sm">{{ f.mb === null ? '...' : ukuran(f.mb) }}</span>
          </div>
        </div>
      </section>
      <section v-if="cache.length">
        <h2 class="font-semibold text-highlighted">Cache paket</h2>
        <p class="mb-3 max-w-prose text-sm text-muted">Dipakai bersama semua bilik. Bila dihapus, paket diunduh lagi saat diperlukan.</p>
        <div class="divide-y divide-default">
          <div v-for="c in cache" :key="c.nama" class="flex items-center gap-4 py-1.5">
            <span class="flex-1">{{ c.nama }}</span>
            <span class="text-sm">{{ ukuran(c.mb) }}</span>
            <UButton icon="i-lucide-trash-2" color="neutral" variant="ghost" :aria-label="`Kosongkan cache ${c.nama}`" @click="cacheDihapus = c" />
          </div>
        </div>
      </section>
      <UModal v-model:open="bukaCache" :title="`Kosongkan cache ${cacheDihapus?.nama ?? ''}?`" description="Proyek yang sudah terpasang tetap berjalan. Pemasangan berikutnya perlu internet.">
        <template #footer>
          <UButton :label="`Kosongkan ${ukuran(cacheDihapus?.mb ?? 0)}`" color="error" :loading="menghapus" @click="kosongkan" />
          <UButton label="Batal" color="neutral" variant="ghost" @click="cacheDihapus = null" />
        </template>
      </UModal>
      <UModal v-model:open="konfirmasi" :title="`Hapus ${ukuran(jumlahMb(pilihan))}?`" description="Folder berikut dihapus permanen, tidak masuk Recycle Bin.">
        <template #body>
          <ul class="divide-y divide-default">
            <li v-for="f in pilihan" :key="f.kunci" class="flex justify-between gap-4 py-2"><span class="font-mono text-sm">{{ f.proyek }}\{{ f.nama }}</span><span class="text-muted">{{ ukuran(f.mb ?? 0) }}</span></li>
          </ul>
        </template>
        <template #footer>
          <UButton label="Hapus permanen" color="error" :loading="menghapus" @click="hapus" />
          <UButton label="Batal" color="neutral" variant="ghost" @click="konfirmasi = false" />
        </template>
      </UModal>
    </template>
  </UDashboardPanel>
</template>
