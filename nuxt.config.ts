export default defineNuxtConfig({
  modules: ['@nuxt/ui', '@nuxt/eslint'],
  ssr: false,
  ignore: ['**/src-tauri/**'],
  devtools: { enabled: false },
  telemetry: false,
  compatibilityDate: '2026-11-01',
  css: ['~/assets/css/main.css'],
  // Port khusus supaya tidak berebut dengan proyek lain di 3000 dan 3001.
  devServer: { port: 3210 },
  vite: { clearScreen: false },
  app: {
    head: {
      htmlAttrs: { lang: 'id' },
      title: 'Bilikode',
      meta: [{ name: 'description', content: 'Satu proyek, satu bilik.' }],
      link: [
        { rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' },
        { rel: 'icon', href: '/favicon.ico', sizes: '32x32' },
      ],
    },
  },
  // Aplikasi harus tampil utuh tanpa internet: ikon dan huruf dibundel.
  icon: {
    provider: 'none',
    fallbackToApi: false,
    clientBundle: { scan: { globInclude: ['app/**/*.{vue,ts}'] }, sizeLimitKb: 512 },
  },
  fonts: { providers: { google: false, googleicons: false, bunny: false, fontshare: false, fontsource: false, adobe: false } },
})
