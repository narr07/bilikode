//! Mengenali proyek dari berkasnya. Hanya membaca, tidak menjalankan apa pun.
use serde::Serialize;
use serde_json::Value;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct VersiAlat {
    pub alat: &'static str,
    /// Kosong bila proyek tidak menyebut versi.
    pub versi: String,
    pub asal: String,
    /// Versi terpasang yang akan dipakai; diisi setelah folder Bilikode diketahui.
    pub terpasang: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct Skrip {
    pub nama: String,
    pub perintah: String,
    /// Dari "scripts" di package.json, dijalankan lewat pemasang paketnya.
    #[serde(skip)]
    pub dari_paket: bool,
}

#[derive(Serialize, Clone)]
pub struct Proyek {
    pub id: String,
    pub nama: String,
    pub jalur: String,
    pub jenis: Vec<&'static str>,
    pub port: Option<u16>,
    pub alat: Vec<VersiAlat>,
    pub skrip: Vec<Skrip>,
    pub peringatan: Option<String>,
    #[serde(skip)]
    pub pemasang: Option<String>,
    /// Folder yang bisa dibuat ulang, relatif terhadap proyek.
    pub folder: Vec<String>,
    /// Nama variabel di .env. Nilainya sengaja tidak pernah dikirim ke tampilan.
    pub lingkungan: Vec<String>,
}

const DILEWATI: [&str; 10] = ["node_modules", "target", "vendor", "dist", "build", ".git", ".nuxt", ".output", ".venv", ".dart_tool"];
const BISA_DIBUAT_ULANG: [&str; 9] = ["node_modules", "target", "vendor", "build", "dist", ".nuxt", ".output", ".venv", ".dart_tool"];

fn teks(p: &Path) -> Option<String> {
    // Berkas konfigurasi wajar tidak sebesar ini; hindari memuat berkas raksasa.
    if fs::metadata(p).ok()?.len() > 2_000_000 {
        return None;
    }
    fs::read_to_string(p).ok().map(|s| s.trim_start_matches('\u{feff}').to_string())
}
fn json(p: &Path) -> Option<Value> {
    serde_json::from_str(&teks(p)?).ok()
}
fn baca_toml(p: &Path) -> Option<toml::Table> {
    teks(p)?.parse().ok()
}

/// Angka setelah `kunci`, melewati spasi, titik dua, sama dengan, dan kutip.
fn angka_setelah(s: &str, kunci: &str) -> Option<u16> {
    s.match_indices(kunci).find_map(|(i, _)| {
        let sisa = s[i + kunci.len()..].trim_start_matches([' ', ':', '=', '"', '\'']);
        let n: String = sisa.chars().take_while(char::is_ascii_digit).collect();
        n.parse().ok().filter(|p| *p > 0)
    })
}

fn bersih(v: &str) -> String {
    v.trim().trim_start_matches('v').split('+').next().unwrap_or("").to_string()
}

fn alat_js(f: &Path, paket: &Value, alat: &mut Vec<VersiAlat>) -> (String, Option<String>) {
    let ada = |n: &str| f.join(n).exists();
    let kunci: Vec<(&str, &'static str)> = [("bun.lock", "bun"), ("bun.lockb", "bun"), ("pnpm-lock.yaml", "pnpm"), ("package-lock.json", "npm")]
        .into_iter()
        .filter(|(n, _)| ada(n))
        .collect();
    let diminta = paket["packageManager"].as_str().and_then(|s| s.split_once('@'));
    let pemasang = match diminta {
        Some((n, v)) => {
            let nama = match n {
                "bun" => Some("bun"),
                "pnpm" => Some("pnpm"),
                _ => None,
            };
            if let Some(alat_ini) = nama {
                alat.push(VersiAlat { alat: alat_ini, versi: bersih(v), asal: "package.json".into(), terpasang: None });
            }
            n.to_string()
        }
        None => {
            if let Some((berkas, n)) = kunci.first().filter(|k| k.1 != "npm") {
                alat.push(VersiAlat { alat: n, versi: String::new(), asal: berkas.to_string(), terpasang: None });
            }
            kunci.first().map(|k| k.1.to_string()).unwrap_or_else(|| "npm".into())
        }
    };
    let node = [".nvmrc", ".node-version"]
        .iter()
        .find_map(|n| teks(&f.join(n)).map(|v| (bersih(&v), n.to_string())))
        .or_else(|| paket["engines"]["node"].as_str().map(|v| (v.to_string(), "package.json (engines)".into())));
    if let Some((versi, asal)) = node {
        alat.push(VersiAlat { alat: "node", versi, asal, terpasang: None });
    } else if pemasang != "bun" || ["nuxt", "vite", "next", "astro"].iter().any(|n| paket["dependencies"][n].is_string() || paket["devDependencies"][n].is_string()) {
        // Perangkat baris perintahnya ditulis untuk Node, juga saat paketnya dipasang Bun.
        alat.push(VersiAlat { alat: "node", versi: String::new(), asal: "package.json".into(), terpasang: None });
    }
    let mut jenis: Vec<&str> = kunci.iter().map(|k| k.1).collect();
    jenis.dedup();
    let peringatan = (jenis.len() > 1).then(|| {
        let nama: Vec<&str> = kunci.iter().map(|k| k.0).collect();
        format!("Ada {} sekaligus. Bilikode mengikuti {pemasang}.", nama.join(" dan "))
    });
    (pemasang, peringatan)
}

fn rust(f: &Path) -> Option<VersiAlat> {
    let cargo = baca_toml(&f.join("Cargo.toml"))?;
    if let Some(v) = baca_toml(&f.join("rust-toolchain.toml")).and_then(|t| t.get("toolchain")?.get("channel")?.as_str().map(String::from)) {
        return Some(VersiAlat { alat: "rust", versi: v, asal: "rust-toolchain.toml".into(), terpasang: None });
    }
    let minimum = cargo.get("package").and_then(|p| p.get("rust-version")).and_then(|v| v.as_str());
    Some(match minimum {
        Some(v) => VersiAlat { alat: "rust", versi: format!("{v}+"), asal: "Cargo.toml (minimum)".into(), terpasang: None },
        None => VersiAlat { alat: "rust", versi: String::new(), asal: "Cargo.toml".into(), terpasang: None },
    })
}

fn go(f: &Path) -> Option<VersiAlat> {
    let isi = teks(&f.join("go.mod"))?;
    let baris = |awal: &str| isi.lines().find_map(|b| b.trim().strip_prefix(awal).map(|v| v.trim().trim_start_matches("go").to_string()));
    Some(match (baris("toolchain "), baris("go ")) {
        (Some(v), _) => VersiAlat { alat: "go", versi: v, asal: "go.mod".into(), terpasang: None },
        (None, Some(v)) => VersiAlat { alat: "go", versi: format!("{v}+"), asal: "go.mod (minimum)".into(), terpasang: None },
        _ => VersiAlat { alat: "go", versi: String::new(), asal: "go.mod".into(), terpasang: None },
    })
}

fn php(f: &Path) -> Option<VersiAlat> {
    let Some(c) = json(&f.join("composer.json")) else {
        return f.join("index.php").exists().then(|| VersiAlat { alat: "php", versi: String::new(), asal: "index.php".into(), terpasang: None });
    };
    let v = c["config"]["platform"]["php"].as_str().or_else(|| c["require"]["php"].as_str());
    Some(VersiAlat { alat: "php", versi: v.unwrap_or("").into(), asal: "composer.json".into(), terpasang: None })
}

fn python(f: &Path) -> Option<VersiAlat> {
    let buat = |versi: String, asal: &str| Some(VersiAlat { alat: "python", versi, asal: asal.into(), terpasang: None });
    if let Some(v) = teks(&f.join(".python-version")) {
        return buat(v.lines().next().unwrap_or("").trim().into(), ".python-version");
    }
    if let Some(t) = baca_toml(&f.join("pyproject.toml")) {
        let v = t.get("project").and_then(|p| p.get("requires-python")).and_then(|v| v.as_str()).unwrap_or("");
        return buat(v.into(), "pyproject.toml");
    }
    f.join("requirements.txt").exists().then(|| buat(String::new(), "requirements.txt")).flatten()
}

fn flutter(f: &Path) -> Option<VersiAlat> {
    let isi = teks(&f.join("pubspec.yaml"))?;
    if !isi.contains("sdk: flutter") {
        return None;
    }
    if let Some(v) = json(&f.join(".fvmrc")).and_then(|j| j["flutter"].as_str().map(String::from)) {
        return Some(VersiAlat { alat: "flutter", versi: v, asal: ".fvmrc".into(), terpasang: None });
    }
    let mut di_lingkungan = false;
    let versi = isi.lines().find_map(|b| {
        if !b.starts_with(' ') && !b.trim().is_empty() {
            di_lingkungan = b.starts_with("environment:");
        }
        b.trim().strip_prefix("flutter:").filter(|_| di_lingkungan).map(|v| v.trim().trim_matches(['"', '\'']).to_string())
    });
    Some(VersiAlat { alat: "flutter", versi: versi.unwrap_or_default(), asal: "pubspec.yaml".into(), terpasang: None })
}

fn skrip_js(paket: &Value) -> Vec<Skrip> {
    const OTOMATIS: [&str; 5] = ["preinstall", "install", "postinstall", "prepare", "prepublishOnly"];
    let mut s: Vec<Skrip> = paket["scripts"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(n, _)| !OTOMATIS.contains(&n.as_str()))
        .filter_map(|(n, v)| Some(Skrip { nama: n.clone(), perintah: v.as_str()?.into(), dari_paket: true }))
        .collect();
    s.sort_by_key(|x| (x.nama != "dev", !x.nama.ends_with(":dev"), x.nama != "start"));
    s
}

pub fn baca_proyek(f: &Path) -> Option<Proyek> {
    let paket = json(&f.join("package.json"));
    let tauri = json(&f.join("src-tauri/tauri.conf.json"));
    let mut alat = Vec::new();
    let mut jenis = Vec::new();
    let mut skrip = Vec::new();
    let mut peringatan = None;
    let mut pemasang = None;
    if tauri.is_some() {
        jenis.push("Tauri");
    }
    if let Some(p) = &paket {
        let dep = |n: &str| p["dependencies"][n].is_string() || p["devDependencies"][n].is_string();
        let kerangka = [("nuxt", "Nuxt"), ("next", "Next.js"), ("astro", "Astro"), ("@sveltejs/kit", "SvelteKit"), ("@angular/core", "Angular"), ("electron", "Electron"), ("expo", "Expo")];
        jenis.push(kerangka.iter().find(|k| dep(k.0)).map_or("Node", |k| k.1));
        let (m, w) = alat_js(f, p, &mut alat);
        (pemasang, peringatan) = (Some(m), w);
        skrip = skrip_js(p);
        if tauri.is_some() {
            // Yang dibuka lebih dulu adalah aplikasi desktopnya, bukan hanya halaman webnya.
            match skrip.iter().position(|s| s.perintah.contains("tauri dev")) {
                Some(i) => skrip[..=i].rotate_right(1),
                None if p["scripts"]["tauri"].is_string() => {
                    let m = pemasang.as_deref().unwrap_or("npm");
                    let awal = if m == "npm" { "call npm" } else { m };
                    skrip.insert(0, Skrip { nama: "desktop".into(), perintah: format!("{awal} run tauri dev"), dari_paket: false });
                }
                None => {}
            }
        }
    }
    let tambah = |n: &str, c: &str| Skrip { nama: n.into(), perintah: c.into(), dari_paket: false };
    if let Some(v) = rust(f).or_else(|| rust(&f.join("src-tauri"))) {
        alat.push(v);
        if tauri.is_none() {
            jenis.push("Rust");
            skrip.push(tambah("jalankan", "cargo run"));
        }
    }
    if let Some(v) = go(f) {
        alat.push(v);
        jenis.push("Go");
        skrip.push(tambah("jalankan", "go run ."));
    }
    if let Some(v) = php(f) {
        alat.push(v);
        jenis.push("PHP");
        if f.join("artisan").exists() {
            // Halaman Laravel dibuka lewat artisan; skrip Vite hanya pendampingnya.
            skrip.insert(0, tambah("layani", "php artisan serve"));
        } else if let Some(c) = [("spark", "php spark serve"), ("public/index.php", "php -S localhost:8000 -t public"), ("index.php", "php -S localhost:8000")].iter().find(|x| f.join(x.0).exists()) {
            skrip.insert(0, tambah("layani", c.1));
        }
    }
    if let Some(v) = python(f) {
        alat.push(v);
        jenis.push("Python");
        if let Some(n) = ["manage.py", "app.py", "main.py"].iter().find(|n| f.join(n).exists()) {
            let streamlit = teks(&f.join("requirements.txt")).is_some_and(|r| r.lines().any(|b| b.starts_with("streamlit")));
            skrip.push(tambah("jalankan", &match *n {
                "manage.py" => "python manage.py runserver".into(),
                n if streamlit => format!("python -m streamlit run {n} --server.headless true"),
                n => format!("python {n}"),
            }));
        }
    }
    if let Some(v) = flutter(f) {
        alat.push(v);
        jenis.push("Flutter");
        skrip.push(tambah("jalankan", "flutter run"));
    }
    if jenis.is_empty() {
        return None;
    }
    let port = tauri
        .as_ref()
        .and_then(|t| angka_setelah(t["build"]["devUrl"].as_str()?, "localhost"))
        .or_else(|| skrip.first().and_then(|s| angka_setelah(&s.perintah, "--port")))
        .or_else(|| ["nuxt.config.ts", "nuxt.config.js", "vite.config.ts", "vite.config.js"].iter().find_map(|n| angka_setelah(&teks(&f.join(n))?, "port:")))
        .or_else(|| skrip.first().and_then(|s| match s.perintah.as_str() {
            p if p.contains("nuxt dev") => Some(3000),
            p if p.contains("next dev") || p.contains("docusaurus start") || p.contains("nest start") || p.starts_with("wxt") => Some(3000),
            p if p.contains("astro dev") => Some(4321),
            p if p.contains("ng serve") => Some(4200),
            p if p.contains("expo start") => Some(8081),
            p if p.contains("eleventy --serve") || p.contains("spark serve") => Some(8080),
            p if p.contains("php -S localhost:") => angka_setelah(p, "localhost"),
            p if p.contains("streamlit run") => Some(8501),
            p if p.contains("vite") || p.contains("react-router dev") => Some(5173),
            p if p.starts_with("cargo run") => angka_setelah(&teks(&f.join("src/main.rs"))?, "\"PORT\").unwrap_or_else(|_| "),
            p if p.starts_with("go run") => angka_setelah(&teks(&f.join("main.go"))?, "port ="),
            "python main.py" => angka_setelah(&teks(&f.join("main.py"))?, "\"PORT\", "),
            "python app.py" => angka_setelah(&teks(&f.join("app.py"))?, "\"PORT\", ").or_else(|| teks(&f.join("app.py"))?.contains("Flask(").then_some(5000)),
            p if p.contains("artisan serve") || p.contains("runserver") => Some(8000),
            _ => None,
        }));
    let folder = ["", "src-tauri/", "docs/"]
        .iter()
        .flat_map(|a| BISA_DIBUAT_ULANG.iter().map(move |n| format!("{a}{n}")))
        .filter(|n| f.join(n).is_dir())
        .collect();
    let lingkungan = teks(&f.join(".env"))
        .map(|s| s.lines().filter_map(|b| b.trim().strip_prefix("export ").unwrap_or(b.trim()).split_once('=')).map(|(n, _)| n.trim().to_string()).filter(|n| !n.is_empty() && !n.starts_with('#')).collect())
        .unwrap_or_default();
    let mut h = DefaultHasher::new();
    f.to_string_lossy().to_lowercase().hash(&mut h);
    Some(Proyek {
        id: format!("{:016x}", h.finish()),
        nama: f.file_name()?.to_string_lossy().into_owned(),
        jalur: f.to_string_lossy().into_owned(),
        jenis,
        port,
        alat,
        skrip,
        peringatan,
        pemasang,
        folder,
        lingkungan,
    })
}

/// Folder AppData yang dipakai aplikasi Tauri proyek ini. Versi terpasangnya memakai folder yang sama.
pub fn data_aplikasi(akar: &Path) -> Vec<String> {
    let Some(id) = json(&akar.join("src-tauri/tauri.conf.json")).and_then(|t| t["identifier"].as_str().map(String::from)) else { return vec![] };
    if !id.contains('.') || !id.chars().all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)) {
        return vec![];
    }
    ["APPDATA", "LOCALAPPDATA"].iter().filter_map(|v| Some(Path::new(&std::env::var_os(v)?).join(&id))).filter(|f| f.is_dir()).map(|f| f.to_string_lossy().into_owned()).collect()
}

