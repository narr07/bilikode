//! Mencari versi di sumber resmi, mengunduh, memeriksa hash, lalu memasang ke folder Bilikode.
//! Unduhan memakai curl.exe dan tar.exe bawaan Windows.
use semver::{Version, VersionReq};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

type Hasil<T> = Result<T, String>;
const TANPA_JENDELA: u32 = 0x0800_0000;

#[derive(Serialize, Clone, Debug)]
pub struct Calon {
    pub alat: String,
    pub versi: String,
    pub mb: f64,
    #[serde(skip)]
    pub url: String,
    #[serde(skip)]
    pub sha256: String,
}

fn sistem(nama: &str) -> PathBuf {
    PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join(nama)
}

fn teks(url: &str) -> Hasil<String> {
    let k = Command::new(sistem("curl.exe"))
        .args(["-sSfL", "--proto", "=https", "--max-time", "40", "-A", "bilikode", url])
        .creation_flags(TANPA_JENDELA)
        .output()
        .map_err(|e| e.to_string())?;
    if !k.status.success() {
        return Err(format!("Sumber resmi tidak bisa dibuka. {}", String::from_utf8_lossy(&k.stderr).trim()));
    }
    String::from_utf8(k.stdout).map_err(|e| e.to_string())
}
fn json(url: &str) -> Hasil<Value> {
    serde_json::from_str(&teks(url)?).map_err(|e| format!("Jawaban {url} tidak dikenali: {e}"))
}

/// "3.14" menjadi 3.14.0; teks yang bukan versi rilis menghasilkan None.
pub fn versi(s: &str) -> Option<Version> {
    let s = s.trim().trim_start_matches('v');
    let titik = s.split(['-', '+']).next()?.matches('.').count();
    let v = Version::parse(&match titik {
        0 => format!("{s}.0.0"),
        1 => format!("{s}.0"),
        _ => s.to_string(),
    })
    .ok()?;
    v.pre.is_empty().then_some(v)
}

/// Apakah `v` memenuhi permintaan proyek ("1.3.6", "24", "1.90+", "^8.3 || ^8.4", ">=3.11,<4", "").
pub fn cocok(minta: &str, v: &str) -> bool {
    let Some(v) = versi(v) else { return false };
    let minta = minta.trim();
    if minta.is_empty() || ["stable", "latest", "*"].contains(&minta) || minta.starts_with("lts/") {
        return true;
    }
    minta.replace("||", "|").split('|').any(|bagian| {
        let mut b = bagian.trim().replace(".*", "").replace(".x", "");
        if let Some(m) = b.strip_suffix('+') {
            b = format!(">={m}");
        } else if let Some(m) = b.strip_prefix("~=") {
            let mayor = m.split('.').next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
            b = format!(">={m},<{}", mayor + 1);
        }
        let polos = b.starts_with(|c: char| c.is_ascii_digit() || c == 'v') && !b.contains([' ', ',']);
        if polos {
            let b = b.trim_start_matches('v');
            // Tanpa operator: awalan yang sama. "24" berarti 24.x, "1.3.6" berarti persis.
            let n = b.split('.').count();
            return b.split('.').zip([v.major, v.minor, v.patch]).all(|(a, z)| a.parse() == Ok(z)) && n <= 3;
        }
        // Rentang dipisah spasi ala npm dan Composer disamakan menjadi koma.
        let rapi = b.replace(", ", ",").replace(">= ", ">=").replace("<= ", "<=").replace("> ", ">").replace("< ", "<").split_whitespace().collect::<Vec<_>>().join(",");
        VersionReq::parse(&rapi).is_ok_and(|r| r.matches(&v))
    })
}

pub fn terbaik<'a>(minta: &str, daftar: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    daftar.filter(|v| cocok(minta, v)).max_by_key(|v| versi(v))
}

fn baris_hash(isi: &str, berkas: &str) -> Hasil<String> {
    isi.lines()
        .find(|b| b.trim_end().ends_with(berkas))
        .and_then(|b| b.split_whitespace().next())
        .map(str::to_lowercase)
        .ok_or_else(|| format!("Hash untuk {berkas} tidak ada di sumber resmi."))
}
fn aset(rilis: &Value, cek: impl Fn(&str) -> bool) -> Hasil<(String, String)> {
    rilis["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|a| a["name"].as_str().is_some_and(&cek))
        .and_then(|a| Some((a["browser_download_url"].as_str()?.to_string(), a["digest"].as_str()?.strip_prefix("sha256:")?.to_string())))
        .ok_or_else(|| "Berkas Windows untuk versi ini tidak ada di rilis resmi.".into())
}

fn daftar<'a>(v: &'a Value, kunci: &str) -> Vec<&'a str> {
    v.as_array().into_iter().flatten().filter_map(|x| x[kunci].as_str()).collect()
}

