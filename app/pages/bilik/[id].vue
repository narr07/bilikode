<script setup lang="ts">
const route = useRoute()
const { asli, cari, lokasi, buka } = useBilikode()
const toast = useToast()
const b = computed(() => cari(String(route.params.id)))
const tab = ref('ringkasan')
const skrip = ref(b.value?.skrip[0]?.nama)
const menghapus = ref(false)
const terlihat = ref<string[]>([])
const tabs = computed(() => [
  { label: 'Ringkasan', value: 'ringkasan', icon: 'i-lucide-info' },
  { label: 'Git', value: 'git', icon: 'i-lucide-git-branch' },
  { label: 'Log', value: 'log', icon: 'i-lucide-scroll-text' },
  { label: 'Paket', value: 'paket', icon: 'i-lucide-package' },
  { label: 'Alat', value: 'alat', icon: 'i-lucide-wrench' },
  { label: 'Lingkungan', value: 'lingkungan', icon: 'i-lucide-braces' },
  ...(b.value?.basisdata ? [{ label: 'Basis data', value: 'basisdata', icon: 'i-lucide-database' }] : []),
])
watch(() => b.value?.status, (s) => {
  if (s === 'menyiapkan') tab.value = 'log'
})
// Halaman bisa terbuka sebelum daftar proyek selesai dibaca.
watch(b, (x) => {
  skrip.value ??= x?.skrip[0]?.nama
})
async function bukaDi(di: 'terminal' | 'vscode' | 'folder') {
  try {
    await buka(String(route.params.id), di)
  }
  catch (e) {
    toast.add({ title: 'Tidak bisa dibuka', description: pesanGalat(e), color: 'error', icon: 'i-lucide-triangle-alert' })
  }
}
</script>

