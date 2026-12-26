<script setup lang="ts">
// Dua hal yang menahan bilik menyala: alat belum ada, atau port sedang dipakai.
const { halangan, cari, nyalakan, matikan } = useBilikode()

const buka = computed({
  get: () => halangan.value !== null,
  set: (v) => {
    if (!v) halangan.value = null
  },
})
const nama = computed(() => (halangan.value ? cari(halangan.value.bilik)?.nama ?? '' : ''))
const pemakai = computed(() => (halangan.value?.jenis === 'port' && halangan.value.pemakai ? cari(halangan.value.pemakai)?.nama : undefined))

function lanjut(port?: number | null) {
  const h = halangan.value
  if (!h) return
  halangan.value = null
  nyalakan(h.bilik, h.skrip, port ?? undefined)
}
async function gantikan() {
  const h = halangan.value
  if (h?.jenis !== 'port' || !h.pemakai) return
  halangan.value = null
  await matikan(h.pemakai)
  nyalakan(h.bilik, h.skrip)
}
</script>

<template>
  <UModal
    v-model:open="buka"
    :title="halangan?.jenis === 'port' ? `Port ${halangan.port} sedang dipakai` : 'Alat belum terpasang'"
    :description="halangan?.jenis === 'port' ? `${pemakai ?? 'Program lain di laptop ini'} memakai port tersebut.` : `${nama} memerlukan alat berikut.`"
    :dismissible="halangan?.jenis !== 'alat'"
  >
    <template #body>
      <PasangAlat v-if="halangan?.jenis === 'alat'" :kurang="halangan.kurang" label="Unduh dan nyalakan" @selesai="lanjut()" @batal="buka = false" />
      <p v-else-if="halangan?.usul" class="text-default">
        Nyalakan {{ nama }} di port {{ halangan.usul }} supaya keduanya berjalan bersama<template v-if="pemakai">, atau matikan {{ pemakai }} lebih dulu</template>.
      </p>
    </template>
    <template v-if="halangan?.jenis === 'port'" #footer>
      <UButton v-if="halangan.usul" :label="`Pakai port ${halangan.usul}`" @click="lanjut(halangan.usul)" />
      <UButton v-if="pemakai" :label="`Matikan ${pemakai}`" color="neutral" variant="subtle" @click="gantikan" />
      <UButton label="Batal" color="neutral" variant="ghost" @click="buka = false" />
    </template>
  </UModal>
</template>
