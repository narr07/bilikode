<script setup lang="ts">
import type { AlatTerpasang, NamaAlat } from '~/types/bilik'

const { alat, pemakai, hapusAlat, lokasi } = useBilikode()
const nama = (v: AlatTerpasang) => pemakai(v.alat, v.versi).map(b => b.nama)
function ringkasPemakai(n: string[]) {
  if (!n.length) return 'Tidak dipakai bilik mana pun'
  return n.length > 4 ? `Dipakai ${n.slice(0, 3).join(', ')}, dan ${n.length - 3} lainnya` : `Dipakai ${n.join(', ')}`
}
const dihapus = ref<AlatTerpasang | null>(null)
const kelompok = computed(() => (Object.keys(ALAT) as NamaAlat[])
  .map(n => ({ nama: n, ...ALAT[n], versi: alat.value.filter(a => a.alat === n) }))
  .filter(k => k.versi.length))
const total = computed(() => jumlahMb(alat.value))
const buka = computed({
  get: () => dihapus.value !== null,
  set: (v) => {
    if (!v) dihapus.value = null
  },
})
const toast = useToast()
const menghapus = ref(false)
async function hapus() {
  if (!dihapus.value) return
  menghapus.value = true
  try {
    await hapusAlat(dihapus.value)
  }
  catch (e) {
    toast.add({ title: 'Alat tidak terhapus', description: pesanGalat(e), icon: 'i-lucide-triangle-alert', color: 'error' })
  }
  finally {
    menghapus.value = false
    dihapus.value = null
  }
}
</script>

<template>
  <UDashboardPanel id="alat">
    <template #header>
      <UDashboardNavbar title="Alat">
        <template #leading><UDashboardSidebarCollapse /></template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <p class="max-w-prose text-muted">
        {{ alat.length }} versi memakai {{ ukuran(total) }} di <span class="font-mono text-default">{{ lokasi }}\alat</span>. Versi baru dipasang saat ada bilik yang memerlukannya.
      </p>
      <section v-for="k in kelompok" :key="k.nama" class="grid gap-x-8 gap-y-2 border-t border-default pt-5 md:grid-cols-[10rem_minmax(0,1fr)]">
        <h2 class="flex items-center gap-2.5 self-start py-2 font-semibold text-highlighted"><UIcon :name="k.ikon" class="size-5" />{{ k.label }}</h2>
        <div class="divide-y divide-default">
          <div v-for="v in k.versi" :key="v.versi" class="flex items-center gap-4 py-2">
            <span class="w-24 shrink-0 font-mono text-highlighted">{{ v.versi }}</span>
            <span class="min-w-0 flex-1 truncate text-sm text-muted" :title="nama(v).join(', ')">{{ ringkasPemakai(nama(v)) }}</span>
            <span class="w-20 text-right text-sm text-muted">{{ ukuran(v.mb) }}</span>
            <UTooltip :text="pemakai(v.alat, v.versi).length ? 'Masih dipakai, tidak bisa dihapus' : 'Hapus versi ini'">
              <span><UButton icon="i-lucide-trash-2" color="neutral" variant="ghost" :aria-label="`Hapus ${k.label} ${v.versi}`" :disabled="pemakai(v.alat, v.versi).length > 0" @click="dihapus = v" /></span>
            </UTooltip>
          </div>
        </div>
      </section>
      <UModal v-model:open="buka" :title="dihapus ? `Hapus ${ALAT[dihapus.alat].label} ${dihapus.versi}?` : ''" description="Tidak ada bilik yang memakainya. Versi ini bisa diunduh lagi kapan saja.">
        <template #footer>
          <UButton v-if="dihapus" :label="`Hapus ${ukuran(dihapus.mb)}`" color="error" :loading="menghapus" @click="hapus" />
          <UButton label="Batal" color="neutral" variant="ghost" @click="dihapus = null" />
        </template>
      </UModal>
    </template>
  </UDashboardPanel>
</template>