/// Versi terbaik di sumber resmi yang memenuhi permintaan proyek.
pub fn cari(alat: &str, minta: &str) -> Hasil<Calon> {
    let tidak_ada = || format!("Versi {alat} \"{minta}\" tidak tersedia di sumber resmi.");
    let (v, url, hash) = match alat {
        "node" => {
            let i = json("https://nodejs.org/dist/index.json")?;
            let sandi = minta.strip_prefix("lts/").filter(|s| *s != "*").map(str::to_lowercase);
            let lts = i.as_array().into_iter().flatten().filter(|x| match (&sandi, x["lts"].as_str()) {
                (Some(s), Some(l)) => l.to_lowercase() == *s,
                (Some(_), None) => false,
                // Tanpa permintaan khusus, versi LTS yang disarankan.
                (None, l) => l.is_some() || !(minta.is_empty() || minta == "lts/*"),
            });
            let v = terbaik(minta, lts.filter_map(|x| x["version"].as_str())).ok_or_else(tidak_ada)?.trim_start_matches('v').to_string();
            let (n, b) = (format!("node-v{v}-win-x64.zip"), format!("https://nodejs.org/dist/v{v}/"));
            let h = baris_hash(&teks(&format!("{b}SHASUMS256.txt"))?, &n)?;
            (v, b + &n, h)
        }
        "bun" => {
            let v = if versi(minta).is_some() && minta.matches('.').count() == 2 {
                minta.to_string()
            } else {
                let i = json("https://api.github.com/repos/oven-sh/bun/releases?per_page=60")?;
                terbaik(minta, daftar(&i, "tag_name").into_iter().filter_map(|t| t.strip_prefix("bun-v"))).ok_or_else(tidak_ada)?.to_string()
            };
            let b = format!("https://github.com/oven-sh/bun/releases/download/bun-v{v}/");
            let h = baris_hash(&teks(&format!("{b}SHASUMS256.txt"))?, "bun-windows-x64.zip")?;
            (v, b + "bun-windows-x64.zip", h)
        }
        "pnpm" => {
            let v = if versi(minta).is_some() && minta.matches('.').count() == 2 {
                minta.to_string()
            } else {
                let i = json("https://api.github.com/repos/pnpm/pnpm/releases?per_page=60")?;
                terbaik(minta, daftar(&i, "tag_name").into_iter().filter_map(|t| t.strip_prefix('v'))).ok_or_else(tidak_ada)?.to_string()
            };
            let r = json(&format!("https://api.github.com/repos/pnpm/pnpm/releases/tags/v{v}"))?;
            let (u, h) = aset(&r, |n| n == "pnpm-win32-x64.zip")?;
            (v, u, h)
        }
        "go" => {
            let i = json("https://go.dev/dl/?mode=json&include=all")?;
            let v = terbaik(minta, daftar(&i, "version").into_iter().filter_map(|t| t.strip_prefix("go"))).ok_or_else(tidak_ada)?.to_string();
            let f = i
                .as_array()
                .into_iter()
                .flatten()
                .filter(|x| x["version"] == format!("go{v}"))
                .flat_map(|x| x["files"].as_array().into_iter().flatten())
                .find(|f| f["os"] == "windows" && f["arch"] == "amd64" && f["kind"] == "archive")
                .ok_or_else(tidak_ada)?;
            (v, format!("https://go.dev/dl/{}", f["filename"].as_str().unwrap_or("")), f["sha256"].as_str().unwrap_or("").into())
        }
        "php" => {
            let i = json("https://downloads.php.net/~windows/releases/releases.json")?;
            let v = terbaik(minta, i.as_object().into_iter().flatten().filter_map(|(_, x)| x["version"].as_str())).ok_or_else(tidak_ada)?.to_string();
            let rilis = i.as_object().into_iter().flatten().map(|x| x.1).find(|x| x["version"] == v).ok_or_else(tidak_ada)?;
            let z = rilis.as_object().into_iter().flatten().find(|(k, _)| k.starts_with("nts") && k.ends_with("x64")).ok_or_else(tidak_ada)?.1;
            (v, format!("https://downloads.php.net/~windows/releases/{}", z["zip"]["path"].as_str().unwrap_or("")), z["zip"]["sha256"].as_str().unwrap_or("").into())
        }
        "python" => {
            let r = json("https://api.github.com/repos/astral-sh/python-build-standalone/releases/latest")?;
            const AKHIR: &str = "-x86_64-pc-windows-msvc-install_only_stripped.tar.gz";
            let nama = daftar(&r["assets"], "name");
            let v = terbaik(minta, nama.iter().filter(|n| n.ends_with(AKHIR)).filter_map(|n| n.strip_prefix("cpython-")?.split('+').next())).ok_or_else(tidak_ada)?.to_string();
            let (u, h) = aset(&r, |n| n.starts_with(&format!("cpython-{v}+")) && n.ends_with(AKHIR))?;
            (v, u, h)
        }
        "flutter" => {
            let i = json("https://storage.googleapis.com/flutter_infra_release/releases/releases_windows.json")?;
            let stabil: Vec<&Value> = i["releases"].as_array().into_iter().flatten().filter(|r| r["channel"] == "stable" && r["dart_sdk_arch"] != "arm64").collect();
            let v = terbaik(minta, stabil.iter().filter_map(|r| r["version"].as_str())).ok_or_else(tidak_ada)?.to_string();
            let r = stabil.iter().find(|r| r["version"] == v).ok_or_else(tidak_ada)?;
            (v, format!("https://storage.googleapis.com/flutter_infra_release/releases/{}", r["archive"].as_str().unwrap_or("")), r["sha256"].as_str().unwrap_or("").into())
        }
        "rust" => {
            let v = if versi(minta).is_some() && minta.matches('.').count() == 2 {
                minta.to_string()
            } else {
                let stabil = teks("https://raw.githubusercontent.com/rust-lang/rust/stable/src/version")?.trim().to_string();
                if cocok(minta, &stabil) {
                    stabil
                } else {
                    // "1.90" menunjuk ke rilis pertama seri itu.
                    versi(minta).map(|v| v.to_string()).ok_or_else(tidak_ada)?
                }
            };
            let u = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe";
            let h = teks(&format!("{u}.sha256"))?.split_whitespace().next().unwrap_or("").to_string();
            return Ok(Calon { alat: "rust".into(), versi: v, mb: 250.0, url: u.into(), sha256: h });
        }
        _ => return Err(format!("Alat {alat} belum didukung.")),
    };
    let mb = ukuran_jauh(&url).unwrap_or(0) as f64 / 1e6;
    Ok(Calon { alat: alat.into(), versi: v, mb, url, sha256: hash })
}

