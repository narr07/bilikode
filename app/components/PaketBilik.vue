<script setup lang="ts">
import type { Bilik, Paket } from '~/types/bilik'

const props = defineProps<{ bilik: Bilik }>()
const { daftarPaket, ubahPaket, log } = useBilikode()
const toast = useToast()
const sumber = ref<string[]>([])
const paket = ref<Paket[]>([])
const memuat = ref(true)
const sibuk = ref<string | null>(null)
const galat = ref<string | null>(null)
const dihapus = ref<Paket | null>(null)
const cari = ref('')
const form = reactive({ nama: '', sumber: '', dev: false })

const CONTOH: Record<string, string> = { 'npm': 'pinia @vueuse/core', 'Composer': 'laravel/sanctum', 'pip': 'requests', 'Go': 'github.com/google/uuid', 'Cargo': 'serde', 'pub.dev': 'http' }
const adaDev = computed(() => !['pip', 'Go'].includes(form.sumber))
const terlihat = computed(() => paket.value.filter(p => p.nama.toLowerCase().includes(cari.value.toLowerCase())))
const barisAkhir = computed(() => log.value[props.bilik.id]?.at(-1)?.teks)
const bukaHapus = computed({
  get: () => dihapus.value !== null,
  set: (v) => {
    if (!v) dihapus.value = null
  },
})

async function muat() {
  try {
    const d = await daftarPaket(props.bilik)
    sumber.value = d.sumber
    paket.value = d.paket
    if (!d.sumber.includes(form.sumber)) form.sumber = d.sumber[0] ?? ''
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    memuat.value = false
  }
}
onMounted(muat)

async function ubah(asal: string, nama: string[], dev: boolean, hapus: boolean) {
  sibuk.value = `${hapus ? 'Menghapus' : 'Memasang'} ${nama.join(', ')}`
  galat.value = null
  dihapus.value = null
  try {
    await ubahPaket(props.bilik, asal, nama, dev, hapus)
    toast.add({ title: `${nama.join(', ')} ${hapus ? 'dihapus' : 'terpasang'}`, icon: 'i-lucide-check', color: 'success' })
    if (!hapus) form.nama = ''
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    sibuk.value = null
    await muat()
  }
}
function tambah() {
  const nama = form.nama.split(/[\s,]+/).filter(Boolean)
  if (nama.length && !sibuk.value) ubah(form.sumber, nama, adaDev.value && form.dev, false)
}
</script>

<template>
  <div v-if="memuat" class="space-y-3" aria-label="Membaca paket"><USkeleton v-for="n in 4" :key="n" class="h-10" /></div>
  <UEmpty v-else-if="!sumber.length" icon="i-lucide-package" title="Proyek ini belum punya berkas paket" description="Bilikode mengenali package.json, composer.json, requirements.txt, go.mod, Cargo.toml, dan pubspec.yaml." />
  <div v-else class="space-y-6">
    <form class="flex flex-wrap items-end gap-3" @submit.prevent="tambah">
      <UFormField label="Tambah paket" class="min-w-64 flex-1">
        <UInput v-model="form.nama" :placeholder="CONTOH[form.sumber]" class="w-full font-mono" autocomplete="off" :disabled="!!sibuk" />
      </UFormField>
      <USelect v-if="sumber.length > 1" v-model="form.sumber" :items="sumber" aria-label="Sumber paket" class="w-32" :disabled="!!sibuk" />
      <UCheckbox v-if="adaDev" v-model="form.dev" label="Hanya untuk pengembangan" class="pb-1.5" :disabled="!!sibuk" />
      <UButton type="submit" label="Pasang" icon="i-lucide-plus" :disabled="!form.nama.trim()" :loading="!!sibuk" />
    </form>
    <p v-if="sibuk" class="truncate text-sm text-muted" aria-live="polite">{{ sibuk }}. <span class="font-mono">{{ barisAkhir }}</span></p>
    <UAlert v-if="galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Paket tidak berubah" :description="`${galat} Rinciannya ada di tab Log.`" />
    <section>
      <div class="mb-2 flex items-center justify-between gap-4">
        <h2 class="font-semibold text-highlighted">Paket terpasang <span class="ms-1 text-sm font-normal text-muted">{{ paket.length }}</span></h2>
        <UInput v-if="paket.length > 8" v-model="cari" icon="i-lucide-search" placeholder="Cari paket" aria-label="Cari paket" class="w-48" />
      </div>
      <div class="divide-y divide-default">
        <div v-for="p in terlihat" :key="`${p.sumber}|${p.dev}|${p.nama}`" class="flex items-center gap-3 py-1.5">
          <span class="min-w-0 truncate font-mono text-sm text-highlighted">{{ p.nama }}</span>
          <UBadge v-if="p.dev" label="pengembangan" color="neutral" variant="subtle" size="sm" />
          <UBadge v-if="sumber.length > 1" :label="p.sumber" color="neutral" variant="outline" size="sm" />
          <span class="ms-auto shrink-0 font-mono text-sm text-muted">{{ p.versi || 'bebas' }}</span>
          <UButton icon="i-lucide-trash-2" color="neutral" variant="ghost" :aria-label="`Hapus ${p.nama}`" :disabled="!!sibuk" @click="dihapus = p" />
        </div>
        <p v-if="!terlihat.length" class="py-2.5 text-muted">{{ paket.length ? 'Tidak ada yang cocok.' : 'Belum ada paket.' }}</p>
      </div>
    </section>
    <UModal v-model:open="bukaHapus" :title="`Hapus ${dihapus?.nama ?? ''}?`" description="Kode yang masih memakai paket ini akan galat.">
      <template #footer>
        <UButton label="Hapus paket" color="error" @click="dihapus && ubah(dihapus.sumber, [dihapus.nama], dihapus.dev, true)" />
        <UButton label="Batal" color="neutral" variant="ghost" @click="dihapus = null" />
      </template>
    </UModal>
  </div>
</template>
