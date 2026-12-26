<script setup lang="ts">
import type { Bilik } from '~/types/bilik'

const props = defineProps<{ bilik: Bilik }>()
const { aksiGit } = useBilikode()
const toast = useToast()
const sibuk = ref<string | null>(null)
const konfirmasi = ref(false)
const galat = ref<string | null>(null)
const g = computed(() => props.bilik.git)

async function jalankan(aksi: 'git_ambil' | 'git_tarik' | 'git_dorong', berhasil: string) {
  sibuk.value = aksi
  galat.value = null
  konfirmasi.value = false
  try {
    await aksiGit(props.bilik, aksi)
    toast.add({ title: berhasil, icon: 'i-lucide-check', color: 'success' })
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    sibuk.value = null
  }
}
</script>

<template>
  <UEmpty v-if="!g" icon="i-lucide-git-branch" title="Proyek ini belum memakai Git" description="Jalankan git init di terminal proyek untuk memulainya." />
  <div v-else class="space-y-6">
    <UAlert v-if="galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="Git menolak perintah ini" :description="galat" :ui="{ description: 'whitespace-pre-wrap font-mono text-xs' }" />
    <div class="flex flex-wrap items-center gap-4">
      <div class="min-w-0 flex-1">
        <p class="font-mono text-highlighted">{{ g.cabang }}</p>
        <UButton v-if="g.github" :label="g.github" :to="urlGithub(g.github)" target="_blank" icon="i-simple-icons-github" trailing-icon="i-lucide-arrow-up-right" variant="link" class="px-0" />
        <p v-else class="text-sm text-muted">Belum tersambung ke GitHub</p>
      </div>
      <UButton label="Cek pembaruan" icon="i-lucide-refresh-cw" color="neutral" variant="ghost" :disabled="!g.github || !!sibuk" :loading="sibuk === 'git_ambil'" @click="jalankan('git_ambil', 'Status GitHub sudah terbaru')" />
      <UButton :label="g.belakang ? `Tarik ${g.belakang} commit` : 'Tarik'" icon="i-lucide-arrow-down" color="neutral" variant="subtle" :disabled="!g.belakang || !!sibuk" :loading="sibuk === 'git_tarik'" @click="jalankan('git_tarik', 'Proyek sudah terbaru')" />
      <UButton :label="g.depan ? `Dorong ${g.depan} commit` : 'Dorong'" icon="i-lucide-arrow-up" :disabled="!g.github || (g.punya_hulu && !g.depan) || !!sibuk" :loading="sibuk === 'git_dorong'" @click="konfirmasi = true" />
    </div>
    <dl class="divide-y divide-default">
      <div class="flex justify-between py-2.5"><dt>Berkas berubah, belum di-commit</dt><dd class="text-muted">{{ g.perubahan }}</dd></div>
      <div class="flex justify-between py-2.5"><dt>Commit yang belum didorong</dt><dd class="text-muted">{{ g.punya_hulu ? g.depan : 'cabang belum ada di GitHub' }}</dd></div>
      <div class="flex justify-between py-2.5"><dt>Commit baru di GitHub</dt><dd class="text-muted">{{ g.punya_hulu ? g.belakang : '-' }}</dd></div>
    </dl>
    <p class="max-w-prose text-sm text-muted">Commit tetap dibuat dari VS Code atau terminal. Tarik tidak pernah menimpa pekerjaan Anda; kalau riwayatnya bercabang, Git akan menolak.</p>
    <UModal v-model:open="konfirmasi" title="Dorong ke GitHub?" :description="`Cabang ${g.cabang} dikirim ke ${g.github}. Orang yang punya akses ke repo itu bisa melihatnya.`">
      <template #footer>
        <UButton label="Dorong" icon="i-lucide-arrow-up" @click="jalankan('git_dorong', 'Commit sudah ada di GitHub')" />
        <UButton label="Batal" color="neutral" variant="ghost" @click="konfirmasi = false" />
      </template>
    </UModal>
  </div>
</template>
