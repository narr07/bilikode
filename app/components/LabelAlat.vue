<script setup lang="ts">
import type { VersiAlat } from '~/types/bilik'

const props = defineProps<{ alat: VersiAlat }>()
const { asli, terpasang } = useBilikode()
const pasti = computed(() => /^\d+(\.\d+)+$/.test(props.alat.versi))
const ada = computed(() => asli ? !!props.alat.terpasang : !pasti.value || terpasang(props.alat.alat, props.alat.versi))
const keterangan = computed(() => {
  if (!props.alat.versi && ada.value) return `Proyek ini tidak menyebut versi ${ALAT[props.alat.alat].label}`
  return ada.value ? `Dari ${props.alat.asal}` : `Dari ${props.alat.asal}, belum terpasang`
})
</script>

<template>
  <UTooltip :text="keterangan">
    <UBadge :icon="ALAT[alat.alat].ikon" :color="ada ? 'neutral' : 'warning'" variant="outline" class="font-mono">
      {{ alat.versi || 'bebas' }}<UIcon v-if="!ada" name="i-lucide-download" class="size-3" aria-label="belum terpasang" />
    </UBadge>
  </UTooltip>
</template>
