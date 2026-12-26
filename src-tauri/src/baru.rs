//! Proyek baru: nama + stack, sisanya dikerjakan pembuat proyek resmi masing-masing.
use crate::{jalan, pindai::VersiAlat};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

type Hasil<T> = Result<T, String>;

#[derive(Serialize)]
pub struct Stack {
    pub id: &'static str,
    pub nama: &'static str,
    pub kelompok: &'static str,
    pub keterangan: &'static str,
    pub alat: &'static [&'static str],
    #[serde(skip)]
    perintah: &'static str,
    /// Dijalankan di dalam proyek setelah berkas awalnya ada.
    #[serde(skip)]
    lalu: &'static str,
}
const fn s(id: &'static str, nama: &'static str, kelompok: &'static str, keterangan: &'static str, alat: &'static [&'static str], perintah: &'static str, lalu: &'static str) -> Stack {
    Stack { id, nama, kelompok, keterangan, alat, perintah, lalu }
}
/// `{n}` nama folder, `{p}` nama paket huruf kecil dengan garis bawah.
pub const STACK: [Stack; 47] = [
    s("nuxt", "Nuxt", "Web", "Aplikasi web dengan Vue", &["bun", "node"], "bun x nuxi@latest init {n} --template minimal --packageManager bun --no-install --no-gitInit --no-modules", ""),
    s("nuxt-ui", "Nuxt UI", "Web", "Nuxt dengan komponen siap pakai", &["bun", "node"], "bun x nuxi@latest init {n} --template ui --packageManager bun --no-install --no-gitInit --no-modules", ""),
    s("next", "Next.js", "Web", "Aplikasi web dengan React dan Tailwind", &["bun", "node"], "bun x create-next-app@latest {n} --ts --app --tailwind --eslint --use-bun --skip-install --disable-git --yes", ""),
    s("sveltekit", "SvelteKit", "Web", "Aplikasi web dengan Svelte", &["bun", "node"], "bun x sv@latest create {n} --template minimal --types ts --no-add-ons --no-install", ""),
    s("react-router", "React Router", "Web", "React dengan rute dan server", &["bun", "node"], "bun x create-react-router@latest {n} --yes --no-install --no-git-init", ""),
    s("angular", "Angular", "Web", "Kerangka lengkap dari Google", &["bun", "node"], "bun x @angular/cli@latest new {n} --defaults --skip-git --skip-install", ""),
    s("vue", "Vue", "Web", "Vite, Vue, dan TypeScript", &["bun", "node"], "bun x create-vite@latest {n} --template vue-ts --no-interactive", ""),
    s("react", "React", "Web", "Vite, React, dan TypeScript", &["bun", "node"], "bun x create-vite@latest {n} --template react-ts --no-interactive", ""),
    s("svelte", "Svelte", "Web", "Vite, Svelte, dan TypeScript", &["bun", "node"], "bun x create-vite@latest {n} --template svelte-ts --no-interactive", ""),
    s("solid", "Solid", "Web", "Vite, Solid, dan TypeScript", &["bun", "node"], "bun x create-vite@latest {n} --template solid-ts --no-interactive", ""),
    s("preact", "Preact", "Web", "Vite dan React versi ringan", &["bun", "node"], "bun x create-vite@latest {n} --template preact-ts --no-interactive", ""),
    s("lit", "Lit", "Web", "Vite dan Web Components", &["bun", "node"], "bun x create-vite@latest {n} --template lit-ts --no-interactive", ""),
    s("vanilla", "TypeScript", "Web", "Vite tanpa kerangka", &["bun", "node"], "bun x create-vite@latest {n} --template vanilla-ts --no-interactive", ""),
    s("astro", "Astro", "Situs konten", "Situs cepat untuk konten", &["bun", "node"], "bun x create-astro@latest {n} --template minimal --no-install --no-git --yes --skip-houston", ""),
    s("astro-blog", "Astro Blog", "Situs konten", "Blog dengan Markdown dan RSS", &["bun", "node"], "bun x create-astro@latest {n} --template blog --no-install --no-git --yes --skip-houston", ""),
    s("starlight", "Starlight", "Situs konten", "Dokumentasi dengan Astro", &["bun", "node"], "bun x create-astro@latest {n} --template starlight --no-install --no-git --yes --skip-houston", ""),
    s("nuxt-content", "Nuxt Content", "Situs konten", "Situs Markdown dengan Vue", &["bun", "node"], "bun x nuxi@latest init {n} --template content --packageManager bun --no-install --no-gitInit --no-modules", ""),
    s("vitepress", "VitePress", "Situs konten", "Dokumentasi ringan dengan Vue", &["bun", "node"], "", "bun add --dev vitepress"),
    s("docusaurus", "Docusaurus", "Situs konten", "Dokumentasi dan blog dengan React", &["bun", "node"], "bun x create-docusaurus@latest {n} classic --typescript --skip-install --package-manager bun", ""),
    s("eleventy", "Eleventy", "Situs konten", "Situs statis sederhana", &["bun", "node"], "", "bun add --dev @11ty/eleventy"),
    s("bun", "Bun", "Server", "Server TypeScript tanpa kerangka", &["bun"], "", "bun add --dev @types/bun"),
    s("hono", "Hono", "Server", "API kecil dan cepat", &["bun"], "", "bun add hono && bun add --dev @types/bun"),
    s("elysia", "Elysia", "Server", "API dengan tipe otomatis", &["bun"], "", "bun add elysia && bun add --dev @types/bun"),
    s("express", "Express", "Server", "Kerangka Node paling umum", &["bun", "node"], "", "bun add express && bun add --dev @types/bun @types/express"),
    s("fastify", "Fastify", "Server", "API Node yang cepat", &["bun", "node"], "", "bun add fastify && bun add --dev @types/bun"),
    s("nest", "NestJS", "Server", "API Node berstruktur modul", &["bun", "node"], "bun x @nestjs/cli@latest new {n} --package-manager npm --skip-git --skip-install", ""),
    s("laravel", "Laravel", "Server", "Aplikasi web PHP dengan SQLite", &["php"], "call composer create-project laravel/laravel {n} --prefer-dist --no-interaction", ""),
    s("symfony", "Symfony", "Server", "Kerangka PHP modular", &["php"], "call composer create-project symfony/skeleton {n} --prefer-dist --no-interaction", ""),
    s("codeigniter", "CodeIgniter", "Server", "Kerangka PHP ringan", &["php"], "call composer create-project codeigniter4/appstarter {n} --prefer-dist --no-interaction", "call composer config platform.php {php} && call composer update --lock --no-interaction"),
    s("slim", "Slim", "Server", "API PHP kecil", &["php"], "", "call composer require slim/slim slim/psr7 --no-interaction"),
    s("php", "PHP", "Server", "Halaman PHP tanpa kerangka", &["php"], "", ""),
    s("python", "Flask", "Server", "Server web Python kecil", &["python"], "", ""),
    s("fastapi", "FastAPI", "Server", "API Python dengan dokumentasi otomatis", &["python"], "", ""),
    s("django", "Django", "Server", "Kerangka Python lengkap", &["python"], "", "python -m venv .venv && python -m pip install -r requirements.txt && python -m django startproject config ."),
    s("streamlit", "Streamlit", "Server", "Dasbor data dengan Python", &["python"], "", ""),
    s("go", "Go", "Server", "Server web dari pustaka bawaan", &["go"], "", ""),
    s("gin", "Gin", "Server", "API Go yang populer", &["go"], "", "go get github.com/gin-gonic/gin && go mod tidy"),
    s("echo", "Echo", "Server", "API Go yang ringkas", &["go"], "", "go get github.com/labstack/echo/v4 && go mod tidy"),
    s("axum", "Axum", "Server", "API Rust dengan Tokio", &["rust"], "cargo new {n} --vcs none", "cargo add axum && cargo add tokio --features full"),
    s("tauri", "Tauri Vue", "Desktop dan HP", "Aplikasi desktop dengan Vue dan Rust", &["bun", "node", "rust"], "bun x create-tauri-app@latest {n} --template vue-ts --manager bun --yes", ""),
    s("tauri-react", "Tauri React", "Desktop dan HP", "Aplikasi desktop dengan React dan Rust", &["bun", "node", "rust"], "bun x create-tauri-app@latest {n} --template react-ts --manager bun --yes", ""),
    s("tauri-svelte", "Tauri Svelte", "Desktop dan HP", "Aplikasi desktop dengan Svelte dan Rust", &["bun", "node", "rust"], "bun x create-tauri-app@latest {n} --template svelte-ts --manager bun --yes", ""),
    s("electron", "Electron", "Desktop dan HP", "Aplikasi desktop dengan Vue dan Node", &["bun", "node"], "bun x @quick-start/create-electron@latest {n} --template vue-ts --skip", ""),
    s("flutter", "Flutter", "Desktop dan HP", "Aplikasi Android, web, dan desktop", &["flutter"], "call flutter create --project-name {p} {n}", ""),
    s("expo", "Expo", "Desktop dan HP", "Aplikasi HP dengan React Native", &["bun", "node"], "bun x create-expo-app@latest {n} --template blank-typescript --no-install --yes", ""),
    s("wxt", "WXT", "Desktop dan HP", "Ekstensi Chrome, Edge, dan Firefox", &["bun", "node"], "bun x wxt@latest init {n} --template vue --pm bun", ""),
    s("rust", "Rust", "Desktop dan HP", "Program baris perintah", &["rust"], "cargo new {n} --vcs none", ""),
];

