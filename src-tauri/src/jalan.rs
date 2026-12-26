//! Lingkungan terisolasi per bilik dan proses yang dijalankan di dalamnya.
use crate::{pindai::{Proyek, VersiAlat}, sumber};
use serde::Serialize;
use std::{
    collections::HashMap,
    ffi::c_void,
    fs,
    io::Read,
    net::{SocketAddr, TcpListener, TcpStream},
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU16, Ordering}},
    time::Duration,
};

type Hasil<T> = Result<T, String>;
const TANPA_JENDELA: u32 = 0x0800_0000;
const TERTAHAN: u32 = 0x4;
const KONSOL_BARU: u32 = 0x10;

// ---------- Job Object: semua turunan ikut mati saat pegangannya ditutup ----------
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(a: *const c_void, n: *const u16) -> *mut c_void;
    fn SetInformationJobObject(j: *mut c_void, k: i32, p: *const c_void, l: u32) -> i32;
    fn AssignProcessToJobObject(j: *mut c_void, p: *mut c_void) -> i32;
    fn TerminateJobObject(j: *mut c_void, c: u32) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn GetDiskFreeSpaceExW(d: *const u16, bebas: *mut u64, total: *mut u64, semua: *mut u64) -> i32;
}
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtResumeProcess(p: *mut c_void) -> i32;
}
#[repr(C)]
#[derive(Default)]
struct Batas {
    waktu: [i64; 2],
    bendera: u32,
    set_kerja: [usize; 2],
    aktif: u32,
    afinitas: usize,
    prioritas: u32,
    jadwal: u32,
    io: [u64; 6],
    memori: [usize; 4],
}

struct Job(*mut c_void);
// SAFETY: pegangan kernel boleh dipakai dari thread mana pun.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}
impl Job {
    fn baru() -> Hasil<Self> {
        let b = Batas { bendera: 0x2000, ..Default::default() }; // KILL_ON_JOB_CLOSE
        // SAFETY: ukuran dan susunan `Batas` sama dengan JOBOBJECT_EXTENDED_LIMIT_INFORMATION x64.
        unsafe {
            let j = Job(CreateJobObjectW(std::ptr::null(), std::ptr::null()));
            if j.0.is_null() || SetInformationJobObject(j.0, 9, (&raw const b).cast(), size_of::<Batas>() as u32) == 0 {
                return Err("Windows menolak membuat wadah proses.".into());
            }
            Ok(j)
        }
    }
    /// Proses dibuat tertahan, dimasukkan ke job, baru dilanjutkan: tidak ada anak yang lolos.
    fn mulai(&self, c: &mut Command) -> Hasil<Child> {
        let mut anak = c.creation_flags(TERTAHAN | TANPA_JENDELA).spawn().map_err(|e| format!("Perintah tidak bisa dijalankan: {e}"))?;
        let h = anak.as_raw_handle().cast();
        // SAFETY: `h` milik `anak` yang masih hidup.
        if unsafe { AssignProcessToJobObject(self.0, h) == 0 || NtResumeProcess(h) != 0 } {
            let _ = anak.kill();
            return Err("Proses tidak bisa dimasukkan ke wadahnya, jadi tidak dijalankan.".into());
        }
        Ok(anak)
    }
    fn hentikan(&self) {
        // SAFETY: pegangan masih terbuka selama `self` ada.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: ditutup tepat sekali.
            unsafe { CloseHandle(self.0) };
        }
    }
}

pub fn ruang_kosong_mb(folder: &Path) -> Option<f64> {
    let w: Vec<u16> = folder.to_string_lossy().encode_utf16().chain([0]).collect();
    let (mut a, mut b, mut c) = (0, 0, 0);
    // SAFETY: teks diakhiri nol dan ketiga penunjuk sah.
    (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut a, &mut b, &mut c) } != 0).then_some(a as f64 / 1e6)
}

// ---------- Lingkungan bilik ----------
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Kebutuhan {
    pub alat: String,
    pub minta: String,
}