fn ukuran_jauh(url: &str) -> Option<u64> {
    let k = Command::new(sistem("curl.exe"))
        .args(["-sSfLI", "--proto", "=https", "--max-time", "20", "-A", "bilikode", url])
        .creation_flags(TANPA_JENDELA)
        .output()
        .ok()?;
    // Pengalihan menghasilkan beberapa kepala; yang terakhir milik berkasnya.
    String::from_utf8_lossy(&k.stdout).lines().filter_map(|b| b.to_lowercase().strip_prefix("content-length:")?.trim().parse().ok()).next_back()
}

fn hash_berkas(p: &Path) -> Hasil<String> {
    let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
    let (mut h, mut b) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        match f.read(&mut b).map_err(|e| e.to_string())? {
            0 => return Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect()),
            n => h.update(&b[..n]),
        }
    }
}

/// Mengunduh ke `.bagian`; unduhan yang terputus dilanjutkan pada percobaan berikutnya.
fn unduh(url: &str, sha256: &str, tujuan: &Path, batal: &AtomicBool, kabar: &dyn Fn(f64)) -> Hasil<()> {
    if sha256.len() != 64 || !sha256.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Sumber resmi tidak memberi SHA-256 yang sah. Unduhan dibatalkan.".into());
    }
    let total = ukuran_jauh(url).unwrap_or(0);
    let ada = || fs::metadata(tujuan).map(|m| m.len()).unwrap_or(0);
    if total == 0 || ada() < total {
        let mut c = Command::new(sistem("curl.exe"))
            .args(["-sSfL", "--proto", "=https", "--connect-timeout", "30", "--speed-limit", "1", "--speed-time", "60", "--retry", "3", "-A", "bilikode", "-C", "-", "-o"])
            .arg(tujuan)
            .arg(url)
            .stderr(Stdio::piped())
            .creation_flags(TANPA_JENDELA)
            .spawn()
            .map_err(|e| e.to_string())?;
        let status = loop {
            if batal.load(Ordering::Relaxed) {
                let _ = c.kill();
                let _ = c.wait();
                return Err("Dibatalkan.".into());
            }
            if let Some(s) = c.try_wait().map_err(|e| e.to_string())? {
                break s;
            }
            if total > 0 {
                kabar((ada() as f64 / total as f64).min(1.0));
            }
            std::thread::sleep(Duration::from_millis(250));
        };
        if !status.success() {
            let mut g = String::new();
            if let Some(mut e) = c.stderr.take() {
                let _ = e.read_to_string(&mut g);
            }
            return Err(format!("Unduhan terputus. Coba lagi untuk melanjutkan. {}", g.trim()));
        }
    }
    if hash_berkas(tujuan)? != sha256.to_lowercase() {
        let _ = fs::remove_file(tujuan);
        return Err("Berkas tidak cocok dengan SHA-256 resmi, jadi dibuang.".into());
    }
    Ok(())
}