pub fn cari(id: &str) -> Hasil<&'static Stack> {
    STACK.iter().find(|s| s.id == id).ok_or_else(|| "Pilihan stack tidak dikenal.".into())
}

/// Nama masuk ke perintah dan jalur folder, jadi aturannya ketat.
pub fn nama_sah(n: &str) -> Hasil<()> {
    const DIPESAN: [&str; 10] = ["con", "prn", "aux", "nul", "com1", "com2", "lpt1", "lpt2", "test", "std"];
    let baik = (2..=50).contains(&n.len()) && n.starts_with(|c: char| c.is_ascii_lowercase()) && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !n.ends_with('-');
    if !baik {
        return Err("Nama memakai huruf kecil, angka, dan tanda hubung, diawali huruf. Contoh: toko-buku.".into());
    }
    if DIPESAN.contains(&n) {
        return Err("Nama itu dipakai Windows atau bahasa pemrograman. Pilih nama lain.".into());
    }
    Ok(())
}

pub fn kebutuhan(s: &Stack) -> Vec<VersiAlat> {
    // CodeIgniter 4.7 belum menerima PHP 8.6.
    let versi = |a: &str| if s.id == "codeigniter" && a == "php" { "~8.5.0" } else { "" };
    s.alat.iter().map(|a| VersiAlat { alat: a, versi: versi(a).into(), asal: "stack".into(), terpasang: None }).collect()
}

