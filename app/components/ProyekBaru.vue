<script setup lang="ts">
import type { AlatKurang, Stack } from '~/types/bilik'

const buka = defineModel<boolean>('buka', { required: true })
const { folderProyek, daftarStack, alatStack, buatProyek, nyalakan } = useBilikode()
const stack = ref<Stack[]>([])
const form = reactive({ nama: '', stack: 'nuxt', folder: folderProyek.value[0] ?? '' })
const langsung = ref(true)
const kurang = ref<AlatKurang[]>([])
const tahap = ref<'isi' | 'alat' | 'buat'>('isi')
const sibuk = ref(false)
const galat = ref<string | null>(null)
const baris = ref<string[]>([])

const namaSalah = computed(() => form.nama && !/^[a-z][a-z0-9-]*[a-z0-9]$/.test(form.nama) ? 'Huruf kecil, angka, dan tanda hubung. Contoh: toko-buku' : undefined)
const siap = computed(() => form.nama && !namaSalah.value && form.stack && form.folder)
const kelompok = ref('Web')
const semuaKelompok = computed(() => [...new Set(stack.value.map(s => s.kelompok))].map(k => ({ label: k, value: k })))
const pilihan = computed(() => stack.value.filter(s => s.kelompok === kelompok.value).map(s => ({ label: s.nama, value: s.id, description: s.keterangan })))

// Pilihan selalu terlihat di kelompok yang sedang dibuka.
watch(kelompok, () => {
  form.stack = pilihan.value[0]?.value ?? ''
})

watch(buka, async (b) => {
  if (!b) return
  Object.assign(form, { nama: '', folder: folderProyek.value[0] ?? '' })
  tahap.value = 'isi'
  galat.value = null
  baris.value = []
  stack.value = await daftarStack()
})

async function coba(kerja: () => Promise<void>) {
  sibuk.value = true
  galat.value = null
  try {
    await kerja()
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    sibuk.value = false
  }
}
const lanjut = () => coba(async () => {
  kurang.value = await alatStack(form.stack)
  if (kurang.value.length) tahap.value = 'alat'
  else await buat()
})
async function buat() {
  tahap.value = 'buat'
  baris.value = []
  const id = await buatProyek(form.stack, form.nama, form.folder, (t) => {
    baris.value = [...baris.value, t].slice(-200)
  })
  buka.value = false
  await navigateTo(`/bilik/${id}`)
  if (langsung.value) nyalakan(id)
}
</script>

<template>
  <UModal v-model:open="buka" title="Proyek baru" description="Bilikode menyiapkan folder, versi alat, dan berkas awalnya." :dismissible="!sibuk" :close="!sibuk" :ui="{ content: 'max-w-2xl' }">
    <template #body>
      <form v-if="tahap === 'isi'" id="proyek-baru" class="space-y-5" @submit.prevent="lanjut">
        <UFormField label="Nama proyek" :error="namaSalah" :help="form.nama && form.folder ? `${form.folder}\\${form.nama}` : 'Dipakai juga sebagai nama folder'">
          <UInput v-model.trim="form.nama" placeholder="toko-buku" class="w-full font-mono" autofocus :disabled="sibuk" />
        </UFormField>
        <UTabs v-model="kelompok" :items="semuaKelompok" :content="false" variant="link" :disabled="sibuk" />
        <URadioGroup v-model="form.stack" legend="Stack" :items="pilihan" variant="card" :disabled="sibuk" :ui="{ fieldset: 'grid grid-cols-2 gap-2 sm:grid-cols-3 max-h-80 overflow-y-auto p-0.5', item: 'p-3' }" />
        <UFormField v-if="folderProyek.length > 1" label="Simpan di"><USelect v-model="form.folder" :items="folderProyek" class="w-full font-mono" :disabled="sibuk" /></UFormField>
        <UCheckbox v-model="langsung" label="Pasang paket dan nyalakan setelah dibuat" :disabled="sibuk" />
        <UAlert v-if="!folderProyek.length" color="warning" variant="subtle" icon="i-lucide-folder-plus" title="Belum ada folder proyek" description="Tambahkan folder proyek di Pengaturan lebih dulu." />
      </form>
      <PasangAlat v-else-if="tahap === 'alat'" :kurang="kurang" label="Unduh dan buat proyek" @selesai="coba(buat)" @batal="tahap = 'isi'" />
      <!-- Native: log mentah butuh pre, Nuxt UI tidak punya padanannya. -->
      <div v-else class="flex h-56 flex-col-reverse overflow-auto rounded-lg bg-zinc-950 p-3"><pre class="font-mono text-xs whitespace-pre-wrap text-zinc-200" aria-live="polite">{{ baris.join('\n') || 'Menyiapkan...' }}</pre></div>
      <UAlert v-if="galat" class="mt-4" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Proyek belum jadi" :description="galat" />
    </template>
    <template v-if="tahap !== 'alat'" #footer>
      <UButton v-if="tahap === 'isi'" type="submit" form="proyek-baru" label="Buat proyek" icon="i-lucide-plus" :disabled="!siap" :loading="sibuk" />
      <UButton v-else-if="galat" label="Kembali" color="neutral" variant="subtle" @click="tahap = 'isi'" />
      <UButton v-if="!sibuk" label="Batal" color="neutral" variant="ghost" @click="buka = false" />
    </template>
  </UModal>
</template>
