<script setup lang="ts">
import type { Repo } from '~/types/bilik'

const { bilik, folderProyek, akunGithub, masukGithub, daftarRepo, klon, bukaRepo } = useBilikode()
const toast = useToast()
const SIMPANAN = 'github-repo'
// Daftar terakhir langsung ditampilkan, lalu diperbarui di belakang.
const simpanan = useState<{ akun: string | null, repo: Repo[] }>('github', () => {
  try {
    return JSON.parse(localStorage.getItem(SIMPANAN) ?? '') as { akun: string | null, repo: Repo[] }
  }
  catch {
    return { akun: null, repo: [] }
  }
})
const akun = computed(() => simpanan.value.akun)
const repo = computed(() => simpanan.value.repo)
const memuat = ref(true)
const masuk = ref(false)
const galat = ref<string | null>(null)
const cari = ref('')
const dipilih = ref<Repo | null>(null)
const tujuan = ref(folderProyek.value[0])
const mengklon = ref(false)
const tanggal = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium' })

const lokal = computed(() => new Map(bilik.value.filter(b => b.git?.github).map(b => [b.git!.github!.toLowerCase(), b])))
const cocok = computed(() => repo.value.filter(r => `${r.nama} ${r.keterangan ?? ''}`.toLowerCase().includes(cari.value.toLowerCase())))
// Menggambar ratusan baris sekaligus membuat halaman terasa lambat.
const batas = ref(30)
watch(cari, () => {
  batas.value = 30
})
const buka = computed({
  get: () => dipilih.value !== null,
  set: (v) => {
    if (!v && !mengklon.value) dipilih.value = null
  },
})

async function muat() {
  memuat.value = true
  galat.value = null
  try {
    // Diminta bersamaan. Galat daftar hanya berarti bila akunnya memang sudah masuk.
    const daftar = daftarRepo().then(isi => ({ isi, salah: null }), (salah: unknown) => ({ isi: [], salah }))
    const nama = await akunGithub()
    const { isi, salah } = await daftar
    if (nama && salah) throw salah
    simpanan.value = { akun: nama, repo: nama ? isi : [] }
    if (nama) localStorage.setItem(SIMPANAN, JSON.stringify(simpanan.value))
    else localStorage.removeItem(SIMPANAN)
  }
  catch (e) {
    galat.value = pesanGalat(e)
  }
  finally {
    memuat.value = false
  }
}
async function login() {
  masuk.value = true
  try {
    await masukGithub()
  }
  catch (e) {
    galat.value = pesanGalat(e)
    return
  }
  finally {
    masuk.value = false
  }
  await muat()
}
function pilih(r: Repo) {
  tujuan.value = folderProyek.value[0]
  dipilih.value = r
}
async function mulaiKlon() {
  if (!dipilih.value || !tujuan.value) return
  mengklon.value = true
  try {
    const jalur = await klon(dipilih.value.nama, tujuan.value)
    toast.add({ title: 'Repo sudah di laptop', description: jalur, icon: 'i-lucide-check', color: 'success' })
    dipilih.value = null
  }
  catch (e) {
    toast.add({ title: 'Clone gagal', description: pesanGalat(e), icon: 'i-lucide-triangle-alert', color: 'error', duration: 0 })
  }
  finally {
    mengklon.value = false
  }
}
onMounted(muat)
</script>

<template>
  <UDashboardPanel id="github">
    <template #header>
      <UDashboardNavbar title="GitHub">
        <template #leading><UDashboardSidebarCollapse /></template>
        <template v-if="akun" #right>
          <UInput v-model="cari" icon="i-lucide-search" placeholder="Cari repo" aria-label="Cari repo" class="w-56" />
          <UButton icon="i-lucide-refresh-cw" label="Muat ulang" color="neutral" variant="ghost" :loading="memuat" @click="muat" />
        </template>
      </UDashboardNavbar>
    </template>
    <template #body>
      <UAlert v-if="galat" color="error" variant="subtle" icon="i-lucide-triangle-alert" title="GitHub tidak bisa dibuka" :description="galat" :actions="[{ label: 'Coba lagi', color: 'neutral', variant: 'subtle', onClick: () => muat() }]" />
      <div v-if="memuat && !repo.length" class="space-y-3" aria-label="Memuat repo"><USkeleton v-for="n in 6" :key="n" class="h-14" /></div>
      <UEmpty
        v-else-if="!akun && !galat && !memuat"
        icon="i-simple-icons-github"
        title="Sambungkan akun GitHub"
        description="Login dibuka di jendela GitHub CLI dan peramban. Bilikode tidak menyimpan kata sandi atau token Anda."
        :actions="[{ label: 'Masuk ke GitHub', loading: masuk, onClick: () => login() }]"
      />
      <template v-else-if="akun">
        <p class="text-muted">{{ repo.length }} repo milik <span class="font-medium text-highlighted">{{ akun }}</span></p>
        <div class="divide-y divide-default">
          <div v-for="r in cocok.slice(0, batas)" :key="r.nama" class="flex items-center gap-4 py-3">
            <div class="min-w-0 flex-1">
              <p class="flex items-center gap-2">
                <ULink as="button" class="truncate font-medium text-highlighted" @click="bukaRepo(r.nama)">{{ r.nama.split('/')[1] }}</ULink>
                <UBadge v-if="r.privat" label="Privat" icon="i-lucide-lock" color="neutral" variant="subtle" size="sm" />
                <UBadge v-if="r.arsip" label="Arsip" color="neutral" variant="outline" size="sm" />
              </p>
              <p class="truncate text-sm text-muted">{{ r.keterangan || 'Tanpa keterangan' }}</p>
            </div>
            <span v-if="r.diperbarui" class="hidden text-sm text-muted sm:block">{{ tanggal.format(new Date(r.diperbarui)) }}</span>
            <div class="flex w-32 justify-end">
              <UButton v-if="lokal.get(r.nama.toLowerCase())" :to="`/bilik/${lokal.get(r.nama.toLowerCase())!.id}`" label="Buka bilik" color="neutral" variant="ghost" />
              <UButton v-else label="Clone" icon="i-lucide-download" variant="subtle" :aria-label="`Clone ${r.nama}`" @click="pilih(r)" />
            </div>
          </div>
        </div>
        <UButton v-if="cocok.length > batas" :label="`Tampilkan ${Math.min(50, cocok.length - batas)} lagi`" color="neutral" variant="subtle" class="self-center" @click="batas += 50" />
        <UEmpty v-if="!cocok.length" icon="i-lucide-search-x" title="Tidak ada repo yang cocok" />
      </template>

      <UModal v-model:open="buka" :title="`Clone ${dipilih?.nama ?? ''}`" description="Kode disalin ke folder baru. Paket dan skripnya tidak dijalankan." :dismissible="!mengklon">
        <template #body>
          <UFormField v-if="folderProyek.length" label="Simpan di"><USelect v-model="tujuan" :items="folderProyek" class="w-full font-mono" :disabled="mengklon" /></UFormField>
          <p v-else class="text-muted">Tambahkan folder proyek di Pengaturan lebih dulu.</p>
        </template>
        <template #footer>
          <UButton label="Clone" icon="i-lucide-download" :disabled="!tujuan" :loading="mengklon" @click="mulaiKlon" />
          <UButton label="Batal" color="neutral" variant="ghost" :disabled="mengklon" @click="dipilih = null" />
        </template>
      </UModal>
    </template>
  </UDashboardPanel>
</template>
