//! Command untuk tampilan. Tampilan hanya mengirim ID; jalur folder ditentukan di sini.
use crate::{alat, baru, git, hapus, paket, jalan::{self, Kabar, Penyala}, pengaturan, pindai::{self, Proyek}, sumber};
use serde::Serialize;
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Mutex, atomic::{AtomicBool, Ordering}}};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type Hasil<T> = Result<T, String>;

#[derive(Default)]
pub struct Peta(Mutex<HashMap<String, Proyek>>);

impl Peta {
    fn cari(&self, id: &str) -> Hasil<Proyek> {
        self.0.lock().unwrap().get(id).cloned().ok_or_else(|| "Proyek tidak ditemukan. Pindai ulang dulu.".into())
    }
    fn akar(&self, id: &str) -> Hasil<PathBuf> {
        self.cari(id).map(|p| p.jalur.into())
    }
}

/// Satu pemasangan dalam satu waktu; tombol Batal mengubah bendera ini.
#[derive(Default)]
pub struct Pemasangan {
    kunci: Mutex<()>,
    batal: AtomicBool,
}

fn berkas(app: &AppHandle) -> Hasil<PathBuf> {
    app.path().app_config_dir().map(|d| d.join("pengaturan.json")).map_err(|e| e.to_string())
}
fn ubah(app: &AppHandle, f: impl FnOnce(&mut pengaturan::Pengaturan)) -> Hasil<pengaturan::Pengaturan> {
    let b = berkas(app)?;
    let mut p = pengaturan::baca(&b)?;
    f(&mut p);
    pengaturan::simpan(&b, &p)?;
    Ok(p)
}
fn dialog(app: &AppHandle, judul: &str) -> Option<String> {
    app.dialog().file().set_title(judul).blocking_pick_folder()?.into_path().ok().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command(async)]
pub fn baca_pengaturan(app: AppHandle) -> Hasil<pengaturan::Pengaturan> {
    pengaturan::baca(&berkas(&app)?)
}

#[tauri::command(async)]
pub fn pilih_lokasi(app: AppHandle) -> Hasil<pengaturan::Pengaturan> {
    let Some(f) = dialog(&app, "Pilih folder untuk alat dan cache Bilikode") else { return baca_pengaturan(app) };
    let kecil = f.to_lowercase();
    let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
    if f.len() <= 3 || (!windows.is_empty() && kecil.starts_with(&windows)) || kecil.contains(":\\program files") {
        return Err("Pilih folder khusus, bukan akar disk atau folder Windows. Buat folder baru lewat jendela tadi bila perlu.".into());
    }
    if f.starts_with("\\\\") {
        return Err("Folder jaringan tidak didukung.".into());
    }
    ubah(&app, |p| p.lokasi = Some(f))
}

#[tauri::command(async)]
pub fn tambah_folder(app: AppHandle) -> Hasil<pengaturan::Pengaturan> {
    let Some(f) = dialog(&app, "Pilih folder yang berisi proyek") else { return baca_pengaturan(app) };
    ubah(&app, |p| {
        if !p.folder_proyek.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
            p.folder_proyek.push(f);
        }
    })
}

/// Hanya menghapus dari daftar, isi folder tidak disentuh.
#[tauri::command(async)]
pub fn lepas_folder(app: AppHandle, folder: String) -> Hasil<pengaturan::Pengaturan> {
    ubah(&app, |p| p.folder_proyek.retain(|x| *x != folder))
}

#[tauri::command(async)]
pub fn pindai_proyek(app: AppHandle, peta: State<Peta>) -> Hasil<Vec<pindai::Proyek>> {
    let atur = pengaturan::baca(&berkas(&app)?)?;
    let mut semua: Vec<Proyek> = Vec::new();
    for f in &atur.folder_proyek {
        for p in pindai::pindai(f.as_ref())? {
            if !semua.iter().any(|x| x.id == p.id) {
                semua.push(p);
            }
        }
    }
    if let Some(l) = &atur.lokasi {
        for a in semua.iter_mut().flat_map(|p| &mut p.alat) {
            a.terpasang = sumber::terbaik(&a.versi, alat::versi_terpasang(l.as_ref(), a.alat).iter().map(String::as_str)).map(String::from);
        }
    }
    *peta.0.lock().unwrap() = semua.iter().map(|p| (p.id.clone(), p.clone())).collect();
    Ok(semua)
}