/// Memasangkan kebutuhan proyek dengan alat yang sudah ada; sisanya dilaporkan kurang.
pub fn cocokkan(lokasi: &Path, alat: &[VersiAlat]) -> (Vec<(String, String)>, Vec<Kebutuhan>) {
    let (mut ada, mut kurang) = (Vec::new(), Vec::new());
    for a in alat {
        let punya = crate::alat::versi_terpasang(lokasi, a.alat);
        match sumber::terbaik(&a.versi, punya.iter().map(String::as_str)) {
            Some(v) => ada.push((a.alat.to_string(), v.to_string())),
            None => kurang.push(Kebutuhan { alat: a.alat.into(), minta: a.versi.clone() }),
        }
    }
    (ada, kurang)
}

pub struct Lingkungan(Vec<(String, String)>);

pub fn lingkungan(lokasi: &Path, id: &str, alat: &[(String, String)], akar: Option<&Path>) -> Hasil<Lingkungan> {
    let s = |p: PathBuf| p.to_string_lossy().replace('/', "\\");
    let bilik = lokasi.join("bilik").join(id);
    let cache = lokasi.join("cache");
    let sementara = lokasi.join("sementara");
    for f in [&bilik, &cache, &sementara, &bilik.join("global")] {
        fs::create_dir_all(f).map_err(|e| format!("Folder Bilikode tidak bisa ditulis: {e}"))?;
    }
    let (b, c) = (|n: &str| s(bilik.join(n)), |n: &str| s(cache.join(n)));
    let rumah = |v: &str| std::env::var(v).unwrap_or_default();
    let windows = rumah("SystemRoot");
    let mut jalan: Vec<String> = Vec::new();
    let mut e: Vec<(String, String)> = Vec::new();
    let mut atur = |k: &str, v: String| e.push((k.into(), v));
    if let Some(a) = akar && alat.iter().any(|x| x.0 == "python") {
        jalan.push(s(a.join(".venv/Scripts")));
        atur("VIRTUAL_ENV", s(a.join(".venv")));
    }
    for (a, v) in alat {
        let f = sumber::folder_alat(lokasi, a, v);
        match a.as_str() {
            "rust" => {
                jalan.push(s(lokasi.join("alat/cargo/bin")));
                atur("RUSTUP_TOOLCHAIN", v.clone());
            }
            "go" => {
                atur("GOROOT", s(f.clone()));
                jalan.push(s(f.join("bin")));
            }
            "flutter" => jalan.push(s(f.join("bin"))),
            _ => jalan.push(s(f)),
        }
    }
    jalan.extend([b("global"), format!("{windows}\\System32"), windows.clone(), format!("{windows}\\System32\\WindowsPowerShell\\v1.0")]);
    jalan.push(format!("{}\\Git\\cmd", rumah("ProgramFiles")));
    atur("PATH", jalan.join(";"));
    for (k, v) in [
        ("BUN_INSTALL", b("bun")),
        ("BUN_INSTALL_CACHE_DIR", c("bun")),
        ("npm_config_cache", c("npm")),
        ("npm_config_prefix", b("global")),
        ("npm_config_store_dir", c("pnpm")),
        ("npm_config_update_notifier", "false".into()),
        ("PNPM_HOME", b("pnpm")),
        ("COREPACK_HOME", c("corepack")),
        ("RUSTUP_HOME", s(lokasi.join("alat/rustup-home"))),
        ("CARGO_HOME", s(lokasi.join("alat/cargo"))),
        ("COMPOSER_HOME", b("composer")),
        ("COMPOSER_CACHE_DIR", c("composer")),
        ("PIP_CACHE_DIR", c("pip")),
        ("PIP_DISABLE_PIP_VERSION_CHECK", "1".into()),
        ("PYTHONUTF8", "1".into()),
        ("PYTHONUNBUFFERED", "1".into()),
        ("PUB_CACHE", c("pub")),
        ("GRADLE_USER_HOME", c("gradle")),
        ("GOPATH", b("go")),
        ("GOMODCACHE", c("go\\mod")),
        ("GOCACHE", c("go\\build")),
        ("GOENV", b("go.env")),
        ("GOTOOLCHAIN", "local".into()),
        ("GOTELEMETRYDIR", b("gotelemetry")),
        ("electron_config_cache", c("electron")),
        ("NG_CLI_ANALYTICS", "false".into()),
        ("ASTRO_TELEMETRY_DISABLED", "1".into()),
        ("NEXT_TELEMETRY_DISABLED", "1".into()),
        ("TEMP", s(sementara.clone())),
        ("TMP", s(sementara.clone())),
    ] {
        atur(k, v);
    }
    Ok(Lingkungan(e))
}