pub fn folder_alat(lokasi: &Path, alat: &str, versi: &str) -> PathBuf {
    match alat {
        "rust" => lokasi.join("alat/rustup-home/toolchains").join(format!("{versi}-x86_64-pc-windows-msvc")),
        _ => lokasi.join("alat").join(alat).join(versi),
    }
}

/// `kabar(tahap, 0..1)`.
pub fn pasang(lokasi: &Path, c: &Calon, batal: &AtomicBool, kabar: &dyn Fn(&str, f64)) -> Hasil<()> {
    let tujuan = folder_alat(lokasi, &c.alat, &c.versi);
    if tujuan.exists() {
        return Ok(());
    }
    let io = |e: std::io::Error| format!("Tidak bisa menulis ke folder Bilikode: {e}");
    let unduhan = lokasi.join("cache/unduhan");
    fs::create_dir_all(&unduhan).map_err(io)?;
    let berkas = unduhan.join(format!("{}-{}.bagian", c.alat, c.versi));
    unduh(&c.url, &c.sha256, &berkas, batal, &|p| kabar("Mengunduh", p))?;
    kabar("Memasang", 1.0);
    if c.alat == "rust" {
        return pasang_rust(lokasi, &berkas, &c.versi);
    }
    let sementara = lokasi.join("alat").join(&c.alat).join(format!("{}.sementara", c.versi));
    let _ = fs::remove_dir_all(&sementara);
    fs::create_dir_all(&sementara).map_err(io)?;
    // tar.exe Windows menolak jalur ".." dan jalur mutlak secara bawaan.
    let k = Command::new(sistem("tar.exe")).arg("-xf").arg(&berkas).arg("-C").arg(&sementara).creation_flags(TANPA_JENDELA).output().map_err(io)?;
    if !k.status.success() {
        let _ = fs::remove_dir_all(&sementara);
        return Err(format!("Arsip tidak bisa dibuka: {}", String::from_utf8_lossy(&k.stderr).trim()));
    }
    if c.alat == "php" {
        pasang_composer(&sementara, &unduhan, batal)?;
        fs::write(sementara.join("php.ini"), PHP_INI).map_err(io)?;
    }
    let isi: Vec<PathBuf> = fs::read_dir(&sementara).map_err(io)?.flatten().map(|e| e.path()).collect();
    // Kebanyakan arsip membungkus isinya dalam satu folder.
    let akar = if let [satu] = isi.as_slice() && satu.is_dir() { satu.clone() } else { sementara.clone() };
    pindah(&akar, &tujuan).map_err(io)?;
    let _ = fs::remove_dir_all(&sementara);
    let _ = fs::remove_file(&berkas);
    Ok(())
}

/// Tanpa berkas ini PHP Windows tidak memuat ekstensi yang diperlukan Laravel dan Composer.
const PHP_INI: &str = "[PHP]\r\nextension_dir = \"ext\"\r\nmemory_limit = 512M\r\nupload_max_filesize = 64M\r\npost_max_size = 64M\r\ndisplay_errors = On\r\nextension=curl\r\nextension=fileinfo\r\nextension=gd\r\nextension=intl\r\nextension=mbstring\r\nextension=mysqli\r\nextension=openssl\r\nextension=pdo_mysql\r\nextension=pdo_sqlite\r\nextension=sqlite3\r\nextension=zip\r\n";

