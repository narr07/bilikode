<script setup lang="ts">
import type { Bilik } from '~/types/bilik'

const props = defineProps<{ bilik: Bilik, skrip?: string, ringkas?: boolean }>()
const { nyalakan, matikan } = useBilikode()
const hidup = computed(() => props.bilik.status === 'menyala' || props.bilik.status === 'menyiapkan')
</script>

<template>
  <UButton
    v-if="hidup"
    color="neutral"
    variant="subtle"
    icon="i-lucide-power"
    :label="ringkas ? undefined : 'Matikan'"
    :title="ringkas ? 'Matikan' : undefined"
    :aria-label="`Matikan ${bilik.nama}`"
    @click.stop="matikan(bilik.id)"
  />
  <UButton
    v-else
    icon="i-lucide-lamp"
    label="Nyalakan"
    :variant="ringkas ? 'subtle' : 'solid'"
    :aria-label="`Nyalakan ${bilik.nama}`"
    @click.stop="nyalakan(bilik.id, skrip)"
  />
</template>
