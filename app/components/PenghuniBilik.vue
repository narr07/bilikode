<script setup lang="ts">
// Tanda khas Bilikode: penghuni keluar dari balik dinding saat bilik menyala.
import type { Status } from '~/types/bilik'

defineProps<{ status: Status }>()
const klip = useId()
</script>

<template>
  <!-- SVG: bentuk logo, tidak ada padanannya di Nuxt UI. Status selalu ditulis juga sebagai teks. -->
  <svg viewBox="26 12 200 232" aria-hidden="true" class="shrink-0">
    <clipPath :id="klip"><rect x="88" y="0" width="150" height="256" /></clipPath>
    <g :clip-path="`url(#${klip})`">
      <g class="penghuni" :class="status">
        <path class="badan" d="M88 20H144A56 56 0 0 1 178.6 119.7A60 60 0 0 1 158 236H88Z" />
        <g class="mata"><path d="M120 91 133.5 60M162 109 175.5 78" /></g>
      </g>
    </g>
    <rect x="30" y="20" width="58" height="216" rx="16" class="fill-teal-800 dark:fill-teal-100" />
  </svg>
</template>

<style scoped>
.penghuni { transform: translateX(-134px); transition: transform .45s cubic-bezier(.2, .9, .3, 1.15); }
.penghuni.menyiapkan { transform: translateX(-58px); }
.penghuni.menyala { transform: none; }
.penghuni.gagal { transform: translateX(-58px); }
.badan { fill: var(--color-amber-400); transition: fill .3s; }
.padam .badan { fill: var(--ui-border-accented); }
.gagal .badan { fill: var(--ui-error); }
.mata path { stroke: #0b2b2a; stroke-width: 22; stroke-linecap: round; fill: none; }
@media (prefers-reduced-motion: reduce) { .penghuni { transition: none; } }
</style>
