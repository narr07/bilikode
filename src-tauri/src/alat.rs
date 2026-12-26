//! Alat yang terpasang di `<lokasi>\alat\<nama>\<versi>`, dan hitungan ukuran folder.
use crate::sumber;
use serde::Serialize;
use std::{fs, path::Path};

const DIKENAL: [&str; 8] = ["bun", "node", "pnpm", "rust", "go", "php", "python", "flutter"];

/// Nama untuk tampilan dan letaknya di folder Bilikode.
pub const CACHE: [(&str, &str); 11] = [
    ("Bun", "cache/bun"),
    ("npm", "cache/npm"),
    ("pnpm", "cache/pnpm"),
    ("Composer", "cache/composer"),
    ("pip", "cache/pip"),
    ("Go", "cache/go"),
    ("Cargo", "alat/cargo/registry"),
    ("Flutter", "cache/pub"),
    ("Gradle", "cache/gradle"),
    ("Electron", "cache/electron"),
    ("Berkas sementara", "sementara"),
];

#[derive(Serialize)]
pub struct AlatTerpasang {
    alat: String,
    versi: String,
    mb: f64,
}

/// Cache yang diisi oleh pemasang paket milik proyek ini.
pub fn cache_proyek(p: &crate::pindai::Proyek) -> Vec<&'static str> {
    let mut c: Vec<&'static str> = match p.pemasang.as_deref() {
        Some("bun") => vec!["Bun"],
        Some("pnpm") => vec!["pnpm"],
        Some(_) => vec!["npm"],
        None => vec![],
    };
    for a in &p.alat {
        c.extend(match a.alat {
            "php" => &["Composer"][..],
            "python" => &["pip"],
            "go" => &["Go"],
            "rust" => &["Cargo"],
            "flutter" => &["Flutter", "Gradle"],
            _ => &[],
        });
    }
    c.push("Berkas sementara");
    c
}

/// Ukuran isi folder dalam MB. Tautan tidak diikuti.
pub fn ukuran_mb(folder: &Path) -> f64 {
    fn hitung(f: &Path) -> u64 {
        let Ok(isi) = fs::read_dir(f) else { return 0 };
        isi.flatten()
            .map(|e| match e.metadata() {
                Ok(m) if m.is_dir() && !m.file_type().is_symlink() => hitung(&e.path()),
                Ok(m) if m.is_file() => m.len(),
                _ => 0,
            })
            .sum()
    }
    hitung(folder) as f64 / 1e6
}

/// Terbaru di depan. Rust disimpan rustup di folder toolchains-nya sendiri.
pub fn versi_terpasang(lokasi: &Path, alat: &str) -> Vec<String> {
    if !DIKENAL.contains(&alat) {
        return Vec::new();
    }
    let induk = if alat == "rust" { lokasi.join("alat/rustup-home/toolchains") } else { lokasi.join("alat").join(alat) };
    let mut v: Vec<String> = fs::read_dir(induk)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let n = if alat == "rust" { n.strip_suffix("-x86_64-pc-windows-msvc")?.to_string() } else { n };
            // Folder ".sementara" dan toolchain bernama kanal tidak lolos sebagai versi.
            sumber::versi(&n).map(|_| n)
        })
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(sumber::versi(x)));
    v
}

pub fn terpasang(lokasi: &Path) -> Vec<AlatTerpasang> {
    DIKENAL
        .iter()
        .flat_map(|a| versi_terpasang(lokasi, a).into_iter().map(move |v| (a, v)))
        .map(|(a, v)| AlatTerpasang { alat: a.to_string(), mb: ukuran_mb(&sumber::folder_alat(lokasi, a, &v)), versi: v })
        .collect()
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn versi_diurutkan_sebagai_angka() {
        let d = tempfile::tempdir().unwrap();
        for n in ["1.3.6", "1.3.14", "1.4.0.sementara", "bukan"] {
            fs::create_dir_all(d.path().join("alat/bun").join(n)).unwrap();
        }
        fs::create_dir_all(d.path().join("alat/rustup-home/toolchains/1.90.0-x86_64-pc-windows-msvc")).unwrap();
        assert_eq!(versi_terpasang(d.path(), "bun"), ["1.3.14", "1.3.6"]);
        assert_eq!(versi_terpasang(d.path(), "rust"), ["1.90.0"]);
        assert!(versi_terpasang(d.path(), "../..").is_empty());
    }
}