/// Anak langsung folder induk; bila bukan proyek, dicoba satu tingkat lagi di dalamnya.
pub fn pindai(induk: &Path) -> Result<Vec<Proyek>, String> {
    let anak = |f: &Path| -> std::io::Result<Vec<PathBuf>> {
        let mut a: Vec<PathBuf> = fs::read_dir(f)?
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| !DILEWATI.contains(&e.file_name().to_string_lossy().as_ref()))
            .map(|e| e.path())
            .collect();
        a.sort();
        Ok(a)
    };
    let mut hasil = Vec::new();
    for f in anak(induk).map_err(|e| format!("Folder {} tidak bisa dibaca: {e}", induk.display()))? {
        match baca_proyek(&f) {
            Some(p) => hasil.push(p),
            None => hasil.extend(anak(&f).unwrap_or_default().iter().filter_map(|x| baca_proyek(x))),
        }
    }
    Ok(hasil)
}

#[cfg(test)]
mod uji {
    use super::*;

    fn buat(isi: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (n, s) in isi {
            let p = d.path().join(n);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, s).unwrap();
        }
        d
    }
    fn versi(d: &tempfile::TempDir, a: &str) -> String {
        baca_proyek(d.path()).unwrap().alat.into_iter().find(|x| x.alat == a).unwrap().versi
    }

    #[test]
    fn nuxt_tauri_lengkap() {
        let d = buat(&[
            ("package.json", r#"{"packageManager":"bun@1.3.6+sha512.ab","scripts":{"build":"nuxt build","dev":"nuxt dev","postinstall":"nuxt prepare","tauri":"tauri","desktop:dev":"tauri dev"},"dependencies":{"nuxt":"4"}}"#),
            (".nvmrc", "v24.19.0\n"),
            ("src-tauri/tauri.conf.json", r#"{"build":{"devUrl":"http://localhost:3001"}}"#),
            ("src-tauri/Cargo.toml", "[package]\nname='x'\nrust-version='1.90'"),
            (".env", "# RAHASIA=abc\nAPI_KEY=jangan-bocor\n"),
        ]);
        let p = baca_proyek(d.path()).unwrap();
        assert_eq!(p.jenis, ["Tauri", "Nuxt"]);
        assert_eq!(p.port, Some(3001));
        assert_eq!((versi(&d, "bun"), versi(&d, "node"), versi(&d, "rust")), ("1.3.6".into(), "24.19.0".into(), "1.90+".into()));
        assert_eq!(p.skrip.iter().map(|s| s.nama.as_str()).collect::<Vec<_>>(), ["desktop:dev", "dev", "build", "tauri"]);
        assert_eq!(p.lingkungan, ["API_KEY"]);
        assert!(!serde_json::to_string(&p).unwrap().contains("jangan-bocor"));
    }
    #[test]
    fn dua_berkas_kunci_diperingatkan() {
        let d = buat(&[("package.json", r#"{"packageManager":"pnpm@12.9.1"}"#), ("bun.lock", ""), ("pnpm-lock.yaml", "")]);
        assert!(baca_proyek(d.path()).unwrap().peringatan.unwrap().contains("mengikuti pnpm"));
    }
    #[test]
    fn laravel_mendahulukan_artisan() {
        let d = buat(&[("composer.json", "{}"), ("artisan", ""), ("package.json", r#"{"scripts":{"dev":"vite"},"devDependencies":{"vite":"8"}}"#), ("package-lock.json", "{}")]);
        let p = baca_proyek(d.path()).unwrap();
        assert_eq!((p.skrip[0].nama.as_str(), p.port), ("layani", Some(8000)));
    }
    #[test]
    fn bahasa_lain() {
        assert_eq!(versi(&buat(&[("go.mod", "module x\n\ngo 1.26.0\n\ntoolchain go1.27.5\n")]), "go"), "1.27.5");
        assert_eq!(versi(&buat(&[("go.mod", "module x\ngo 1.26\n")]), "go"), "1.26+");
        assert_eq!(versi(&buat(&[("composer.json", r#"{"require":{"php":"^8.3"}}"#)]), "php"), "^8.3");
        assert_eq!(versi(&buat(&[(".python-version", "3.14\n")]), "python"), "3.14");
        assert_eq!(versi(&buat(&[("pubspec.yaml", "environment:\n  sdk: ^3.1.0\n  flutter: '>=3.40.0'\ndependencies:\n  flutter:\n    sdk: flutter\n")]), "flutter"), ">=3.40.0");
    }
    #[test]
    fn berkas_rusak_tidak_menghentikan_pindai() {
        let d = buat(&[("a/package.json", "{rusak"), ("b/package.json", "{}"), ("grup/c/go.mod", "module c"), ("node_modules/x/package.json", "{}")]);
        let n: Vec<String> = pindai(d.path()).unwrap().into_iter().map(|p| p.nama).collect();
        assert_eq!(n, ["b", "c"]);
        assert!(pindai(&d.path().join("tidak-ada")).is_err());
    }
}