impl Lingkungan {
    fn pasang(&self, c: &mut Command) {
        // Sisa lingkungan dari induk (nvm, npm, bun, cargo) tidak boleh ikut ke bilik.
        for (k, _) in std::env::vars_os() {
            let k = k.to_string_lossy().into_owned();
            let kecil = k.to_lowercase();
            if ["npm_", "bun_", "nvm_", "cargo", "rust", "go", "python", "volta_", "fnm_", "tauri_", "webview2_"].iter().any(|a| kecil.starts_with(a)) || ["path", "node_options", "node_path", "node_env", "init_cwd", "port", "virtual_env", "php_ini_scan_dir", "phprc"].contains(&kecil.as_str()) {
                c.env_remove(k);
            }
        }
        for (k, v) in &self.0 {
            c.env(k, v);
        }
    }
    #[cfg(test)]
    fn ambil(&self, k: &str) -> &str {
        self.0.iter().find(|x| x.0 == k).map(|x| x.1.as_str()).unwrap_or("")
    }
}

// ---------- Menyusun perintah ----------
/// Nama skrip masuk ke cmd.exe, jadi hanya huruf aman yang diterima.
fn nama_aman(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || "-_:.@/".contains(c)) && !n.starts_with('-')
}

/// Perintah pengembangan yang menerima `--port`.
const PUNYA_PORT: [&str; 12] = ["vite", "nuxt dev", "--port", "next dev", "astro dev", "react-router dev", "ng serve", "docusaurus start", "expo start", "eleventy", "wxt", "spark serve"];

pub const BUANG_PENANDA: &str = "del /q ";