#[tauri::command(async)]
pub fn status_git(peta: State<Peta>, id: String) -> Hasil<Option<git::StatusGit>> {
    git::status(&peta.akar(&id)?)
}

#[tauri::command(async)]
pub fn ukuran_folder(peta: State<Peta>, id: String) -> Hasil<Vec<(String, f64)>> {
    let p = peta.cari(&id)?;
    let akar = Path::new(&p.jalur);
    Ok(p.folder.into_iter().map(|n| (n.clone(), alat::ukuran_mb(&akar.join(n)))).collect())
}

#[tauri::command(async)]
pub fn ukuran_proyek(peta: State<Peta>, id: String) -> Hasil<f64> {
    Ok(alat::ukuran_mb(&peta.akar(&id)?))
}

#[tauri::command(async)]
pub fn alat_terpasang(app: AppHandle) -> Hasil<Vec<alat::AlatTerpasang>> {
    Ok(pengaturan::baca(&berkas(&app)?)?.lokasi.map(|l| alat::terpasang(l.as_ref())).unwrap_or_default())
}

#[tauri::command(async)]
pub fn git_ambil(peta: State<Peta>, id: String) -> Hasil<()> {
    git::ambil(&peta.akar(&id)?)
}
#[tauri::command(async)]
pub fn git_tarik(peta: State<Peta>, id: String) -> Hasil<()> {
    git::tarik(&peta.akar(&id)?)
}
#[tauri::command(async)]
pub fn git_dorong(peta: State<Peta>, id: String) -> Hasil<()> {
    git::dorong(&peta.akar(&id)?)
}
#[tauri::command(async)]
pub fn akun_github() -> Hasil<Option<String>> {
    git::akun()
}
#[tauri::command(async)]
pub fn masuk_github() -> Hasil<()> {
    git::masuk()
}
#[tauri::command(async)]
pub fn daftar_repo() -> Hasil<Vec<git::Repo>> {
    git::daftar_repo()
}
/// Tujuan harus salah satu folder proyek yang sudah didaftarkan pengguna.
#[tauri::command(async)]
pub fn klon_repo(app: AppHandle, repo: String, folder: String) -> Hasil<String> {
    if !pengaturan::baca(&berkas(&app)?)?.folder_proyek.contains(&folder) {
        return Err("Pilih salah satu folder proyek yang terdaftar.".into());
    }
    git::klon(&repo, folder.as_ref()).map(|p| p.to_string_lossy().into_owned())
}

fn lokasi(app: &AppHandle) -> Hasil<PathBuf> {
    pengaturan::baca(&berkas(app)?)?.lokasi.map(PathBuf::from).ok_or_else(|| "Pilih folder Bilikode dulu di Pengaturan.".into())
}
fn siapkan(app: &AppHandle, p: &Proyek) -> Hasil<(jalan::Lingkungan, Vec<jalan::Kebutuhan>)> {
    let l = lokasi(app)?;
    let (ada, kurang) = jalan::cocokkan(&l, &p.alat);
    Ok((jalan::lingkungan(&l, &p.id, &ada, Some(p.jalur.as_ref()))?, kurang))
}

#[derive(Serialize)]
#[serde(tag = "jenis", rename_all = "lowercase")]
pub enum HasilNyala {
    Jalan { perintah: String },
    Kurang { kurang: Vec<jalan::Kebutuhan> },
    /// `pemakai` kosong bila port dipegang program di luar Bilikode.
    Port { port: u16, usul: Option<u16>, pemakai: Option<String> },
}

