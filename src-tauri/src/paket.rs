//! Daftar, tambah, dan hapus paket lewat pemasang resmi tiap bahasa.
use crate::pindai::Proyek;
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

type Hasil<T> = Result<T, String>;

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Paket {
    pub sumber: &'static str,
    pub nama: String,
    pub versi: String,
    pub dev: bool,
}

/// Sumber paket yang dipakai proyek ini, dengan nama yang sama seperti di tampilan.
pub fn sumber(p: &Proyek) -> Vec<&'static str> {
    let akar = Path::new(&p.jalur);
    let ada = |n: &str| akar.join(n).exists();
    [
        ("npm", p.pemasang.is_some()),
        ("Composer", ada("composer.json")),
        ("pip", ada("requirements.txt")),
        ("Go", ada("go.mod")),
        ("Cargo", folder_cargo(akar).is_some()),
        ("pub.dev", ada("pubspec.yaml")),
    ]
    .into_iter()
    .filter_map(|(n, y)| y.then_some(n))
    .collect()
}
fn folder_cargo(akar: &Path) -> Option<PathBuf> {
    [akar.to_path_buf(), akar.join("src-tauri")].into_iter().find(|f| f.join("Cargo.toml").exists())
}

fn baca(f: PathBuf) -> String {
    fs::read_to_string(f).unwrap_or_default()
}
/// Nama paket di awal baris requirements.txt.
fn nama_pip(b: &str) -> &str {
    let b = b.split('#').next().unwrap_or("").trim();
    if b.starts_with('-') { "" } else { b.split(|c: char| !(c.is_ascii_alphanumeric() || "-_.".contains(c))).next().unwrap_or("") }
}

pub fn daftar(p: &Proyek) -> Vec<Paket> {
    let akar = Path::new(&p.jalur);
    let mut d = Vec::new();
    let mut tambah = |sumber, nama: &str, versi: &str, dev| d.push(Paket { sumber, nama: nama.into(), versi: versi.trim().into(), dev });
    for s in sumber(p) {
        match s {
            "npm" | "Composer" => {
                let (berkas, kunci) = if s == "npm" { ("package.json", ["dependencies", "devDependencies"]) } else { ("composer.json", ["require", "require-dev"]) };
                let j: serde_json::Value = serde_json::from_str(baca(akar.join(berkas)).trim_start_matches('\u{feff}')).unwrap_or_default();
                for (i, k) in kunci.iter().enumerate() {
                    for (n, v) in j[*k].as_object().into_iter().flatten() {
                        // `php` dan `ext-*` adalah syarat, bukan paket.
                        if s == "npm" || n.contains('/') {
                            tambah(s, n, v.as_str().unwrap_or(""), i == 1);
                        }
                    }
                }
            }
            "pip" => {
                for b in baca(akar.join("requirements.txt")).lines() {
                    let n = nama_pip(b);
                    if !n.is_empty() {
                        tambah(s, n, b.split('#').next().unwrap_or("").trim().trim_start_matches(n), false);
                    }
                }
            }
            "Go" => {
                for b in baca(akar.join("go.mod")).lines().filter(|b| !b.contains("// indirect")) {
                    let mut k = b.trim().trim_start_matches("require ").split_whitespace();
                    if let (Some(n), Some(v)) = (k.next(), k.next())
                        && n.contains('.')
                        && v.starts_with('v')
                    {
                        tambah(s, n, v, false);
                    }
                }
            }
            "Cargo" => {
                let t: toml::Table = folder_cargo(akar).map(|f| baca(f.join("Cargo.toml"))).unwrap_or_default().parse().unwrap_or_default();
                for (k, dev) in [("dependencies", false), ("dev-dependencies", true)] {
                    for (n, v) in t.get(k).and_then(|x| x.as_table()).into_iter().flatten() {
                        tambah(s, n, v.as_str().or_else(|| v.get("version")?.as_str()).unwrap_or(""), dev);
                    }
                }
            }
            _ => {
                let mut bagian = None;
                for b in baca(akar.join("pubspec.yaml")).lines().filter(|b| !b.trim().is_empty() && !b.trim().starts_with('#')) {
                    if !b.starts_with(' ') {
                        bagian = match b.trim() {
                            "dependencies:" => Some(false),
                            "dev_dependencies:" => Some(true),
                            _ => None,
                        };
                    } else if let (Some(dev), Some((n, v))) = (bagian, b.split_once(':'))
                        && b.starts_with("  ")
                        && !b.starts_with("   ")
                        && !["flutter", "flutter_test"].contains(&n.trim())
                    {
                        tambah(s, n.trim(), v, dev);
                    }
                }
            }
        }
    }
    d
}

