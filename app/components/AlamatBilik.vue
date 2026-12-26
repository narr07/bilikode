<script setup lang="ts">
import type { Bilik } from '~/types/bilik'

defineProps<{ bilik: Bilik }>()
const { buka } = useBilikode()
</script>

<template>
  <UButton
    v-if="bilik.port && bilik.status === 'menyala'"
    :label="`localhost:${bilik.port}`"
    trailing-icon="i-lucide-arrow-up-right"
    variant="link"
    class="px-0 font-mono"
    @click="buka(bilik.id, 'peramban')"
  />
</template>