/// `port` terisi hanya bila pengguna memindahkan proyek ke port lain.
pub fn susun(p: &Proyek, nama: &str, port: Option<u16>, bilik: &Path) -> Hasil<String> {
    let skrip = p.skrip.iter().find(|s| s.nama == nama).ok_or("Skrip tidak ada di proyek ini.")?;
    let akar = Path::new(&p.jalur);
    let ada = |n: &str| akar.join(n).exists();
    // Penanda dibuang setelah pemasangan selesai. Bila masih ada, pemasangan sebelumnya terputus.
    let penanda = bilik.join("pemasangan-belum-selesai");
    let ulang = penanda.exists();
    let mut langkah: Vec<String> = Vec::new();
    if ada("composer.json") && (ulang || !ada("vendor")) {
        langkah.push("call composer install --no-interaction".into());
    }
    if p.alat.iter().any(|a| a.alat == "python") && (ulang || !ada(".venv")) {
        langkah.push("python -m venv .venv".into());
        if ada("requirements.txt") {
            langkah.push("python -m pip install -r requirements.txt".into());
        } else if ada("pyproject.toml") {
            langkah.push("python -m pip install -e .".into());
        }
    }
    let js = p.pemasang.as_deref();
    if let Some(m) = js && (skrip.dari_paket || skrip.perintah.contains("tauri dev")) && (ulang || !ada("node_modules")) {
        langkah.push(match m {
            "bun" if ada("bun.lock") || ada("bun.lockb") => "bun install --frozen-lockfile",
            "bun" => "bun install",
            "pnpm" if ada("pnpm-lock.yaml") => "pnpm install --frozen-lockfile",
            "pnpm" => "pnpm install",
            "npm" if ada("package-lock.json") => "call npm ci",
            "npm" => "call npm install",
            lain => return Err(format!("Pemasang paket {lain} belum didukung.")),
        }.into());
    }
    if !langkah.is_empty() && fs::create_dir_all(bilik).and_then(|_| fs::write(&penanda, "")).is_ok() {
        langkah.push(format!("{BUANG_PENANDA}\"{}\"", penanda.display()));
    }
    let mut utama = if skrip.dari_paket {
        if !nama_aman(nama) {
            return Err("Nama skrip memuat karakter yang tidak didukung.".into());
        }
        let m = js.unwrap_or("npm");
        format!("{}{m} run {nama}", if m == "npm" { "call " } else { "" })
    } else {
        skrip.perintah.clone()
    };
    if let Some(n) = port {
        // npm butuh pemisah sebelum argumen milik skrip.
        let pisah = if js == Some("npm") { " --" } else { "" };
        let isi = &skrip.perintah;
        if isi.contains("tauri dev") {
            if !p.jenis.contains(&"Nuxt") {
                return Err("Port aplikasi Tauri ini ditulis tetap di konfigurasinya. Matikan pemakai port itu dulu.".into());
            }
            let f = bilik.join("tauri-port.json");
            fs::write(&f, format!(r#"{{"build":{{"devUrl":"http://localhost:{n}"}}}}"#)).map_err(|e| e.to_string())?;
            utama += &format!("{pisah} --config \"{}\"", f.display());
        } else if isi.contains("artisan serve") {
            utama += &format!(" --port={n}");
        } else if isi.contains("runserver") {
            utama += &format!(" {n}");
        } else if let Some((awal, sisa)) = isi.split_once("php -S localhost:") {
            utama = format!("{awal}php -S localhost:{n}{}", sisa.trim_start_matches(|c: char| c.is_ascii_digit()));
        } else if isi.contains("streamlit run") {
            utama += &format!(" --server.port {n}");
        } else if isi.contains("electron-vite") {
            // Tidak punya opsi port, tetapi mencari port kosong sendiri; nomornya dibaca dari log.
        } else if PUNYA_PORT.iter().any(|k| isi.contains(k)) {
            utama += &format!("{pisah} --port {n}");
        }
    }
    langkah.push(utama);
    Ok(langkah.join(" && "))
}

// ---------- Port ----------
pub fn port_kosong(port: u16) -> bool {
    // Ada program yang hanya memakai salah satu dari IPv4 atau IPv6.
    ["127.0.0.1", "0.0.0.0", "[::1]"].iter().all(|a| match TcpListener::bind(format!("{a}:{port}")) {
        Ok(_) => true,
        Err(e) => e.kind() == std::io::ErrorKind::AddrNotAvailable,
    })
}
pub fn port_berikutnya(dari: u16, dipakai: &[u16]) -> Option<u16> {
    (dari.saturating_add(1)..=dari.saturating_add(200)).find(|p| !dipakai.contains(p) && port_kosong(*p))
}
fn port_menjawab(port: u16) -> bool {
    [SocketAddr::from(([127, 0, 0, 1], port)), SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], port))].iter().any(|a| TcpStream::connect_timeout(a, Duration::from_millis(250)).is_ok())
}

/// Mengambil satu baris. Baris yang ditimpa lewat `\r` (bilah kemajuan) hanya diambil keadaan akhirnya.
fn baris_utuh(sisa: &mut Vec<u8>) -> Option<Vec<u8>> {
    let i = sisa.iter().position(|x| *x == b'\n')?;
    let mut b: Vec<u8> = sisa.drain(..=i).collect();
    while b.last().is_some_and(|x| *x == b'\n' || *x == b'\r') {
        b.pop();
    }
    Some(b.rsplit(|x| *x == b'\r').next().unwrap_or_default().to_vec())
}

/// Membuang kode warna terminal.
fn polos(s: &str) -> String {
    let mut hasil = String::with_capacity(s.len());
    let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        if x != '\u{1b}' {
            if x == '\t' || !x.is_control() {
                hasil.push(x);
            }
            continue;
        }
        match c.next() {
            Some('[') => while c.next().is_some_and(|y| !('@'..='~').contains(&y)) {},
            Some(']') => while c.next().is_some_and(|y| y != '\u{7}' && y != '\u{1b}') {},
            _ => {}
        }
    }
    hasil
}
fn port_dari_log(s: &str) -> Option<u16> {
    ["http://localhost:", "http://127.0.0.1:", "http://0.0.0.0:", "http://[::1]:"].iter().find_map(|a| {
        let sisa = &s[s.find(a)? + a.len()..];
        sisa.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
    })
}