pub fn buat(lokasi: &Path, s: &Stack, nama: &str, induk: &Path, kabar: impl Fn(String) + Send + Sync + Clone + 'static) -> Hasil<PathBuf> {
    nama_sah(nama)?;
    let tujuan = induk.join(nama);
    if tujuan.exists() {
        return Err(format!("Folder {nama} sudah ada. Pilih nama lain."));
    }
    let (alat, kurang) = jalan::cocokkan(lokasi, &kebutuhan(s));
    if !kurang.is_empty() {
        return Err("Alat untuk stack ini belum terpasang.".into());
    }
    let l = jalan::lingkungan(lokasi, "proyek-baru", &alat, None)?;
    if s.perintah.is_empty() {
        fs::create_dir(&tujuan).map_err(|e| e.to_string())?;
    } else {
        let p = s.perintah.replace("{n}", nama).replace("{p}", &nama.replace('-', "_"));
        kabar(format!("$ {}", p.trim_start_matches("call ")));
        jalan::tunggu(&p, induk, &l, kabar.clone())?;
    }
    if !tujuan.is_dir() {
        return Err("Pembuat proyek selesai, tetapi foldernya tidak ada.".into());
    }
    lengkapi(s.id, nama, &tujuan, &alat).map_err(|e| format!("Berkas proyek tidak bisa ditulis: {e}"))?;
    if !s.lalu.is_empty() {
        let php = alat.iter().find(|a| a.0 == "php").map_or("", |a| a.1.as_str());
        let lalu = s.lalu.replace("{php}", php);
        kabar(format!("$ {}", lalu.replace("call ", "")));
        let l = jalan::lingkungan(lokasi, "proyek-baru", &alat, Some(&tujuan))?;
        jalan::tunggu(&lalu, &tujuan, &l, kabar.clone())?;
    }
    kabar("Versi alat dicatat di dalam proyek.".into());
    Ok(tujuan)
}

