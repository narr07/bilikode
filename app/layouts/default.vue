<script setup lang="ts">
const { asli, bilik, alat, lokasi, ruangKosong } = useBilikode()
const menyala = computed(() => bilik.value.filter(b => b.status === 'menyala').length)
const menu = computed(() => [
  { label: 'Bilik', icon: 'i-lucide-layout-grid', to: '/', badge: menyala.value ? `${menyala.value} menyala` : undefined, active: useRoute().path === '/' || useRoute().path.startsWith('/bilik') },
  { label: 'GitHub', icon: 'i-simple-icons-github', to: '/github' },
  { label: 'Alat', icon: 'i-lucide-wrench', to: '/alat', badge: String(alat.value.length) },
  { label: 'Disk', icon: 'i-lucide-hard-drive', to: '/disk' },
  { label: 'Pengaturan', icon: 'i-lucide-settings', to: '/pengaturan' },
])
</script>

<template>
  <UDashboardGroup>
    <UDashboardSidebar collapsible :default-size="17" :min-size="14" :max-size="22" class="bg-elevated/40">
      <template #header="{ collapsed }">
        <PenghuniBilik v-if="collapsed" status="menyala" class="mx-auto h-6" />
        <LogoBilikode v-else />
      </template>
      <template #default="{ collapsed }">
        <UNavigationMenu :items="menu" :collapsed="collapsed" orientation="vertical" tooltip />
      </template>
      <template #footer="{ collapsed }">
        <div v-if="!collapsed" class="min-w-0 space-y-2 text-sm">
          <UBadge v-if="!asli" label="Data contoh" icon="i-lucide-flask-conical" color="warning" variant="subtle" />
          <p class="truncate font-mono text-muted">{{ lokasi }}</p>
          <p v-if="ruangKosong !== null" class="text-muted">{{ ukuran(ruangKosong) }} kosong</p>
        </div>
      </template>
    </UDashboardSidebar>
    <slot />
    <DialogHalangan />
    <DialogPembaruan />
  </UDashboardGroup>
</template>
