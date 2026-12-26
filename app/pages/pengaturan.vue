<script setup lang="ts">
const { lokasi, folderProyek, ruangKosong } = useBilikode()
const mode = useColorMode()
const { versi, cek } = usePembaruan()
const { asli, memindai, pindai } = useBilikode()
const atur = useAturFolder()
</script>

<template>
  <UDashboardPanel id="pengaturan">
    <template #header>
      <UDashboardNavbar title="Pengaturan">
        <template #leading><UDashboardSidebarCollapse /></template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <div class="w-full max-w-3xl divide-y divide-default *:py-6 *:first:pt-0">
        <UFormField orientation="horizontal" label="Folder Bilikode" :description="`Alat, cache, dan paket global disimpan di sini.${ruangKosong === null ? '' : ` ${ukuran(ruangKosong)} kosong.`}`">
          <div class="flex gap-2">
            <UInput :model-value="lokasi ?? 'Belum dipilih'" readonly class="w-56 font-mono" />
            <UButton label="Ganti" color="neutral" variant="subtle" @click="atur('pilih_lokasi')" />
          </div>
        </UFormField>
        <UFormField orientation="horizontal" label="Folder proyek" description="Bilikode mencari proyek di dalam folder ini. Isinya tidak diubah.">
          <div class="space-y-2">
            <div v-for="f in folderProyek" :key="f" class="flex gap-2">
              <UInput :model-value="f" readonly class="w-56 font-mono" />
              <UButton icon="i-lucide-x" color="neutral" variant="ghost" :aria-label="`Lepas ${f} dari daftar`" title="Lepas dari daftar, isinya tidak dihapus" @click="atur('lepas_folder', f)" />
            </div>
            <UButton label="Tambah folder" icon="i-lucide-folder-plus" variant="link" class="px-0" @click="atur('tambah_folder')" />
            <UButton v-if="asli" label="Pindai ulang" icon="i-lucide-refresh-cw" color="neutral" variant="link" :loading="memindai" @click="pindai(true)" />
          </div>
        </UFormField>
        <UFormField orientation="horizontal" label="Tema">
          <USelect v-model="mode.preference" class="w-56" :items="[{ label: 'Ikuti Windows', value: 'system' }, { label: 'Terang', value: 'light' }, { label: 'Gelap', value: 'dark' }]" />
        </UFormField>
        <UFormField v-if="asli" orientation="horizontal" label="Versi" :description="versi">
          <UButton label="Periksa pembaruan" icon="i-lucide-refresh-cw" color="neutral" variant="subtle" @click="cek()" />
        </UFormField>
      </div>
    </template>
  </UDashboardPanel>
</template>