/// `port` diisi hanya saat pengguna memilih pindah dari port bawaan proyek.
#[tauri::command(async)]
pub fn nyalakan(app: AppHandle, peta: State<Peta>, penyala: State<Penyala>, id: String, skrip: Option<String>, port: Option<u16>) -> Hasil<HasilNyala> {
    let p = peta.cari(&id)?;
    let (l, kurang) = siapkan(&app, &p)?;
    if !kurang.is_empty() {
        return Ok(HasilNyala::Kurang { kurang });
    }
    let nama = skrip.or_else(|| p.skrip.first().map(|s| s.nama.clone())).ok_or("Proyek ini tidak punya skrip untuk dijalankan.")?;
    // Hanya skrip utama dan skrip pengembangan yang membuka server.
    let server = p.skrip.first().is_some_and(|s| s.nama == nama) || nama.ends_with("dev") || nama == "start";
    let pakai = port.or(p.port).filter(|_| server);
    if let Some(n) = pakai
        && !jalan::port_kosong(n)
    {
        return Ok(HasilNyala::Port { port: n, usul: jalan::port_berikutnya(n, &penyala.port_dipakai()), pemakai: penyala.pemakai_port(n) });
    }
    let bilik = lokasi(&app)?.join("bilik").join(&id);
    let perintah = jalan::susun(&p, &nama, port.filter(|n| Some(*n) != p.port), &bilik)?;
    penyala.nyalakan(&id, &perintah, p.jalur.as_ref(), &l, pakai, move |k: Kabar| drop(app.emit("bilik", k)))?;
    Ok(HasilNyala::Jalan { perintah: perintah.split(" && ").filter(|l| !l.starts_with(jalan::BUANG_PENANDA)).collect::<Vec<_>>().join(" && ").replace("call ", "") })
}

#[tauri::command(async)]
pub fn matikan(penyala: State<Penyala>, id: String) {
    penyala.matikan(&id);
}

#[tauri::command(async)]
pub fn buka(app: AppHandle, peta: State<Peta>, penyala: State<Penyala>, id: String, di: String) -> Hasil<()> {
    let p = peta.cari(&id)?;
    match di.as_str() {
        "folder" => jalan::buka_windows(&p.jalur),
        "peramban" => {
            let n = penyala.cari(&id).map(|b| b.port.load(Ordering::Relaxed)).filter(|n| *n != 0).ok_or("Bilik ini tidak sedang membuka alamat.")?;
            jalan::buka_windows(&format!("http://localhost:{n}"))
        }
        "terminal" => jalan::buka_terminal(p.jalur.as_ref(), &siapkan(&app, &p)?.0),
        "vscode" => jalan::buka_vscode(&p, &lokasi(&app)?.join("bilik").join(&id), &siapkan(&app, &p)?.0),
        _ => Err("Tujuan tidak dikenal.".into()),
    }
}

#[tauri::command(async)]
pub fn buka_repo(repo: String) -> Hasil<()> {
    if !git::repo_sah(&repo) {
        return Err("Nama repo tidak sah.".into());
    }
    jalan::buka_windows(&format!("https://github.com/{repo}"))
}

#[tauri::command(async)]
pub fn cari_alat(kurang: Vec<(String, String)>) -> Hasil<Vec<sumber::Calon>> {
    std::thread::scope(|s| {
        let k: Vec<_> = kurang.iter().map(|(a, m)| s.spawn(move || sumber::cari(a, m))).collect();
        k.into_iter().map(|t| t.join().map_err(|_| "Pencarian versi gagal.".to_string())?).collect()
    })
}

#[derive(Serialize, Clone)]
struct KabarPasang<'a> {
    alat: &'a str,
    versi: &'a str,
    tahap: &'a str,
    persen: f64,
}

/// Versi dicari ulang di sini supaya alamat dan hash tidak pernah berasal dari tampilan.
#[tauri::command(async)]
pub fn pasang_alat(app: AppHandle, kerja: State<Pemasangan>, alat: String, versi: String) -> Hasil<()> {
    let _giliran = kerja.kunci.try_lock().map_err(|_| "Pemasangan lain masih berjalan.")?;
    kerja.batal.store(false, Ordering::Relaxed);
    let l = lokasi(&app)?;
    let c = sumber::cari(&alat, &versi)?;
    if let Some(bebas) = jalan::ruang_kosong_mb(&l)
        && bebas < c.mb * 5.0
    {
        return Err("Ruang disk tidak cukup untuk alat ini.".into());
    }
    sumber::pasang(&l, &c, &kerja.batal, &|tahap, p| {
        drop(app.emit("pasang", KabarPasang { alat: &alat, versi: &c.versi, tahap, persen: p * 100.0 }));
    })
}
#[tauri::command(async)]
pub fn batal_pasang(kerja: State<Pemasangan>) {
    kerja.batal.store(true, Ordering::Relaxed);
}

