<script setup lang="ts">
import type { Status } from '~/types/bilik'

defineProps<{ status: Status }>()
</script>

<template>
  <UBadge
    :color="STATUS[status].warna"
    :icon="STATUS[status].ikon"
    :label="STATUS[status].label"
    :ui="{ leadingIcon: status === 'menyiapkan' ? 'animate-spin' : '' }"
    variant="subtle"
  />
</template>