/// Nama masuk ke cmd.exe. Alamat, folder lokal, dan opsi ditolak.
fn nama_sah(sumber: &str, n: &str) -> bool {
    let huruf = n.chars().all(|c| c.is_ascii_alphanumeric() || "-_.@/~=[]:".contains(c));
    let awal = n.starts_with(|c: char| c.is_ascii_alphanumeric() || (c == '@' && sumber == "npm"));
    let garis = n.matches('/').count();
    let bentuk = match sumber {
        // `pemilik/repo` di npm berarti kode langsung dari GitHub, bukan paket di registri.
        "npm" => garis == usize::from(n.starts_with('@')) && !n.contains([':', '=', '[']),
        "Composer" => garis == 1,
        "Go" => garis >= 1 && n.contains('.'),
        _ => garis == 0,
    };
    n.len() <= 200 && huruf && awal && bentuk && !n.contains("..") && !n.contains("//")
}

/// Folder kerja dan perintah untuk menambah atau menghapus beberapa paket sekaligus.
pub fn perintah(p: &Proyek, sumber_paket: &str, nama: &[String], dev: bool, hapus: bool) -> Hasil<(PathBuf, String)> {
    let akar = PathBuf::from(&p.jalur);
    if !sumber(p).contains(&sumber_paket) {
        return Err("Proyek ini tidak memakai sumber paket itu.".into());
    }
    if nama.is_empty() || nama.len() > 20 {
        return Err("Isi satu sampai 20 nama paket.".into());
    }
    if let Some(n) = nama.iter().find(|n| !nama_sah(sumber_paket, n)) {
        return Err(format!("Nama paket \"{n}\" tidak dikenali. Pakai nama dari registri resminya, bukan alamat atau folder."));
    }
    if hapus && let Some(n) = nama.iter().find(|n| !daftar(p).iter().any(|x| x.sumber == sumber_paket && x.nama == **n)) {
        return Err(format!("{n} tidak ada di daftar paket proyek ini."));
    }
    let d = |x: &'static str| if dev && !hapus { x } else { "" };
    let semua = nama.join(" ");
    let c = match (sumber_paket, hapus) {
        ("npm", _) => match p.pemasang.as_deref() {
            Some("bun") => format!("bun {}{} {semua}", if hapus { "remove" } else { "add" }, d(" --dev")),
            Some("pnpm") => format!("pnpm {}{} {semua}", if hapus { "remove" } else { "add" }, d(" --save-dev")),
            Some("npm") => format!("call npm {}{} {semua}", if hapus { "uninstall" } else { "install" }, d(" --save-dev")),
            _ => return Err("Pemasang paket proyek ini belum didukung.".into()),
        },
        ("Composer", _) => format!("call composer {}{} {semua} --no-interaction", if hapus { "remove" } else { "require" }, d(" --dev")),
        ("pip", _) => {
            let venv = if akar.join(".venv").exists() { "" } else { "python -m venv .venv && " };
            format!("{venv}python -m pip {} {semua}", if hapus { "uninstall --yes" } else { "install" })
        }
        ("Go", false) => format!("go get {semua}"),
        ("Go", true) => format!("go get {}", nama.iter().map(|n| format!("{n}@none")).collect::<Vec<_>>().join(" ")),
        ("Cargo", _) => format!("cargo {}{} {semua}", if hapus { "remove" } else { "add" }, d(" --dev")),
        (_, true) => format!("call flutter pub remove {semua}"),
        (_, false) => format!("call flutter pub add {}", nama.iter().map(|n| format!("{}{n}", d("dev:"))).collect::<Vec<_>>().join(" ")),
    };
    let di = if sumber_paket == "Cargo" { folder_cargo(&akar).unwrap_or(akar) } else { akar };
    Ok((di, c))
}