#[tauri::command(async)]
pub fn hapus_alat(app: AppHandle, peta: State<Peta>, alat: String, versi: String) -> Hasil<()> {
    if let Some(p) = peta.0.lock().unwrap().values().find(|p| p.alat.iter().any(|a| a.alat == alat && a.terpasang.as_deref() == Some(&versi))) {
        return Err(format!("Masih dipakai {}.", p.nama));
    }
    hapus::hapus(&hapus::cek_alat(&lokasi(&app)?, &alat, &versi)?)
}

/// Mengembalikan daftar yang gagal beserta alasannya; sisanya terhapus.
#[tauri::command(async)]
pub fn hapus_folder(peta: State<Peta>, penyala: State<Penyala>, pilihan: Vec<(String, String)>) -> Vec<(String, String, String)> {
    pilihan
        .into_iter()
        .filter_map(|(id, nama)| {
            let kerja = || -> Hasil<()> {
                let p = peta.cari(&id)?;
                if penyala.cari(&id).is_some() {
                    return Err("Bilik masih menyala.".into());
                }
                if !p.folder.contains(&nama) {
                    return Err("Folder tidak ada di hasil pindai.".into());
                }
                hapus::hapus(&hapus::cek_folder(p.jalur.as_ref(), &nama)?)
            };
            kerja().err().map(|e| (id.clone(), nama.clone(), e))
        })
        .collect()
}

#[derive(Serialize)]
pub struct DaftarPaket {
    sumber: Vec<&'static str>,
    paket: Vec<paket::Paket>,
}
#[tauri::command(async)]
pub fn daftar_paket(peta: State<Peta>, id: String) -> Hasil<DaftarPaket> {
    let p = peta.cari(&id)?;
    Ok(DaftarPaket { sumber: paket::sumber(&p), paket: paket::daftar(&p) })
}