/// Menulis berkas awal yang belum ada, dan mengunci versi alat di dalam proyek.
fn lengkapi(stack: &str, nama: &str, f: &Path, alat: &[(String, String)]) -> std::io::Result<()> {
    let versi = |a: &str| alat.iter().find(|x| x.0 == a).map(|x| x.1.as_str());
    let tulis = |n: &str, isi: String| if f.join(n).exists() { Ok(()) } else { fs::write(f.join(n), isi) };
    let paket_js = |dev: &str| format!("{{\n  \"name\": \"{nama}\",\n  \"private\": true,\n  \"type\": \"module\",\n  \"scripts\": {{\n    \"dev\": \"{dev}\"\n  }}\n}}\n");
    let server_js = "bun --hot index.ts --port 3000";
    match stack {
        "bun" | "hono" | "elysia" | "express" | "fastify" => {
            tulis("package.json", paket_js(if stack == "express" || stack == "fastify" { "bun --watch index.ts --port 3000" } else { server_js }))?;
            tulis("index.ts", match stack {
                "hono" => include_str!("../contoh/hono.ts"),
                "elysia" => include_str!("../contoh/elysia.ts"),
                "express" => include_str!("../contoh/express.ts"),
                "fastify" => include_str!("../contoh/fastify.ts"),
                _ => include_str!("../contoh/bun.ts"),
            }.into())?;
        }
        "vitepress" => {
            tulis("package.json", paket_js("vitepress dev"))?;
            tulis("index.md", format!("# {nama}\n\nUbah berkas ini untuk mulai menulis.\n"))?;
        }
        "eleventy" => {
            tulis("package.json", paket_js("eleventy --serve"))?;
            tulis("index.md", format!("---\ntitle: {nama}\n---\n\n# {nama}\n\nUbah berkas ini untuk mulai menulis.\n"))?;
        }
        "go" | "gin" | "echo" => {
            tulis("go.mod", format!("module {nama}\n\ngo {}\n", versi("go").unwrap_or("1.26")))?;
            tulis("main.go", match stack {
                "gin" => include_str!("../contoh/gin.go"),
                "echo" => include_str!("../contoh/echo.go"),
                _ => include_str!("../contoh/http.go"),
            }.into())?;
            tulis(".gitignore", "*.exe\n.env\n".into())?;
        }
        "python" => {
            tulis("requirements.txt", "flask\n".into())?;
            tulis("app.py", include_str!("../contoh/flask.py").into())?;
        }
        "fastapi" => {
            tulis("requirements.txt", "fastapi\nuvicorn\n".into())?;
            tulis("main.py", include_str!("../contoh/fastapi.py").into())?;
        }
        "streamlit" => {
            tulis("requirements.txt", "streamlit\n".into())?;
            tulis("app.py", format!("import streamlit as st\n\nst.title(\"{nama}\")\nst.write(\"Ubah app.py untuk mulai membuat dasbor.\")\n"))?;
        }
        "slim" => {
            tulis("composer.json", "{\n    \"require\": {}\n}\n".into())?;
            fs::create_dir(f.join("public"))?;
            tulis("public/index.php", include_str!("../contoh/slim.php").into())?;
        }
        "django" => tulis("requirements.txt", "django\n".into())?,
        "php" => tulis("index.php", "<?php\n\necho 'Halo dari PHP ' . PHP_VERSION;\n".into())?,
        // `cargo new` sudah menulis main.rs, jadi yang ini sengaja diganti.
        "axum" => fs::write(f.join("src/main.rs"), include_str!("../contoh/axum.rs"))?,
        _ => {}
    }
    if versi("python").is_some() {
        tulis(".gitignore", ".venv\n__pycache__\n.env\ndb.sqlite3\n".into())?;
    }
    if versi("php").is_some() {
        tulis(".gitignore", "vendor\n.env\n".into())?;
    }
    if versi("bun").is_some() {
        tulis(".gitignore", "node_modules\n.env\ndist\n.vitepress/cache\n_site\n".into())?;
    }
    if let Some(v) = versi("python") {
        tulis(".python-version", format!("{v}\n"))?;
    }
    if let Some(v) = versi("node") {
        tulis(".nvmrc", format!("{v}\n"))?;
    }
    if let Some(v) = versi("rust") {
        tulis("rust-toolchain.toml", format!("[toolchain]\nchannel = \"{v}\"\n"))?;
    }
    if let Some(v) = versi("flutter") {
        tulis(".fvmrc", format!("{{\n  \"flutter\": \"{v}\"\n}}\n"))?;
    }
    if versi("rust").is_some() {
        tulis(".gitignore", "target\n".into())?;
    }
    if let Some(v) = versi("bun") {
        let p = f.join("package.json");
        let mut j: serde_json::Value = serde_json::from_slice(&fs::read(&p)?)?;
        j["packageManager"] = format!("bun@{v}").into();
        fs::write(p, serde_json::to_string_pretty(&j)? + "\n")?;
    }
    Ok(())
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn nama_ditolak_dan_diterima() {
        for n in ["toko-buku", "app2"] {
            assert!(nama_sah(n).is_ok(), "{n}");
        }
        for n in ["", "a", "Toko", "a b", "../x", "a&b", "con", "2toko", "x-", "a\"b", "a%b"] {
            assert!(nama_sah(n).is_err(), "{n}");
        }
    }
    /// Membuat dan menyalakan stack sungguhan:
    /// UJI_LOKASI=E:/Bilikode UJI_FOLDER=E:/uji UJI_STACK=next,astro cargo test stack_sungguhan -- --ignored --nocapture
    #[test]
    #[ignore]
    fn stack_sungguhan() {
        use std::{sync::mpsc, time::{Duration, Instant}};
        let v = |n: &str| std::env::var(n).unwrap();
        let (lokasi, folder) = (PathBuf::from(v("UJI_LOKASI")), PathBuf::from(v("UJI_FOLDER")));
        let mut gagal = Vec::new();
        for id in v("UJI_STACK").split(',') {
            let nama = format!("uji-{id}");
            let mulai = Instant::now();
            let kerja = || -> Hasil<String> {
                for k in jalan::cocokkan(&lokasi, &kebutuhan(cari(id)?)).1 {
                    let c = crate::sumber::cari(&k.alat, &k.minta)?;
                    crate::sumber::pasang(&lokasi, &c, &Default::default(), &|_, _| {})?;
                }
                let f = buat(&lokasi, cari(id)?, &nama, &folder, |t| println!("    {t}"))?;
                let p = crate::pindai::baca_proyek(&f).ok_or("jenis tidak dikenali")?;
                let (ada, _) = jalan::cocokkan(&lokasi, &p.alat);
                let l = jalan::lingkungan(&lokasi, &p.id, &ada, Some(&f))?;
                let skrip = p.skrip.first().ok_or("tanpa skrip")?.nama.clone();
                let bilik = lokasi.join("bilik").join(&p.id);
                // Port dipindah supaya pilihan port tiap kerangka ikut teruji.
                let port = p.port.map(|n| jalan::port_berikutnya(n + 100, &[]).unwrap());
                let c = jalan::susun(&p, &skrip, port, &bilik).or_else(|_| jalan::susun(&p, &skrip, None, &bilik))?;
                println!("  {:?} port {:?} -> {port:?}: {c}", p.jenis, p.port);
                let (kirim, terima) = mpsc::channel();
                let penyala = jalan::Penyala::default();
                penyala.nyalakan(&p.id, &c, &f, &l, port, move |k| drop(kirim.send(k)))?;
                let hasil = loop {
                    match terima.recv_timeout(Duration::from_secs(1200)) {
                        Ok(jalan::Kabar::Menyala { port, .. }) => break Ok(format!("menyala di {port:?}, bawaan {:?}", p.port)),
                        Ok(jalan::Kabar::Berhenti { galat, .. }) => break if p.port.is_none() && galat.is_none() { Ok("selesai".into()) } else { Err(format!("berhenti: {galat:?}")) },
                        Ok(jalan::Kabar::Log { teks, .. }) => println!("    {teks}"),
                        Err(_) => break Err("terlalu lama".into()),
                    }
                };
                penyala.matikan(&p.id);
                std::thread::sleep(Duration::from_secs(1));
                let _ = fs::remove_dir_all(&bilik);
                hasil
            };
            let h = kerja();
            println!("HASIL {id}: {h:?} ({} dtk)", mulai.elapsed().as_secs());
            if h.is_err() {
                gagal.push(id.to_string());
            }
            let _ = fs::remove_dir_all(folder.join(&nama));
        }
        assert!(gagal.is_empty(), "{gagal:?}");
    }
    #[test]
    fn versi_dikunci_dan_terbaca_lagi() {
        let d = tempfile::tempdir().unwrap();
        lengkapi("bun", "halo", d.path(), &[("bun".into(), "1.4.4".into())]).unwrap();
        let p = crate::pindai::baca_proyek(d.path()).unwrap();
        assert_eq!((p.alat[0].alat, p.alat[0].versi.as_str(), p.port), ("bun", "1.4.4", Some(3000)));
        let d = tempfile::tempdir().unwrap();
        lengkapi("go", "halo", d.path(), &[("go".into(), "1.27.5".into())]).unwrap();
        assert_eq!(crate::pindai::baca_proyek(d.path()).unwrap().alat[0].versi, "1.27.5+");
    }
}
