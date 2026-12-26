<script setup lang="ts">
import pkg from '../../../package.json'

const { data: page } = await useAsyncData('index', () => queryCollection('index').first())

useSeoMeta({
  title: '',
  ogTitle: 'Bilikode: Satu proyek, satu bilik',
  description: page.value?.seo.description,
  ogDescription: page.value?.seo.description
})

// Data terstruktur aplikasi untuk mesin pencari. Tanpa rating karena memang belum ada datanya.
useHead({
  script: [{
    type: 'application/ld+json',
    innerHTML: JSON.stringify({
      '@context': 'https://schema.org',
      '@type': 'SoftwareApplication',
      'name': 'Bilikode',
      'description': page.value?.seo.description,
      'url': `${URL_SITUS}/`,
      'image': `${URL_SITUS}/og-image.png`,
      'applicationCategory': 'DeveloperApplication',
      'operatingSystem': 'Windows',
      'softwareVersion': pkg.version,
      'inLanguage': 'id-ID',
      'isAccessibleForFree': true,
      'license': 'https://opensource.org/licenses/MIT',
      'offers': { '@type': 'Offer', 'price': '0', 'priceCurrency': 'IDR' },
      'author': { '@type': 'Person', 'name': 'Dinar Permadi Yusup', 'url': 'https://permadi.dev' }
    })
  }]
})
</script>

<template>
  <div v-if="page">
    <UPageHero
      :headline="page.hero.headline"
      :description="page.description"
      :links="page.hero.links"
    >
      <template #top>
        <HeroBackground />
      </template>

      <template #title>
        <MDC
          :value="page.title"
          unwrap="p"
        />
      </template>

      <!-- Tangkapan layar aplikasi (aset gambar statis). -->
      <img
        v-if="page.hero.image"
        :src="page.hero.image.src"
        :alt="page.hero.image.alt"
        class="w-full rounded-lg shadow-2xl ring ring-default"
        loading="eager"
      >
    </UPageHero>

    <UPageSection
      v-for="section in page.sections"
      :id="section.id"
      :key="section.id"
      :headline="section.headline"
      :title="section.title"
      :description="section.description"
      :orientation="section.orientation"
      :reverse="section.reverse"
      :features="section.features"
    >
      <img
        v-if="section.image"
        :src="section.image.src"
        :alt="section.image.alt"
        class="w-full rounded-lg shadow-xl ring ring-default"
        loading="lazy"
      >
    </UPageSection>

    <UPageSection
      :title="page.stack.title"
      :description="page.stack.description"
    >
      <ul class="flex flex-wrap justify-center gap-x-8 gap-y-5">
        <li
          v-for="s in page.stack.items"
          :key="s.nama"
          class="flex items-center gap-2.5 text-lg font-medium text-highlighted"
        >
          <UIcon
            :name="s.ikon"
            class="size-7"
          />{{ s.nama }}
        </li>
      </ul>
    </UPageSection>

    <UPageSection>
      <VersiBaru
        nama="Bilikode"
        catatan="/rilis"
      />
    </UPageSection>

    <UPageSection
      id="unduh"
      :title="page.unduh.title"
      :description="page.unduh.description"
    >
      <DownloadCard />
    </UPageSection>

    <UPageSection
      :title="page.faq.title"
      :description="page.faq.description"
    >
      <UAccordion
        :items="page.faq.items"
        type="multiple"
        class="mx-auto w-full max-w-3xl"
        :ui="{ trigger: 'text-base', body: 'text-muted' }"
      />
    </UPageSection>
  </div>
</template>