// ---------- Menjalankan ----------
#[derive(Serialize, Clone, Debug)]
#[serde(tag = "jenis", rename_all = "lowercase")]
pub enum Kabar {
    Log { id: String, teks: String },
    Menyala { id: String, port: Option<u16> },
    Berhenti { id: String, galat: Option<String> },
}

pub struct Berjalan {
    job: Job,
    berhenti: AtomicBool,
    pub port: AtomicU16,
}
#[derive(Default, Clone)]
pub struct Penyala(Arc<Mutex<HashMap<String, Arc<Berjalan>>>>);

impl Penyala {
    pub fn cari(&self, id: &str) -> Option<Arc<Berjalan>> {
        self.0.lock().unwrap().get(id).cloned()
    }
    pub fn pemakai_port(&self, port: u16) -> Option<String> {
        self.0.lock().unwrap().iter().find(|(_, b)| b.port.load(Ordering::Relaxed) == port).map(|(i, _)| i.clone())
    }
    pub fn port_dipakai(&self) -> Vec<u16> {
        self.0.lock().unwrap().values().map(|b| b.port.load(Ordering::Relaxed)).collect()
    }

    /// `port` 0 berarti proyek tanpa server.
    pub fn nyalakan(&self, id: &str, perintah: &str, akar: &Path, l: &Lingkungan, port: Option<u16>, kabar: impl Fn(Kabar) + Send + Sync + 'static) -> Hasil<()> {
        let mut peta = self.0.lock().unwrap();
        if peta.contains_key(id) {
            return Err("Bilik ini sudah menyala.".into());
        }
        let job = Job::baru()?;
        let mut c = Command::new(format!("{}\\System32\\cmd.exe", std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())));
        c.raw_arg(format!("/D /S /C \"{perintah}\"")).current_dir(akar).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        l.pasang(&mut c);
        if let Some(p) = port {
            c.env("PORT", p.to_string());
        }
        let mut anak = job.mulai(&mut c)?;
        let b = Arc::new(Berjalan { job, berhenti: AtomicBool::new(false), port: AtomicU16::new(port.unwrap_or(0)) });
        peta.insert(id.into(), b.clone());
        drop(peta);

        let kabar = Arc::new(kabar);
        let akhir = Arc::new(Mutex::new(String::new()));
        let pembaca: Vec<_> = [anak.stdout.take().map(|x| Box::new(x) as Box<dyn Read + Send>), anak.stderr.take().map(|x| Box::new(x) as Box<dyn Read + Send>)]
            .into_iter()
            .flatten()
            .map(|mut pipa| {
                let (id, b, kabar, akhir) = (id.to_string(), b.clone(), kabar.clone(), akhir.clone());
                std::thread::spawn(move || {
                    let (mut sisa, mut potong) = (Vec::new(), [0u8; 8192]);
                    let kirim = |baris: &[u8]| {
                        let t = polos(&String::from_utf8_lossy(baris));
                        if t.trim().is_empty() {
                            return;
                        }
                        if let Some(p) = port_dari_log(&t) {
                            b.port.store(p, Ordering::Relaxed);
                        }
                        *akhir.lock().unwrap() = t.clone();
                        kabar(Kabar::Log { id: id.clone(), teks: t });
                    };
                    while let Ok(n) = pipa.read(&mut potong) {
                        if n == 0 {
                            break;
                        }
                        sisa.extend_from_slice(&potong[..n]);
                        while let Some(b) = baris_utuh(&mut sisa) {
                            kirim(&b);
                        }
                        if sisa.len() > 1 << 20 {
                            sisa.clear();
                        }
                    }
                    kirim(&sisa);
                })
            })
            .collect();

        {
            let (id, b, kabar) = (id.to_string(), Arc::downgrade(&b), kabar.clone());
            let tanpa_server = port.is_none();
            std::thread::spawn(move || {
                for i in 0.. {
                    let Some(b) = b.upgrade() else { return };
                    if b.berhenti.load(Ordering::Relaxed) {
                        return;
                    }
                    let p = b.port.load(Ordering::Relaxed);
                    if p != 0 && port_menjawab(p) {
                        return kabar(Kabar::Menyala { id, port: Some(p) });
                    }
                    // Program tanpa server dianggap berjalan setelah lewat dua detik.
                    if tanpa_server && i == 4 {
                        kabar(Kabar::Menyala { id: id.clone(), port: None });
                    }
                    drop(b);
                    std::thread::sleep(Duration::from_millis(500));
                }
            });
        }

