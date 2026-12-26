<script setup lang="ts">
import { id } from '@nuxt/ui/locale'

const { asli, mulai, lokasi, folderProyek } = useBilikode()
onMounted(async () => {
  await mulai()
  if (asli && (!lokasi.value || !folderProyek.value.length)) await navigateTo('/mulai')
})
</script>

<template>
  <UApp :locale="id">
    <NuxtLayout>
      <NuxtPage />
    </NuxtLayout>
  </UApp>
</template>
