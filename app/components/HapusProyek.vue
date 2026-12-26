<script setup lang="ts">
import type { Bilik, Tinjauan } from '~/types/bilik'

const buka = defineModel<boolean>('buka', { required: true })
const props = defineProps<{ bilik: Bilik }>()
const { bilik: semua, lokasi, tinjauHapus, hapusProyek } = useBilikode()
const toast = useToast()
const isi = ref<Tinjauan | null>(null)
const ketik = ref('')
const permanen = ref(false)
const ikutCache = ref(true)
const sibuk = ref(false)
const galat = ref<string | null>(null)

const lainMenyala = computed(() => semua.value.some(b => b.id !== props.bilik.id && (b.status === 'menyala' || b.status === 'menyiapkan')))
const cache = computed(() => ikutCache.value && !lainMenyala.value ? isi.value?.cache ?? [] : [])
const mbCache = computed(() => (isi.value?.cache ?? []).reduce((n, c) => n + c[1], 0))
const total = computed(() => (isi.value?.mb ?? 0) + (isi.value?.bilik_mb ?? 0) + cache.value.reduce((n, c) => n + c[1], 0))

watch(buka, async (b) => {
  if (!b) return
  isi.value = null
  ketik.value = ''
  permanen.value = false
  ikutCache.value = true
  galat.value = null
  try {
    isi.value = await tinjauHapus(props.bilik)
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
})

async function hapus() {
  if (!isi.value || ketik.value !== props.bilik.nama || sibuk.value) return
  sibuk.value = true
  galat.value = null
  const nama = props.bilik.nama
  try {
    const sisa = await hapusProyek(props.bilik, ketik.value, permanen.value, cache.value.map(c => c[0]))
    toast.add({ title: `${nama} sudah dihapus`, description: permanen.value ? undefined : 'Kode sumbernya ada di Recycle Bin.', icon: 'i-lucide-check', color: 'success' })
    if (sisa.length) toast.add({ title: 'Ada bagian yang tersisa', description: sisa.join(' '), icon: 'i-lucide-circle-alert', color: 'warning', duration: 0 })
    buka.value = false
    await navigateTo('/')
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    sibuk.value = false
  }
}
</script>

<template>
  <UModal v-model:open="buka" :title="`Hapus ${bilik.nama} dari laptop ini?`" description="Repo di GitHub tidak ikut dihapus." :dismissible="!sibuk" :close="!sibuk" :ui="{ content: 'max-w-xl' }">
    <template #body>
      <form id="hapus-proyek" class="space-y-5" @submit.prevent="hapus">
        <p v-if="!isi && !galat" class="flex items-center gap-2 text-muted"><UIcon name="i-lucide-loader-circle" class="animate-spin" />Menghitung ukuran dan memeriksa Git.</p>
        <template v-if="isi">
          <UAlert v-if="isi.belum_aman.length" color="warning" variant="subtle" icon="i-lucide-triangle-alert" title="Ada pekerjaan yang hanya tersimpan di laptop ini">
            <template #description>
              <ul class="list-disc space-y-1 ps-4"><li v-for="p in isi.belum_aman" :key="p">{{ p }}</li></ul>
            </template>
          </UAlert>
          <dl class="divide-y divide-default">
            <div class="flex justify-between gap-4 py-2.5"><dt class="min-w-0">Folder proyek<span class="block truncate font-mono text-xs text-muted">{{ bilik.jalur }}</span></dt><dd class="shrink-0 text-muted">{{ ukuran(isi.mb) }}</dd></div>
            <div v-if="lokasi" class="flex justify-between gap-4 py-2.5"><dt class="min-w-0">Data bilik<span class="block truncate font-mono text-xs text-muted">{{ lokasi }}\bilik\{{ bilik.id }}</span></dt><dd class="shrink-0 text-muted">{{ ukuran(isi.bilik_mb) }}</dd></div>
          </dl>
          <UCheckbox
            v-if="isi.cache.length"
            :model-value="ikutCache && !lainMenyala"
            :disabled="lainMenyala || sibuk"
            :label="`Hapus juga cache ${isi.cache.map(c => c[0]).join(', ')} (${ukuran(mbCache)})`"
            :description="lainMenyala ? 'Matikan bilik lain dulu, karena cache dipakai bersama.' : 'Cache dipakai bersama. Proyek lain tetap jalan dan mengunduh ulang paket saat diperlukan.'"
            @update:model-value="ikutCache = $event === true"
          />
          <UCheckbox v-model="permanen" :disabled="sibuk" label="Hapus kode sumber secara permanen" description="Bila tidak dicentang, kode dan .env masuk Recycle Bin. Paket dan hasil build selalu dihapus permanen." />
          <p v-if="isi.data_aplikasi.length" class="text-sm text-muted">Data aplikasi berikut tidak dihapus karena mungkin dipakai versi yang terpasang: <span v-for="d in isi.data_aplikasi" :key="d" class="block font-mono text-xs break-all">{{ d }}</span></p>
          <UFormField :label="`Ketik ${bilik.nama} untuk menyetujui`"><UInput v-model="ketik" class="w-full font-mono" autocomplete="off" :disabled="sibuk" /></UFormField>
        </template>
        <UAlert v-if="galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Proyek belum dihapus" :description="galat" />
      </form>
    </template>
    <template #footer>
      <UButton type="submit" form="hapus-proyek" icon="i-lucide-trash-2" color="error" :label="isi ? `Hapus ${ukuran(total)}` : 'Hapus'" :disabled="!isi || ketik !== bilik.nama" :loading="sibuk" />
      <UButton label="Batal" color="neutral" variant="ghost" :disabled="sibuk" @click="buka = false" />
    </template>
  </UModal>
</template>
