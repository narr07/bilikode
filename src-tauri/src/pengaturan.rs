//! Pengaturan kecil di AppData: hanya lokasi folder Bilikode dan daftar folder proyek.
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Pengaturan {
    pub lokasi: Option<String>,
    pub folder_proyek: Vec<String>,
}

pub fn baca(berkas: &Path) -> Result<Pengaturan, String> {
    match fs::read(berkas) {
        Ok(isi) => serde_json::from_slice(&isi).map_err(|e| format!("Berkas pengaturan rusak ({}): {e}", berkas.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Pengaturan::default()),
        Err(e) => Err(format!("Pengaturan tidak bisa dibaca: {e}")),
    }
}

/// Tulis ke salinan dulu supaya berkas lama tetap utuh bila penulisan terputus.
pub fn simpan(berkas: &Path, p: &Pengaturan) -> Result<(), String> {
    let kerja = || -> std::io::Result<()> {
        if let Some(induk) = berkas.parent() {
            fs::create_dir_all(induk)?;
        }
        let sementara = berkas.with_extension("json.baru");
        fs::write(&sementara, serde_json::to_vec_pretty(p)?)?;
        fs::rename(sementara, berkas)
    };
    kerja().map_err(|e| format!("Pengaturan tidak bisa disimpan: {e}"))
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn simpan_lalu_baca() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("a/pengaturan.json");
        assert!(baca(&f).unwrap().lokasi.is_none());
        let p = Pengaturan { lokasi: Some("E:\\Bilikode".into()), folder_proyek: vec!["E:\\x".into()] };
        simpan(&f, &p).unwrap();
        simpan(&f, &p).unwrap();
        assert_eq!(baca(&f).unwrap().folder_proyek, ["E:\\x"]);
        fs::write(&f, "{rusak").unwrap();
        assert!(baca(&f).is_err());
    }
}