/// Antivirus kerap menahan folder yang baru diekstrak; dicoba lagi sebentar.
fn pindah(a: &Path, b: &Path) -> std::io::Result<()> {
    for _ in 0..20 {
        if fs::rename(a, b).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    fs::rename(a, b)
}

fn pasang_composer(php: &Path, unduhan: &Path, batal: &AtomicBool) -> Hasil<()> {
    let i = json("https://getcomposer.org/versions")?;
    let v = i["stable"][0]["version"].as_str().ok_or("Versi Composer tidak ditemukan.")?;
    let u = format!("https://getcomposer.org/download/{v}/composer.phar");
    let h = teks(&format!("{u}.sha256sum"))?.split_whitespace().next().unwrap_or("").to_string();
    let f = unduhan.join(format!("composer-{v}.bagian"));
    unduh(&u, &h, &f, batal, &|_| {})?;
    fs::copy(&f, php.join("composer.phar")).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&f);
    fs::write(php.join("composer.bat"), "@\"%~dp0php.exe\" \"%~dp0composer.phar\" %*\r\n").map_err(|e| e.to_string())
}

fn pasang_rust(lokasi: &Path, init: &Path, versi: &str) -> Hasil<()> {
    let (rumah, cargo) = (lokasi.join("alat/rustup-home"), lokasi.join("alat/cargo"));
    let rustup = cargo.join("bin/rustup.exe");
    let mut c = if rustup.exists() {
        let mut c = Command::new(&rustup);
        c.args(["toolchain", "install", versi, "--profile", "minimal", "-c", "clippy", "-c", "rustfmt", "--no-self-update"]);
        c
    } else {
        // rustup-init menentukan perannya dari nama berkas.
        let exe = init.with_file_name("rustup-init.exe");
        fs::copy(init, &exe).map_err(|e| e.to_string())?;
        let mut c = Command::new(exe);
        c.args(["-y", "--no-modify-path", "--profile", "minimal", "-c", "clippy", "-c", "rustfmt", "--default-toolchain", versi]);
        c
    };
    let k = c.env("RUSTUP_HOME", &rumah).env("CARGO_HOME", &cargo).env_remove("RUSTUP_TOOLCHAIN").creation_flags(TANPA_JENDELA).output().map_err(|e| e.to_string())?;
    let _ = fs::remove_file(init);
    let _ = fs::remove_file(init.with_file_name("rustup-init.exe"));
    if k.status.success() { Ok(()) } else { Err(format!("rustup gagal: {}", String::from_utf8_lossy(&k.stderr).lines().last().unwrap_or(""))) }
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn permintaan_versi() {
        for (m, v, h) in [
            ("1.3.6", "1.3.6", true),
            ("1.3.6", "1.3.14", false),
            ("24", "24.19.0", true),
            ("24", "26.1.0", false),
            ("3.14", "3.14.11", true),
            ("1.90+", "1.94.1", true),
            ("1.90+", "1.89.0", false),
            ("^8.3", "8.4.29", true),
            ("^8.3", "9.0.0", false),
            ("^7.4 || ^8.4", "8.4.29", true),
            ("^8.2|^8.3", "8.3.1", true),
            (">=3.11,<3.14", "3.14.11", false),
            (">=18 <25", "24.1.0", true),
            (">= 20", "24.1.0", true),
            ("~=3.11", "3.13.2", true),
            ("8.*", "8.4.29", true),
            ("lts/*", "24.19.0", true),
            ("", "1.0.0", true),
            ("", "2.0.0-beta.1", false),
            ("ngawur", "1.0.0", false),
        ] {
            assert_eq!(cocok(m, v), h, "{m} vs {v}");
        }
        assert_eq!(terbaik("1.3+", ["1.3.6", "1.3.14", "1.2.15"].into_iter()), Some("1.3.14"));
    }
    #[test]
    fn hash_salah_ditolak_sebelum_mengunduh() {
        let d = tempfile::tempdir().unwrap();
        assert!(unduh("https://example.invalid/x", "bukan-hash", &d.path().join("x"), &AtomicBool::new(false), &|_| {}).unwrap_err().contains("SHA-256"));
        fs::write(d.path().join("a"), "abc").unwrap();
        assert_eq!(hash_berkas(&d.path().join("a")).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
    /// Memakai internet: `cargo test sumber_resmi -- --ignored`.
    #[test]
    #[ignore]
    fn sumber_resmi() {
        std::thread::scope(|s| {
            for (a, m) in [("node", "lts/*"), ("bun", "1.2.15"), ("bun", ""), ("pnpm", "12.9.1"), ("go", "1.26+"), ("php", "^8.3"), ("python", "3.14"), ("flutter", ""), ("rust", "1.90+")] {
                s.spawn(move || {
                    let c = cari(a, m).unwrap_or_else(|e| panic!("{a} {m}: {e}"));
                    println!("{a} {m} -> {} {:.0} MB {}", c.versi, c.mb, c.url);
                    assert_eq!(c.sha256.len(), 64);
                    assert!(cocok(m, &c.versi) && c.mb > 1.0);
                });
            }
        });
    }
}
