//! Satu-satunya pintu penghapusan: folder yang bisa dibuat ulang, dan seluruh proyek bila diminta.
use crate::{git, sumber};
use std::{ffi::c_void, fs, path::{Path, PathBuf}, ptr::{null, null_mut}};

type Hasil<T> = Result<T, String>;

fn folder_biasa(f: &Path) -> bool {
    // Junction dan symlink ditolak supaya isi di tempat lain tidak ikut terhapus.
    fs::symlink_metadata(f).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// Folder dalam proyek boleh dihapus bila punya berkas induknya dan tidak pernah masuk Git.
pub fn cek_folder(akar: &Path, nama: &str) -> Hasil<PathBuf> {
    let bagian: Vec<&str> = nama.split('/').collect();
    let (sub, akhir) = match bagian.as_slice() {
        [a] => ("", *a),
        [s @ ("src-tauri" | "docs"), a] => (*s, *a),
        _ => return Err("Folder ini tidak termasuk yang boleh dihapus.".into()),
    };
    let induk = if sub.is_empty() { akar.to_path_buf() } else { akar.join(sub) };
    let ada = |n: &str| induk.join(n).exists();
    // `build`, `dist`, dan `vendor` bisa saja dibuat tangan, jadi harus diabaikan oleh Git.
    let (cocok, wajib_git) = match akhir {
        "node_modules" => (ada("package.json"), false),
        ".nuxt" | ".output" => (ada("package.json"), false),
        "target" => (ada("Cargo.toml"), false),
        ".venv" => (induk.join(".venv/pyvenv.cfg").exists(), false),
        ".dart_tool" => (ada("pubspec.yaml"), false),
        "vendor" => (ada("composer.json"), true),
        "build" => (ada("pubspec.yaml") || ada("package.json"), true),
        "dist" => (ada("package.json"), true),
        _ => (false, false),
    };
    let f = induk.join(akhir);
    if !cocok || !folder_biasa(&induk) || !folder_biasa(&f) {
        return Err(format!("{nama} tidak dihapus: bukan folder hasil pemasangan atau build yang dikenali."));
    }
    match git::diabaikan(akar, nama) {
        Some(true) => Ok(f),
        Some(false) => Err(format!("{nama} tidak dihapus: folder ini tidak diabaikan Git, jadi mungkin berisi pekerjaan Anda.")),
        None if wajib_git => Err(format!("{nama} tidak dihapus: proyek ini tanpa Git, jadi asal folder tidak bisa dipastikan.")),
        None => Ok(f),
    }
}

pub fn cek_alat(lokasi: &Path, alat: &str, versi: &str) -> Hasil<PathBuf> {
    if !crate::alat::versi_terpasang(lokasi, alat).iter().any(|v| v == versi) {
        return Err("Versi itu tidak terpasang.".into());
    }
    let f = sumber::folder_alat(lokasi, alat, versi);
    if folder_biasa(&f) { Ok(f) } else { Err("Folder alat tidak dikenali.".into()) }
}

pub fn cek_cache(lokasi: &Path, nama: &str) -> Hasil<PathBuf> {
    let f = match crate::alat::CACHE.iter().find(|c| c.0 == nama) {
        Some(c) => lokasi.join(c.1),
        None => return Err("Cache tidak dikenal.".into()),
    };
    if folder_biasa(&f) { Ok(f) } else { Err("Cache ini sudah kosong.".into()) }
}

/// Folder proyek utuh. Harus berada di dalam folder proyek terdaftar dan tidak memuat apa pun yang dilindungi.
pub fn cek_proyek(akar: &Path, terdaftar: &[String], lokasi: Option<&Path>) -> Hasil<()> {
    if !folder_biasa(akar) {
        return Err("Folder proyek tidak ada atau hanya berupa tautan.".into());
    }
    let asli = |p: &Path| fs::canonicalize(p).ok().map(|x| PathBuf::from(x.to_string_lossy().to_lowercase()));
    let f = asli(akar).ok_or("Folder proyek tidak bisa dibaca.")?;
    let induk: Vec<PathBuf> = terdaftar.iter().filter_map(|t| asli(t.as_ref())).collect();
    if !induk.iter().any(|t| f != *t && f.starts_with(t)) {
        return Err("Folder ini di luar folder proyek yang terdaftar.".into());
    }
    let var = |n: &str| std::env::var_os(n).map(PathBuf::from);
    let mut isi_terlarang: Vec<PathBuf> = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"].iter().filter_map(|n| var(n)).collect();
    isi_terlarang.extend(lokasi.map(PathBuf::from));
    let mut dilindungi = isi_terlarang.clone();
    dilindungi.extend(["USERPROFILE", "APPDATA", "LOCALAPPDATA", "OneDrive", "PUBLIC"].iter().filter_map(|n| var(n)));
    if let Some(u) = var("USERPROFILE") {
        dilindungi.extend(["Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music"].iter().map(|n| u.join(n)));
    }
    dilindungi.extend(std::env::current_exe().ok());
    // Menghapus folder berarti menghapus isinya, jadi induk dari folder terlindungi juga ditolak.
    if induk.iter().any(|t| t.starts_with(&f))
        || dilindungi.iter().filter_map(|d| asli(d)).any(|d| d.starts_with(&f))
        || isi_terlarang.iter().filter_map(|d| asli(d)).any(|d| f.starts_with(d))
    {
        return Err("Folder ini memuat atau berada di dalam folder yang dilindungi, jadi tidak dihapus.".into());
    }
    Ok(())
}

/// Data bilik: paket global, GOPATH, dan pengaturan alat milik satu proyek.
pub fn cek_bilik(lokasi: &Path, id: &str) -> Option<PathBuf> {
    let f = lokasi.join("bilik").join(id);
    (id.len() == 16 && id.chars().all(|c| c.is_ascii_hexdigit()) && folder_biasa(&f)).then_some(f)
}

/// Mengganti nama lalu mengembalikannya. Windows menolak bila ada berkas di dalamnya yang sedang dibuka.
pub fn cek_terkunci(f: &Path) -> Hasil<()> {
    let nama = f.file_name().ok_or("Folder tidak dikenali.")?.to_string_lossy();
    let uji = f.with_file_name(format!("{nama}.bilikode-uji"));
    if uji.exists() {
        return Err(format!("Folder {} sudah ada. Pindahkan dulu.", uji.display()));
    }
    fs::rename(f, &uji).map_err(|_| "Folder proyek sedang dipakai program lain. Tutup VS Code, terminal, atau aplikasi yang membukanya, lalu coba lagi. Belum ada yang dihapus.".to_string())?;
    for _ in 0..20 {
        if fs::rename(&uji, f).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err(format!("Nama folder tidak bisa dikembalikan. Proyek Anda utuh di {}.", uji.display()))
}

#[repr(C)]
struct OperasiBerkas {
    jendela: *mut c_void,
    fungsi: u32,
    dari: *const u16,
    ke: *const u16,
    bendera: u16,
    batal: i32,
    peta: *mut c_void,
    judul: *const u16,
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHFileOperationW(o: *mut OperasiBerkas) -> i32;
}

pub fn ke_sampah(f: &Path) -> Hasil<()> {
    let dari: Vec<u16> = f.to_string_lossy().encode_utf16().chain([0, 0]).collect();
    // FO_DELETE dengan ALLOWUNDO, NOCONFIRMATION, SILENT, NOERRORUI, dan WANTNUKEWARNING:
    // Windows bertanya dulu bila folder terlalu besar untuk Recycle Bin.
    let mut o = OperasiBerkas { jendela: null_mut(), fungsi: 3, dari: dari.as_ptr(), ke: null(), bendera: 0x40 | 0x10 | 0x4 | 0x400 | 0x4000, batal: 0, peta: null_mut(), judul: null() };
    // SAFETY: susunan sama dengan SHFILEOPSTRUCTW x64 dan `dari` diakhiri dua nol.
    let kode = unsafe { SHFileOperationW(&mut o) };
    if kode != 0 || o.batal != 0 || f.exists() {
        return Err(format!("Folder tidak bisa dipindah ke Recycle Bin (kode {kode}). Kode sumbernya masih ada di {}.", f.display()));
    }
    Ok(())
}

pub fn hapus(f: &Path) -> Hasil<()> {
    // Berkas Go modules bertanda baca-saja; remove_dir_all di Windows 10+ tetap menghapusnya.
    fs::remove_dir_all(f).map_err(|e| format!("{} tidak terhapus seluruhnya, mungkin sedang dipakai: {e}", f.display()))
}

#[cfg(test)]
mod uji {
    use super::*;
    use std::process::Command;

    #[test]
    fn yang_ditolak_dan_yang_lolos() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path();
        for f in ["node_modules/x", "src", "src-tauri/target", "vendor", "dist", ".git-palsu"] {
            fs::create_dir_all(a.join(f)).unwrap();
        }
        for n in ["src", "..", "../x", "", ".", "src-tauri", "src-tauri/../src", "C:/Windows", "node_modules/x", "node_modules"] {
            assert!(cek_folder(a, n).is_err(), "{n} seharusnya ditolak");
        }
        fs::write(a.join("package.json"), "{}").unwrap();
        fs::write(a.join("composer.json"), "{}").unwrap();
        fs::write(a.join("src-tauri/Cargo.toml"), "").unwrap();
        assert!(cek_folder(a, "node_modules").is_ok());
        assert!(cek_folder(a, "src-tauri/target").is_ok());
        assert!(cek_folder(a, "vendor").is_err(), "tanpa Git, vendor tidak pasti");
        let git = |x: &[&str]| assert!(Command::new("git").arg("-C").arg(a).args(x).output().unwrap().status.success());
        git(&["init", "-q"]);
        assert!(cek_folder(a, "dist").is_err(), "tidak diabaikan Git");
        fs::write(a.join(".gitignore"), "dist\nvendor\nnode_modules\n").unwrap();
        assert!(cek_folder(a, "dist").is_ok());
        fs::write(a.join("vendor/punya-saya.php"), "x").unwrap();
        git(&["add", "-f", "vendor/punya-saya.php"]);
        assert!(cek_folder(a, "vendor").is_err(), "berisi berkas yang dilacak Git");
        hapus(&cek_folder(a, "node_modules").unwrap()).unwrap();
        assert!(!a.join("node_modules").exists() && a.join("src").exists());
    }
    #[test]
    fn proyek_utuh_dijaga() {
        let d = tempfile::tempdir().unwrap();
        let s = |p: &Path| p.to_string_lossy().into_owned();
        let (kerja, luar, lokasi) = (d.path().join("kerja"), d.path().join("luar"), d.path().join("kerja/bilikode"));
        for f in [&kerja.join("a/src"), &kerja.join("grup/b"), &luar, &lokasi.join("bilik/0123456789abcdef"), &lokasi.join("alat")] {
            fs::create_dir_all(f).unwrap();
        }
        let daftar = [s(&kerja), s(&kerja.join("grup/b"))];
        let cek = |f: &Path| cek_proyek(f, &daftar, Some(&lokasi));
        assert!(cek(&kerja.join("a")).is_ok());
        for f in [kerja.clone(), luar.clone(), d.path().into(), kerja.join("a/../../luar"), kerja.join("grup"), lokasi.clone(), lokasi.join("alat"), kerja.join("tidak-ada")] {
            assert!(cek(&f).is_err(), "{} seharusnya ditolak", f.display());
        }
        let u = PathBuf::from(std::env::var("USERPROFILE").unwrap());
        for (f, induk) in [(u.clone(), u.parent().unwrap().to_path_buf()), (u.join("AppData"), u.clone()), ("C:/Windows/System32".into(), "C:/Windows".into())] {
            assert!(cek_proyek(&f, &[s(&induk)], None).is_err(), "{}", f.display());
        }
        assert!(cek_bilik(&lokasi, "0123456789abcdef").is_some());
        assert!(cek_bilik(&lokasi, "..").is_none() && cek_bilik(&lokasi, "").is_none());

        fs::write(kerja.join("a/src/x"), "1").unwrap();
        let buka = fs::File::open(kerja.join("a/src/x")).unwrap();
        assert!(cek_terkunci(&kerja.join("a")).is_err());
        assert!(kerja.join("a/src/x").exists());
        drop(buka);
        cek_terkunci(&kerja.join("a")).unwrap();
        assert!(kerja.join("a/src/x").exists());
    }
    #[test]
    fn alat_dan_cache_hanya_yang_dikenal() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("alat/bun/1.3.6")).unwrap();
        assert!(cek_alat(d.path(), "bun", "1.3.6").is_ok());
        assert!(cek_alat(d.path(), "bun", "..").is_err() && cek_alat(d.path(), "..", "alat").is_err());
        assert!(cek_cache(d.path(), "..").is_err());
    }
}
