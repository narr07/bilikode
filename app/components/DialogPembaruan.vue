<script setup lang="ts">
const { update, versi, buka, tahap, progres, galat, cek, pasang, siapkan } = usePembaruan()
const { bilik } = useBilikode()
const sibuk = computed(() => tahap.value === 'mengunduh' || tahap.value === 'memasang')
const menyala = computed(() => bilik.value.some(b => b.status === 'menyala' || b.status === 'menyiapkan'))
// Catatan rilis berupa Markdown pendek; bagian setelah garis pemisah berisi petunjuk unduhan.
const catatan = computed(() => (update.value?.body ?? '').split('\n---')[0]!.split('\n').filter(b => b.startsWith('- ')).map(b => b.slice(2).replaceAll('**', '')))
onMounted(siapkan)
</script>

<template>
  <UModal v-model:open="buka" :title="update ? `Bilikode ${update.version} tersedia` : 'Pembaruan Bilikode'" :description="`Versi terpasang ${versi}`" :dismissible="!sibuk" :close="!sibuk">
    <template #body>
      <div class="space-y-3" aria-live="polite">
        <UAlert v-if="galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Pembaruan gagal" :description="galat" />
        <p v-if="tahap === 'memeriksa'">Memeriksa versi terbaru...</p>
        <template v-else-if="update">
          <ul v-if="catatan.length" class="max-h-64 list-disc space-y-1.5 overflow-auto pl-5"><li v-for="c in catatan" :key="c">{{ c }}</li></ul>
          <template v-if="sibuk">
            <UProgress :model-value="tahap === 'mengunduh' ? progres : null" />
            <p>{{ tahap === 'mengunduh' ? `Mengunduh ${progres}%` : 'Memasang. Bilikode tertutup sebentar lalu terbuka lagi.' }}</p>
          </template>
          <UAlert v-else-if="menyala" color="warning" variant="subtle" icon="i-lucide-power" title="Bilik yang menyala akan dimatikan saat memasang" />
        </template>
        <p v-else-if="!galat">Bilikode sudah versi terbaru.</p>
      </div>
    </template>
    <template #footer>
      <UButton v-if="update" icon="i-lucide-download" label="Perbarui sekarang" :loading="sibuk" @click="pasang" />
      <UButton v-else-if="galat" label="Coba lagi" @click="cek()" />
      <UButton color="neutral" variant="ghost" :label="update ? 'Nanti' : 'Tutup'" :disabled="sibuk" @click="buka = false" />
    </template>
  </UModal>
</template>
