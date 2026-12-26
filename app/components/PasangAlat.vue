<script setup lang="ts">
import type { AlatKurang } from '~/types/bilik'

const props = defineProps<{ kurang: AlatKurang[], label: string }>()
const emit = defineEmits<{ selesai: [], batal: [] }>()
const { lokasi, ruangKosong, pasang, batalPasang } = useBilikode()
const kemajuan = ref<number | null>(null)
const tahap = ref('')
const galat = ref<string | null>(null)
let dibatalkan = false

async function unduh() {
  dibatalkan = false
  galat.value = null
  kemajuan.value = 0
  try {
    const jadi = await pasang(props.kurang, (p, t) => {
      kemajuan.value = Math.round(p)
      tahap.value = t
    }, () => dibatalkan)
    if (jadi) emit('selesai')
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    kemajuan.value = null
  }
}
function batal() {
  dibatalkan = true
  if (kemajuan.value !== null) batalPasang()
  emit('batal')
}
onBeforeUnmount(() => {
  if (kemajuan.value !== null) {
    dibatalkan = true
    batalPasang()
  }
})
</script>

<template>
  <div>
    <div class="divide-y divide-default rounded-lg border border-default">
      <div v-for="k in kurang" :key="k.alat" class="flex items-center gap-3 p-3">
        <UIcon :name="ALAT[k.alat].ikon" class="size-5" />
        <span class="font-medium text-highlighted">{{ ALAT[k.alat].label }}</span>
        <span class="font-mono text-sm text-muted">{{ k.versi }}</span>
        <span class="ml-auto text-sm text-muted">{{ ukuran(k.mb) }}</span>
      </div>
    </div>
    <p class="mt-4 text-sm text-muted">
      Diunduh dari situs resminya, dicek hash-nya, lalu disimpan di <span class="font-mono text-default">{{ lokasi }}\alat</span>.
      <template v-if="ruangKosong !== null">Ruang kosong {{ ukuran(ruangKosong) }}.</template>
    </p>
    <div v-if="kemajuan !== null" class="mt-4 space-y-1.5" aria-live="polite">
      <UProgress v-model="kemajuan" />
      <p class="text-sm text-muted">{{ tahap }}, {{ kemajuan }}%</p>
    </div>
    <UAlert v-if="galat" class="mt-4" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Pemasangan gagal" :description="galat" />
    <div class="mt-5 flex gap-2">
      <UButton :label="galat ? 'Coba lagi' : label" icon="i-lucide-download" :loading="kemajuan !== null" @click="unduh" />
      <UButton label="Batal" color="neutral" variant="ghost" @click="batal" />
    </div>
  </div>
</template>