/// Keluaran pemasang masuk ke log bilik.
#[tauri::command(async)]
pub fn ubah_paket(app: AppHandle, peta: State<Peta>, id: String, sumber: String, nama: Vec<String>, dev: bool, hapus: bool) -> Hasil<()> {
    let p = peta.cari(&id)?;
    let (l, kurang) = siapkan(&app, &p)?;
    if !kurang.is_empty() {
        return Err("Alat proyek ini belum lengkap. Nyalakan sekali supaya Bilikode mengunduhnya.".into());
    }
    let (di, c) = paket::perintah(&p, &sumber, &nama, dev, hapus)?;
    let kabar = move |teks: String| drop(app.emit("bilik", Kabar::Log { id: id.clone(), teks }));
    kabar(format!("$ {}", c.replace("call ", "")));
    jalan::tunggu(&c, &di, &l, kabar)?;
    if sumber == "pip" {
        paket::catat_pip(p.jalur.as_ref(), &nama, hapus).map_err(|e| format!("Paket terpasang, tetapi requirements.txt tidak bisa diperbarui: {e}"))?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Tinjauan {
    mb: f64,
    bilik_mb: f64,
    cache: Vec<(&'static str, f64)>,
    belum_aman: Vec<String>,
    /// Data milik aplikasi Tauri yang pernah dibuka. Hanya disebut, tidak pernah dihapus.
    data_aplikasi: Vec<String>,
}

fn lokasi_bila_ada(app: &AppHandle) -> Hasil<Option<PathBuf>> {
    Ok(pengaturan::baca(&berkas(app)?)?.lokasi.map(PathBuf::from))
}

/// Isi yang akan hilang, dihitung sebelum pengguna menyetujui. Tidak mengubah apa pun.
#[tauri::command(async)]
pub fn tinjau_hapus(app: AppHandle, peta: State<Peta>, id: String) -> Hasil<Tinjauan> {
    let p = peta.cari(&id)?;
    let akar = Path::new(&p.jalur);
    let l = lokasi_bila_ada(&app)?;
    hapus::cek_proyek(akar, &pengaturan::baca(&berkas(&app)?)?.folder_proyek, l.as_deref())?;
    let cache = l.iter().flat_map(|l| alat::cache_proyek(&p).into_iter().filter_map(|n| Some((n, alat::ukuran_mb(&hapus::cek_cache(l, n).ok()?))))).filter(|c| c.1 >= 0.1).collect();
    Ok(Tinjauan {
        mb: alat::ukuran_mb(akar),
        bilik_mb: l.and_then(|l| hapus::cek_bilik(&l, &id)).map(|f| alat::ukuran_mb(&f)).unwrap_or(0.0),
        cache,
        belum_aman: git::belum_aman(akar),
        data_aplikasi: pindai::data_aplikasi(akar),
    })
}

/// Mengembalikan catatan untuk bagian yang tersisa. Galat berarti proyeknya belum terhapus.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn hapus_proyek(app: AppHandle, peta: State<Peta>, penyala: State<Penyala>, kerja: State<Pemasangan>, id: String, nama: String, permanen: bool, cache: Vec<String>) -> Hasil<Vec<String>> {
    let _giliran = kerja.kunci.try_lock().map_err(|_| "Tunggu pemasangan alat selesai dulu.")?;
    let p = peta.cari(&id)?;
    if nama != p.nama {
        return Err("Nama proyek yang diketik tidak sama.".into());
    }
    if penyala.cari(&id).is_some() {
        return Err("Bilik masih menyala.".into());
    }
    if !cache.is_empty() && !penyala.port_dipakai().is_empty() {
        return Err("Matikan semua bilik dulu untuk menghapus cache, atau jangan ikutkan cache.".into());
    }
    let akar = PathBuf::from(&p.jalur);
    let l = lokasi_bila_ada(&app)?;
    hapus::cek_proyek(&akar, &pengaturan::baca(&berkas(&app)?)?.folder_proyek, l.as_deref())?;
    hapus::cek_terkunci(&akar)?;
    if permanen {
        hapus::hapus(&akar)?;
    } else {
        // Folder besar yang bisa dibuat ulang tidak perlu memenuhi Recycle Bin.
        for f in p.folder.iter().filter_map(|n| hapus::cek_folder(&akar, n).ok()) {
            hapus::hapus(&f)?;
        }
        hapus::ke_sampah(&akar)?;
    }
    peta.0.lock().unwrap().remove(&id);
    let mut sisa = Vec::new();
    if let Some(l) = l {
        let bilik = hapus::cek_bilik(&l, &id).map(|f| hapus::hapus(&f));
        let lain = cache.iter().filter_map(|n| hapus::cek_cache(&l, n).ok()).map(|f| hapus::hapus(&f));
        sisa.extend(bilik.into_iter().chain(lain).filter_map(Result::err));
    }
    Ok(sisa)
}

#[derive(Serialize)]
pub struct Disk {
    kosong: Option<f64>,
    cache: Vec<(&'static str, f64)>,
}
#[tauri::command(async)]
pub fn keadaan_disk(app: AppHandle) -> Hasil<Disk> {
    let l = lokasi(&app)?;
    let cache = alat::CACHE.iter().map(|c| (c.0, alat::ukuran_mb(&l.join(c.1)))).filter(|c| c.1 >= 0.1).collect();
    Ok(Disk { kosong: jalan::ruang_kosong_mb(&l), cache })
}
#[tauri::command(async)]
pub fn hapus_cache(app: AppHandle, penyala: State<Penyala>, nama: String) -> Hasil<()> {
    if !penyala.port_dipakai().is_empty() {
        return Err("Matikan semua bilik dulu.".into());
    }
    hapus::hapus(&hapus::cek_cache(&lokasi(&app)?, &nama)?)
}

#[tauri::command(async)]
pub fn daftar_stack() -> Vec<baru::Stack> {
    baru::STACK.into()
}
#[tauri::command(async)]
pub fn kebutuhan_stack(app: AppHandle, stack: String) -> Hasil<Vec<jalan::Kebutuhan>> {
    Ok(jalan::cocokkan(&lokasi(&app)?, &baru::kebutuhan(baru::cari(&stack)?)).1)
}
#[tauri::command(async)]
pub fn buat_proyek(app: AppHandle, stack: String, nama: String, folder: String) -> Hasil<String> {
    if !pengaturan::baca(&berkas(&app)?)?.folder_proyek.contains(&folder) {
        return Err("Pilih salah satu folder proyek yang terdaftar.".into());
    }
    let l = lokasi(&app)?;
    let f = baru::buat(&l, baru::cari(&stack)?, &nama, folder.as_ref(), move |teks| drop(app.emit("buat", teks)))?;
    pindai::baca_proyek(&f).map(|p| p.id).ok_or_else(|| "Proyek dibuat, tetapi jenisnya tidak dikenali.".into())
}
