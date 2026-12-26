<script setup lang="ts">
import type { StatusGit } from '~/types/bilik'

defineProps<{ git?: StatusGit | null }>()
</script>

<template>
  <div v-if="git" class="text-sm">
    <p class="flex max-w-44 items-center gap-1.5 font-mono"><UIcon name="i-lucide-git-branch" class="size-4 shrink-0 text-muted" /><span class="truncate">{{ git.cabang }}</span></p>
    <p class="text-muted">
      <template v-if="git.perubahan">{{ git.perubahan }} berubah</template>
      <template v-else>Bersih</template>
      <template v-if="git.depan">, {{ git.depan }} belum didorong</template>
      <template v-if="git.belakang">, {{ git.belakang }} belum ditarik</template>
    </p>
  </div>
  <span v-else class="text-sm text-muted">Tanpa Git</span>
</template>