/// pip tidak mencatat sendiri, jadi requirements.txt diperbarui setelah berhasil.
pub fn catat_pip(akar: &Path, nama: &[String], hapus: bool) -> std::io::Result<()> {
    let f = akar.join("requirements.txt");
    let kunci = |n: &str| nama_pip(n).to_lowercase().replace(['_', '.'], "-");
    let isi = fs::read_to_string(&f)?;
    let mut baris: Vec<&str> = isi.lines().filter(|b| nama_pip(b).is_empty() || !nama.iter().any(|n| kunci(n) == kunci(b))).collect();
    if !hapus {
        baris.extend(nama.iter().map(String::as_str));
    }
    fs::write(f, baris.join("\n") + "\n")
}

#[cfg(test)]
mod uji {
    use super::*;
    fn proyek(isi: &[(&str, &str)]) -> (tempfile::TempDir, Proyek) {
        let d = tempfile::tempdir().unwrap();
        for (n, s) in isi {
            fs::write(d.path().join(n), s).unwrap();
        }
        let p = crate::pindai::baca_proyek(d.path()).unwrap();
        (d, p)
    }
    #[test]
    fn nama_berbahaya_ditolak() {
        for n in ["pinia", "@nuxt/image", "@nuxt/image@1.2.3", "vue@latest"] {
            assert!(nama_sah("npm", n), "{n}");
        }
        for n in ["", "-g", "a&calc", "a b", "a|b", "a%PATH%", "../x", "orang/repo", "https://x.y/z", "file:x", "a\"b", "a^b", "@a", "@a/b/c"] {
            assert!(!nama_sah("npm", n), "{n}");
        }
        assert!(nama_sah("Composer", "laravel/sanctum:4.0") && !nama_sah("Composer", "sanctum"));
        assert!(nama_sah("pip", "uvicorn[standard]==0.30") && !nama_sah("pip", "./lokal"));
        assert!(nama_sah("Go", "github.com/gin-gonic/gin@v1.10.0") && !nama_sah("Go", "gin"));
    }
    #[test]
    fn daftar_dan_perintah() {
        let (_d, p) = proyek(&[("package.json", r#"{"packageManager":"pnpm@12.9.1","dependencies":{"vue":"3"},"devDependencies":{"vite":"8"}}"#), ("requirements.txt", "# catatan\n-r lain.txt\nFlask==3.1 # web\nuvicorn[standard]\n")]);
        let n: Vec<_> = daftar(&p).into_iter().map(|x| (x.sumber, x.nama, x.versi, x.dev)).collect();
        assert_eq!(n, [("npm", "vue".into(), "3".into(), false), ("npm", "vite".into(), "8".into(), true), ("pip", "Flask".into(), "==3.1".into(), false), ("pip", "uvicorn".into(), "[standard]".into(), false)]);
        assert_eq!(perintah(&p, "npm", &["pinia".into()], true, false).unwrap().1, "pnpm add --save-dev pinia");
        assert_eq!(perintah(&p, "npm", &["vue".into()], true, true).unwrap().1, "pnpm remove vue");
        assert!(perintah(&p, "npm", &["tak-ada".into()], false, true).is_err());
        assert!(perintah(&p, "Cargo", &["serde".into()], false, false).is_err());
        catat_pip(p.jalur.as_ref(), &["flask".into(), "Django==5".into()], false).unwrap();
        assert_eq!(baca(Path::new(&p.jalur).join("requirements.txt")), "# catatan\n-r lain.txt\nuvicorn[standard]\nflask\nDjango==5\n");
    }
    #[test]
    fn daftar_bahasa_lain() {
        let (_d, p) = proyek(&[
            ("go.mod", "module x\ngo 1.27\nrequire github.com/a/b v1.0.0\nrequire (\n\tgolang.org/x/y v2.0.0 // indirect\n)\n"),
            ("Cargo.toml", "[package]\nname='x'\n[dependencies]\nserde={version='1',features=['derive']}\n"),
            ("composer.json", r#"{"require":{"php":"^8.3","ext-gd":"*","a/b":"^1"}}"#),
            ("pubspec.yaml", "dependencies:\n  flutter:\n    sdk: flutter\n  http: ^1.2.0\ndev_dependencies:\n  flutter_lints: ^6.0.0\n"),
        ]);
        let n: Vec<_> = daftar(&p).into_iter().map(|x| format!("{} {} {}", x.nama, x.versi, x.dev)).collect();
        assert_eq!(n, ["a/b ^1 false", "github.com/a/b v1.0.0 false", "serde 1 false", "http ^1.2.0 false", "flutter_lints ^6.0.0 true"]);
    }
}
