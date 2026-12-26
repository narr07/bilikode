<script setup lang="ts">
import type { TableColumn } from '@nuxt/ui'
import type { Bilik } from '~/types/bilik'

const { asli, bilik, folderProyek, memindai, galatPindai, pindai } = useBilikode()
const baru = ref(false)
const cari = ref('')
const jenis = ref('Semua jenis')
const kini = useState('kini', () => Date.now())
let detak: ReturnType<typeof setInterval>
onMounted(() => {
  detak = setInterval(() => {
    kini.value = Date.now()
  }, 30000)
})
onUnmounted(() => clearInterval(detak))

const pilihanJenis = computed(() => ['Semua jenis', ...new Set(bilik.value.flatMap(b => b.jenis))])
const cocok = computed(() => bilik.value.filter(b =>
  b.nama.toLowerCase().includes(cari.value.toLowerCase()) && (jenis.value === 'Semua jenis' || b.jenis.some(j => j === jenis.value))))
const hidup = computed(() => cocok.value.filter(b => b.status === 'menyala' || b.status === 'menyiapkan'))
const lainnya = computed(() => cocok.value.filter(b => !hidup.value.includes(b)))
const total = computed(() => jumlahMb(lainnya.value))
const menghitung = computed(() => lainnya.value.some(b => b.mb === null))
const barisId = (b: Bilik) => b.id
const kolom: TableColumn<Bilik>[] = [
  { accessorKey: 'nama', header: 'Proyek' },
  { id: 'git', header: 'Git' },
  { id: 'alat', header: 'Alat' },
  { accessorKey: 'mb', header: 'Ukuran' },
  { accessorKey: 'port', header: 'Port' },
  { accessorKey: 'status', header: 'Status' },
  { id: 'aksi', header: '' },
]
</script>

<template>
  <UDashboardPanel id="bilik">
    <template #header>
      <UDashboardNavbar title="Bilik">
        <template #leading><UDashboardSidebarCollapse /></template>
        <template #right>
          <UButton v-if="asli" icon="i-lucide-refresh-cw" label="Pindai ulang" color="neutral" variant="ghost" :loading="memindai" @click="pindai(true)" />
          <UInput v-model="cari" icon="i-lucide-search" placeholder="Cari proyek" aria-label="Cari proyek" class="w-56" />
          <USelect v-model="jenis" :items="pilihanJenis" aria-label="Saring jenis" class="w-36" />
          <UButton icon="i-lucide-plus" label="Proyek baru" @click="baru = true" />
        </template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <ProyekBaru v-model:buka="baru" />
      <UAlert v-if="galatPindai" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Folder proyek tidak bisa dibaca" :description="galatPindai" :actions="[{ label: 'Buka Pengaturan', to: '/pengaturan', color: 'neutral', variant: 'subtle' }]" />
      <div v-if="memindai && !bilik.length" class="space-y-3" aria-label="Membaca proyek"><USkeleton v-for="n in 6" :key="n" class="h-14" /></div>
      <section v-if="hidup.length" aria-labelledby="judul-hidup">
        <h2 id="judul-hidup" class="mb-3 font-semibold text-highlighted">Sedang menyala</h2>
        <div class="grid gap-4 [grid-template-columns:repeat(auto-fill,minmax(19rem,1fr))]">
          <UCard v-for="b in hidup" :key="b.id" :ui="{ body: 'flex gap-4 sm:p-4' }">
            <PenghuniBilik :status="b.status" class="h-20" />
            <div class="flex min-w-0 flex-1 flex-col">
              <ULink :to="`/bilik/${b.id}`" class="truncate font-semibold text-highlighted">{{ b.nama }}</ULink>
              <p class="text-sm text-muted">
                {{ b.status === 'menyiapkan' ? 'Menyiapkan' : `Menyala ${lamaNyala(b.sejak ?? kini, kini)}` }}{{ b.mb === null ? '' : `, ${ukuran(b.mb)}` }}
              </p>
              <div class="mt-auto flex items-center gap-2 pt-3">
                <AlamatBilik :bilik="b" />
                <TombolDaya :bilik="b" ringkas class="ml-auto" />
              </div>
            </div>
          </UCard>
        </div>
      </section>

      <section v-if="lainnya.length" aria-labelledby="judul-lain">
        <h2 id="judul-lain" class="mb-3 font-semibold text-highlighted">{{ hidup.length ? 'Proyek lain' : 'Semua proyek' }} <span class="ms-1 text-sm font-normal text-muted">{{ lainnya.length }} proyek, {{ ukuran(total) }}{{ menghitung ? ', masih menghitung' : '' }}</span></h2>
        <UTable :data="lainnya" :columns="kolom" :get-row-id="barisId" class="rounded-lg border border-default" :ui="{ td: 'py-3', th: 'py-2.5' }">
          <template #nama-cell="{ row }">
            <div class="flex items-center gap-3">
              <PenghuniBilik :status="row.original.status" class="h-9" />
              <div class="min-w-0">
                <ULink :to="`/bilik/${row.original.id}`" class="font-medium text-highlighted">{{ row.original.nama }}</ULink>
                <p class="flex items-center gap-1.5 text-sm text-muted">
                  {{ row.original.jenis.join(', ') }}
                  <UTooltip v-if="row.original.peringatan" :text="row.original.peringatan">
                    <UIcon name="i-lucide-circle-alert" class="size-4 text-warning" :aria-label="row.original.peringatan" />
                  </UTooltip>
                </p>
              </div>
            </div>
          </template>
          <template #git-cell="{ row }"><RingkasGit :git="row.original.git" /></template>
          <template #alat-cell="{ row }">
            <div class="flex flex-wrap gap-1.5"><LabelAlat v-for="a in row.original.alat" :key="a.alat" :alat="a" /></div>
          </template>
          <template #mb-header="{ column }">
            <UButton label="Ukuran" color="neutral" variant="ghost" class="-mx-2.5 font-semibold text-highlighted" :trailing-icon="column.getIsSorted() === 'desc' ? 'i-lucide-arrow-down' : column.getIsSorted() === 'asc' ? 'i-lucide-arrow-up' : 'i-lucide-arrow-up-down'" aria-label="Urutkan menurut ukuran" @click="column.toggleSorting(column.getIsSorted() !== 'desc')" />
          </template>
          <template #mb-cell="{ row }"><span class="whitespace-nowrap">{{ row.original.mb === null ? '...' : ukuran(row.original.mb) }}</span></template>
          <template #port-cell="{ row }"><span class="font-mono">{{ row.original.port ?? '-' }}</span></template>
          <template #status-cell="{ row }"><LabelStatus :status="row.original.status" /></template>
          <template #aksi-cell="{ row }"><div class="flex justify-end"><TombolDaya :bilik="row.original" ringkas /></div></template>
        </UTable>
      </section>

      <UEmpty v-if="!cocok.length && !memindai" icon="i-lucide-search-x" title="Tidak ada proyek yang cocok" :description="`Dicari di ${folderProyek.join(', ')}.`" :actions="[{ label: 'Hapus saringan', color: 'neutral', variant: 'subtle', onClick: () => { cari = ''; jenis = 'Semua jenis' } }]" />
    </template>
  </UDashboardPanel>
</template>
