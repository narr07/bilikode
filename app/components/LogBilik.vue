<script setup lang="ts">
const props = defineProps<{ id: string }>()
const { log } = useBilikode()
const toast = useToast()
const cari = ref('')
const wadah = ref<HTMLElement>()
const baris = computed(() => {
  const k = cari.value.toLowerCase()
  return (log.value[props.id] ?? []).filter(b => b.teks.toLowerCase().includes(k))
})
watch(baris, async () => {
  const w = wadah.value
  // Ikuti baris terbaru hanya bila pengguna memang sedang di bawah.
  if (!w || w.scrollHeight - w.scrollTop - w.clientHeight > 40) return
  await nextTick()
  w.scrollTop = w.scrollHeight
})
async function salin() {
  await navigator.clipboard.writeText(baris.value.map(b => `${b.waktu} ${b.teks}`).join('\n'))
  toast.add({ title: 'Log disalin', icon: 'i-lucide-check' })
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col gap-3">
    <div class="flex gap-2">
      <UInput v-model="cari" icon="i-lucide-search" placeholder="Cari di log" aria-label="Cari di log" class="w-64" />
      <UButton icon="i-lucide-copy" label="Salin" color="neutral" variant="ghost" class="ml-auto" :disabled="!baris.length" @click="salin" />
      <UButton icon="i-lucide-eraser" label="Bersihkan" color="neutral" variant="ghost" :disabled="!log[id]?.length" @click="log[id] = []" />
    </div>
    <!-- Native: Nuxt UI tidak punya penampil log. -->
    <div ref="wadah" role="log" tabindex="0" aria-label="Log bilik" class="min-h-64 flex-1 overflow-auto rounded-lg bg-zinc-950 p-4 font-mono text-[13px] leading-6 text-zinc-200">
      <p v-if="!baris.length" class="text-zinc-400">
        {{ cari ? 'Tidak ada baris yang cocok.' : 'Belum ada log. Nyalakan bilik untuk melihat keluarannya di sini.' }}
      </p>
      <div v-for="(b, i) in baris" :key="i" class="flex gap-4 whitespace-pre-wrap">
        <span class="shrink-0 text-zinc-500">{{ b.waktu }}</span>
        <span class="min-w-0 break-words" :class="{ 'text-amber-300': b.jenis === 'baik', 'text-red-400': b.jenis === 'galat' }">{{ b.teks }}</span>
      </div>
    </div>
  </div>
</template>
