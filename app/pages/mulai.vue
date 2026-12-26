<script setup lang="ts">
definePageMeta({ layout: false })
const { lokasi, folderProyek, bilik, memindai } = useBilikode()
const atur = useAturFolder()
</script>

<template>
  <main class="grid min-h-dvh lg:grid-cols-[2fr_3fr]">
    <div class="hidden items-center justify-center bg-teal-800 lg:flex">
      <PenghuniBilik :status="lokasi && folderProyek.length ? 'menyala' : 'menyiapkan'" class="dark h-72" />
    </div>
    <div class="flex items-center p-8 sm:p-14">
      <div class="w-full max-w-lg">
        <h1 class="text-3xl font-semibold tracking-tight text-highlighted">Siapkan dua folder</h1>
        <p class="mt-3 text-muted">Pengaturan Windows, alat yang sudah terpasang, dan isi proyek Anda tidak diubah.</p>
        <div class="mt-8 divide-y divide-default *:py-5">
          <UFormField label="Folder Bilikode" description="Tempat alat, cache, dan paket global. Pilih disk yang sama dengan proyek supaya paket tidak disalin dua kali.">
            <div class="flex items-center gap-3">
              <UButton :label="lokasi ? 'Ganti' : 'Pilih folder'" :color="lokasi ? 'neutral' : 'primary'" :variant="lokasi ? 'subtle' : 'solid'" icon="i-lucide-folder" @click="atur('pilih_lokasi')" />
              <span class="truncate font-mono text-sm">{{ lokasi }}</span>
            </div>
          </UFormField>
          <UFormField label="Folder proyek" description="Folder induk yang berisi proyek-proyek Anda. Bilikode hanya membacanya.">
            <div class="flex items-center gap-3">
              <UButton :label="folderProyek.length ? 'Tambah lagi' : 'Pilih folder'" :color="folderProyek.length ? 'neutral' : 'primary'" :variant="folderProyek.length ? 'subtle' : 'solid'" icon="i-lucide-folder-plus" :loading="memindai" @click="atur('tambah_folder')" />
              <span class="truncate font-mono text-sm">{{ folderProyek.join(', ') }}</span>
            </div>
          </UFormField>
        </div>
        <UButton class="mt-6" to="/" size="lg" :disabled="!lokasi || !folderProyek.length" :label="bilik.length ? `Lihat ${bilik.length} proyek` : 'Lanjut'" trailing-icon="i-lucide-arrow-right" />
      </div>
    </div>
  </main>
</template>