<template>
  <UDashboardPanel id="detail">
    <template #header>
      <UDashboardNavbar :title="b?.nama ?? 'Bilik tidak ditemukan'">
        <template #leading>
          <UButton to="/" icon="i-lucide-arrow-left" color="neutral" variant="ghost" aria-label="Kembali ke daftar bilik" />
        </template>
        <template v-if="b" #right>
          <UButton icon="i-lucide-terminal" label="Terminal" color="neutral" variant="ghost" @click="bukaDi('terminal')" />
          <UButton icon="i-lucide-code-xml" label="VS Code" color="neutral" variant="ghost" @click="bukaDi('vscode')" />
          <UButton icon="i-lucide-folder-open" label="Folder" color="neutral" variant="ghost" @click="bukaDi('folder')" />
          <UButton icon="i-lucide-trash-2" label="Hapus" color="error" variant="ghost" @click="menghapus = true" />
        </template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <UEmpty v-if="!b" icon="i-lucide-door-closed" title="Bilik ini tidak ada" description="Proyeknya mungkin sudah dipindah atau dihapus." :actions="[{ label: 'Lihat semua bilik', to: '/' }]" />
      <template v-if="b">
        <HapusProyek v-model:buka="menghapus" :bilik="b" />
        <div class="flex flex-wrap items-center gap-5">
          <PenghuniBilik :status="b.status" class="h-24" />
          <div class="min-w-0 flex-1 space-y-2">
            <LabelStatus :status="b.status" />
            <p class="truncate font-mono text-sm text-muted">{{ b.jalur }}</p>
            <p class="text-sm text-muted">{{ b.mb === null ? 'Menghitung ukuran folder' : `${ukuran(b.mb)} di laptop ini` }}</p>
            <AlamatBilik :bilik="b" />
          </div>
          <div class="flex items-center gap-2">
            <USelect v-model="skrip" :items="b.skrip.map(s => s.nama)" aria-label="Skrip yang dijalankan" class="w-40 font-mono" :disabled="b.status === 'menyala' || b.status === 'menyiapkan'" />
            <TombolDaya :bilik="b" :skrip="skrip" />
          </div>
        </div>
        <UAlert v-if="b.galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Bilik berhenti karena galat" :description="b.galat" />
        <UAlert v-if="b.peringatan" color="warning" variant="subtle" icon="i-lucide-circle-alert" title="Perlu dicek" :description="b.peringatan" />

        <UTabs v-model="tab" :items="tabs" :content="false" variant="link" />

        <GitBilik v-if="tab === 'git'" :bilik="b" />
        <PaketBilik v-else-if="tab === 'paket'" :key="b.id" :bilik="b" />
        <LogBilik v-else-if="tab === 'log'" :id="b.id" />

        <div v-else-if="tab === 'ringkasan'" class="grid gap-x-12 gap-y-8 lg:grid-cols-2">
          <section>
            <h2 class="mb-2 font-semibold text-highlighted">Skrip</h2>
            <dl class="divide-y divide-default">
              <div v-for="s in b.skrip" :key="s.nama" class="flex justify-between gap-4 py-2.5"><dt>{{ s.nama }}</dt><dd class="truncate font-mono text-sm text-muted">{{ s.perintah }}</dd></div>
            </dl>
          </section>
          <section>
            <h2 class="mb-2 font-semibold text-highlighted">Folder yang bisa dibuat ulang</h2>
            <dl class="divide-y divide-default">
              <div v-for="f in b.folder" :key="f.nama" class="flex justify-between gap-4 py-2.5"><dt class="font-mono text-sm">{{ f.nama }}</dt><dd class="text-muted">{{ f.mb === null ? 'belum dihitung' : ukuran(f.mb) }}</dd></div>
              <div v-if="!b.folder.length" class="py-2.5 text-muted">Tidak ada.</div>
            </dl>
          </section>
        </div>

        <div v-else-if="tab === 'alat'" class="divide-y divide-default">
          <div v-for="a in b.alat" :key="a.alat" class="flex items-center gap-4 py-3">
            <UIcon :name="ALAT[a.alat].ikon" class="size-6" />
            <div class="min-w-0 flex-1">
              <p class="font-medium text-highlighted">{{ ALAT[a.alat].label }} <span class="font-mono font-normal">{{ a.versi || 'bebas' }}</span></p>
              <p class="text-sm text-muted">{{ a.versi ? 'Versi dari' : 'Tidak ada versi di' }} {{ a.asal }}</p>
            </div>
            <p v-if="asli" class="text-sm text-muted">{{ a.terpasang ? `Memakai ${a.terpasang}` : 'Diunduh saat dinyalakan' }}</p>
          </div>
        </div>

        <div v-else-if="tab === 'lingkungan'">
          <p class="mb-3 max-w-prose text-sm text-muted">Hanya berlaku untuk bilik ini. Nilai rahasia tidak disalin ke log atau pengaturan.</p>
          <dl class="divide-y divide-default">
            <div v-for="e in b.lingkungan" :key="e.nama" class="flex items-center gap-4 py-2 font-mono text-sm">
              <dt class="w-72 shrink-0 truncate">{{ e.nama }}</dt>
              <dd class="min-w-0 flex-1 truncate text-muted">{{ e.nilai === null ? 'nilai tidak dibaca' : e.rahasia && !terlihat.includes(e.nama) ? '••••••••' : e.nilai }}</dd>
              <UButton
                v-if="e.rahasia && e.nilai !== null"
                :icon="terlihat.includes(e.nama) ? 'i-lucide-eye-off' : 'i-lucide-eye'"
                :aria-label="`${terlihat.includes(e.nama) ? 'Sembunyikan' : 'Lihat'} ${e.nama}`"
                color="neutral"
                variant="ghost"
                @click="terlihat = terlihat.includes(e.nama) ? terlihat.filter(n => n !== e.nama) : [...terlihat, e.nama]"
              />
            </div>
            <div v-if="!b.lingkungan.length" class="py-2.5 text-muted">Proyek ini tidak punya variabel khusus.</div>
          </dl>
          <p class="mt-6 text-sm text-muted">Paket global bilik ini disimpan di <span class="font-mono text-default">{{ lokasi }}\bilik\{{ b.id }}</span></p>
        </div>

        <div v-else-if="tab === 'basisdata' && b.basisdata" class="flex flex-wrap items-center gap-6">
          <div class="flex-1">
            <p class="font-medium text-highlighted">{{ b.basisdata.nama }}</p>
            <p class="text-sm text-muted">MariaDB, akun {{ b.basisdata.akun }}, {{ ukuran(b.basisdata.mb) }}</p>
          </div>
        </div>
      </template>
    </template>
  </UDashboardPanel>
</template>