        let (peta, id) = (self.0.clone(), id.to_string());
        std::thread::spawn(move || {
            let status = anak.wait();
            let diminta = b.berhenti.swap(true, Ordering::Relaxed);
            // Turunan yang tertinggal ikut dihentikan supaya pipa log tertutup.
            b.job.hentikan();
            for p in pembaca {
                let _ = p.join();
            }
            peta.lock().unwrap().remove(&id);
            drop(b);
            let baik = diminta || status.as_ref().is_ok_and(|s| s.success());
            let galat = (!baik).then(|| {
                let kode = status.ok().and_then(|s| s.code()).unwrap_or(-1);
                format!("Berhenti sendiri dengan kode {kode}. {}", akhir.lock().unwrap().trim())
            });
            kabar(Kabar::Berhenti { id, galat });
        });
        Ok(())
    }

    pub fn matikan(&self, id: &str) {
        if let Some(b) = self.cari(id) {
            b.berhenti.store(true, Ordering::Relaxed);
            b.job.hentikan();
        }
    }
}

/// Menjalankan satu perintah sampai selesai di dalam bilik, baris demi baris.
pub fn tunggu(perintah: &str, akar: &Path, l: &Lingkungan, kabar: impl Fn(String) + Send + Sync + 'static) -> Hasil<()> {
    let (kirim, terima) = std::sync::mpsc::channel();
    Penyala::default().nyalakan("kerja", perintah, akar, l, None, move |k| match k {
        Kabar::Log { teks, .. } => kabar(teks),
        Kabar::Berhenti { galat, .. } => drop(kirim.send(galat)),
        Kabar::Menyala { .. } => {}
    })?;
    match terima.recv().map_err(|e| e.to_string())? {
        Some(g) => Err(g),
        None => Ok(()),
    }
}

// ---------- Membuka di program lain ----------
pub fn buka_terminal(akar: &Path, l: &Lingkungan) -> Hasil<()> {
    let mut c = Command::new(format!("{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe", std::env::var("SystemRoot").unwrap_or_default()));
    c.arg("-NoLogo").current_dir(akar).creation_flags(KONSOL_BARU);
    l.pasang(&mut c);
    c.spawn().map(drop).map_err(|e| e.to_string())
}

