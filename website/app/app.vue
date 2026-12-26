<script setup lang="ts">
const colorMode = useColorMode()
const themeColor = computed(() => (colorMode.value === 'dark' ? '#18181b' : '#005f5a'))

// GitHub Pages menyajikan halaman sebagai folder/index.html, jadi alamat kanonis diakhiri "/".
const route = useRoute()
const kanonis = computed(() => `${URL_SITUS}${route.path.replace(/\/+$/, '')}/`)

useHead({
  link: [{ rel: 'canonical', href: kanonis }],
  meta: [
    { name: 'viewport', content: 'width=device-width, initial-scale=1' },
    { key: 'theme-color', name: 'theme-color', content: themeColor }
  ]
})

useSeoMeta({
  titleTemplate: title => (title ? `${title} · Bilikode` : 'Bilikode: Satu proyek, satu bilik'),
  ogSiteName: 'Bilikode',
  ogImage: `${URL_SITUS}/og-image.png`,
  ogLocale: 'id_ID',
  ogType: 'website',
  ogUrl: kanonis,
  ogImageAlt: 'Bilikode, pengelola proyek dengan versi alat terpisah',
  robots: 'index, follow, max-image-preview:large',
  twitterCard: 'summary_large_image'
})

const { data: navigation } = await useAsyncData('navigation', () => queryCollectionNavigation('docs'), {
  transform: data => data.find(item => item.path === '/panduan')?.children || []
})

provide('navigation', navigation)
</script>

<template>
  <UApp>
    <NuxtLoadingIndicator color="var(--ui-primary)" />

    <NuxtLayout>
      <NuxtPage />
    </NuxtLayout>
  </UApp>
</template>