/// VS Code membuka jendela baru lewat proses lama, jadi lingkungannya dititipkan di berkas workspace.
pub fn buka_vscode(p: &Proyek, bilik: &Path, l: &Lingkungan) -> Hasil<()> {
    let exe = [("LOCALAPPDATA", "Programs\\Microsoft VS Code\\Code.exe"), ("ProgramFiles", "Microsoft VS Code\\Code.exe")]
        .iter()
        .filter_map(|(v, n)| std::env::var(v).ok().map(|d| Path::new(&d).join(n)))
        .find(|f| f.exists())
        .ok_or("VS Code tidak ditemukan di laptop ini.")?;
    let env: serde_json::Map<String, serde_json::Value> = l.0.iter().map(|(k, v)| (k.clone(), v.clone().into())).collect();
    let isi = serde_json::json!({ "folders": [{ "path": p.jalur }], "settings": { "terminal.integrated.env.windows": env } });
    let f = bilik.join(format!("{}.code-workspace", p.nama));
    fs::write(&f, serde_json::to_vec_pretty(&isi).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let mut c = Command::new(exe);
    c.arg(&f).creation_flags(TANPA_JENDELA);
    l.pasang(&mut c);
    c.spawn().map(drop).map_err(|e| e.to_string())
}

/// Folder atau alamat http; keduanya disusun backend, bukan dari tampilan.
pub fn buka_windows(sasaran: &str) -> Hasil<()> {
    Command::new(format!("{}\\explorer.exe", std::env::var("SystemRoot").unwrap_or_default())).arg(sasaran).spawn().map(drop).map_err(|e| e.to_string())
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn pemasangan_terputus_diulang() {
        let (d, bilik) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        fs::write(d.path().join("package.json"), r#"{"packageManager":"bun@1.4.4","scripts":{"dev":"vite"}}"#).unwrap();
        let p = crate::pindai::baca_proyek(d.path()).unwrap();
        let c = || susun(&p, "dev", Some(5200), bilik.path()).unwrap();
        assert!(c().starts_with("bun install && del /q \""));
        // Folder paket sudah ada, tetapi pemasangannya tidak pernah selesai.
        fs::create_dir(d.path().join("node_modules")).unwrap();
        assert!(c().starts_with("bun install && "));
        fs::remove_file(bilik.path().join("pemasangan-belum-selesai")).unwrap();
        assert_eq!(c(), "bun run dev --port 5200");
    }
    use std::sync::mpsc::channel;

    fn l(d: &Path) -> Lingkungan {
        lingkungan(d, "uji", &[], None).unwrap()
    }
    #[test]
    fn lingkungan_tidak_memakai_alat_laptop() {
        let d = tempfile::tempdir().unwrap();
        let l = lingkungan(d.path(), "x", &[("bun".into(), "1.3.6".into()), ("go".into(), "1.27.5".into())], None).unwrap();
        let p = l.ambil("PATH");
        assert!(p.contains("alat\\bun\\1.3.6;") && p.contains("go\\1.27.5\\bin;"), "{p}");
        assert!(!p.to_lowercase().contains("appdata\\roaming\\npm") && !p.contains(".cargo"));
        assert!(l.ambil("BUN_INSTALL_CACHE_DIR").ends_with("cache\\bun"));
    }
    #[test]
    fn port_dan_warna() {
        assert_eq!(polos("\u{1b}[32m➜\u{1b}[39m Local: \u{1b}[36mhttp://localhost:5173/"), "➜ Local: http://localhost:5173/");
        assert_eq!(port_dari_log("  Local: http://localhost:5173/"), Some(5173));
        assert_eq!(port_dari_log("tanpa alamat"), None);
        let mut s = b"halo\r\n 10%\r 90%\rselesai\nsisa".to_vec();
        assert_eq!(baris_utuh(&mut s).unwrap(), b"halo");
        assert_eq!(baris_utuh(&mut s).unwrap(), b"selesai");
        assert!(baris_utuh(&mut s).is_none() && s == b"sisa");
        let pegang = TcpListener::bind("127.0.0.1:0").unwrap();
        let p = pegang.local_addr().unwrap().port();
        assert!(!port_kosong(p) && port_menjawab(p));
        assert_ne!(port_berikutnya(p - 1, &[]), Some(p));
    }
    #[test]
    fn nama_skrip_disaring() {
        assert!(nama_aman("dev") && nama_aman("desktop:dev") && !nama_aman("dev & del") && !nama_aman("--x") && !nama_aman("a\"b"));
    }
    #[test]
    fn gagal_dilaporkan_dan_matikan_membunuh_turunan() {
        let d = tempfile::tempdir().unwrap();
        let p = Penyala::default();
        let (k, t) = channel();
        p.nyalakan("a", "echo halo && exit 3", d.path(), &l(d.path()), None, move |x| drop(k.send(x))).unwrap();
        assert!(matches!(t.recv_timeout(Duration::from_secs(20)).unwrap(), Kabar::Log { teks, .. } if teks.trim() == "halo"));
        assert!(matches!(t.recv_timeout(Duration::from_secs(20)).unwrap(), Kabar::Berhenti { galat: Some(g), .. } if g.contains("kode 3")));
        let (k, t) = channel();
        p.nyalakan("b", "cmd /c ping -n 60 127.0.0.1", d.path(), &l(d.path()), None, move |x| drop(k.send(x))).unwrap();
        assert!(p.nyalakan("b", "echo", d.path(), &l(d.path()), None, |_| {}).is_err());
        let _ = t.recv_timeout(Duration::from_secs(20)).unwrap();
        p.matikan("b");
        // Pipa hanya tertutup bila cucu (ping) ikut mati.
        loop {
            if let Kabar::Berhenti { galat, .. } = t.recv_timeout(Duration::from_secs(8)).expect("turunan masih hidup") {
                assert!(galat.is_none());
                break;
            }
        }
        assert!(p.cari("b").is_none());
    }
}
