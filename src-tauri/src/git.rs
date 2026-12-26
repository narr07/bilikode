//! Git lewat git.exe, GitHub lewat GitHub CLI (gh). Token tidak pernah dibaca atau disimpan Bilikode.
use serde::{Deserialize, Serialize};
use std::{
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
};

const TANPA_JENDELA: u32 = 0x0800_0000;
const JENDELA_BARU: u32 = 0x0000_0010;

#[derive(Serialize, Default, PartialEq, Debug)]
pub struct StatusGit {
    pub cabang: String,
    pub perubahan: usize,
    pub depan: usize,
    pub belakang: usize,
    pub punya_hulu: bool,
    /// "pemilik/repo" bila remote origin ada di GitHub.
    pub github: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(deserialize = "camelCase"))]
pub struct Repo {
    #[serde(rename(serialize = "nama"))]
    name_with_owner: String,
    #[serde(rename(serialize = "keterangan"), default)]
    description: Option<String>,
    #[serde(rename(serialize = "privat"))]
    is_private: bool,
    #[serde(rename(serialize = "arsip"))]
    is_archived: bool,
    #[serde(rename(serialize = "diperbarui"))]
    pushed_at: Option<String>,
}

fn jalankan(mut c: Command, nama: &str) -> Result<String, String> {
    let k = c
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .creation_flags(TANPA_JENDELA)
        .output()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("{nama} belum terpasang di laptop ini.") } else { e.to_string() })?;
    if k.status.success() {
        return Ok(String::from_utf8_lossy(&k.stdout).into_owned());
    }
    let galat = String::from_utf8_lossy(&k.stderr).trim().to_string();
    Err(if galat.is_empty() { format!("{nama} berhenti dengan {}.", k.status) } else { galat })
}

fn git(folder: &Path, arg: &[&str]) -> Result<String, String> {
    let mut c = Command::new("git");
    // fsmonitor bisa menjalankan program dari konfigurasi repo; dimatikan supaya membaca tetap aman.
    c.arg("-C").arg(folder).args(["--no-optional-locks", "-c", "core.fsmonitor=false"]).args(arg);
    jalankan(c, "Git")
}
fn gh(arg: &[&str]) -> Result<String, String> {
    let mut c = Command::new("gh");
    c.args(arg);
    jalankan(c, "GitHub CLI")
}

/// Hanya huruf, angka, titik, garis: tidak ada celah untuk opsi atau jalur lain.
pub fn repo_sah(r: &str) -> bool {
    let sah = |s: &str| !s.is_empty() && s.len() <= 100 && !s.starts_with(['-', '.']) && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    r.split_once('/').is_some_and(|(p, n)| sah(p) && sah(n))
}

pub fn repo_dari_url(url: &str) -> Option<String> {
    let sisa = url.trim().split_once("github.com").map(|(_, s)| s.trim_start_matches([':', '/']))?;
    let r = sisa.trim_end_matches('/').trim_end_matches(".git").to_string();
    repo_sah(&r).then_some(r)
}

fn urai_status(s: &str) -> StatusGit {
    let mut g = StatusGit::default();
    for b in s.lines() {
        if let Some(c) = b.strip_prefix("# branch.head ") {
            g.cabang = c.into();
        } else if let Some(ab) = b.strip_prefix("# branch.ab ") {
            g.punya_hulu = true;
            let mut n = ab.split(' ').map(|x| x[1..].parse().unwrap_or(0));
            g.depan = n.next().unwrap_or(0);
            g.belakang = n.next().unwrap_or(0);
        } else if !b.starts_with('#') && !b.is_empty() {
            g.perubahan += 1;
        }
    }
    g
}

/// `None` bila folder ini bukan akar repo Git.
pub fn status(folder: &Path) -> Result<Option<StatusGit>, String> {
    if !folder.join(".git").exists() {
        return Ok(None);
    }
    let mut g = urai_status(&git(folder, &["status", "--porcelain=v2", "--branch"])?);
    g.github = git(folder, &["remote", "get-url", "origin"]).ok().and_then(|u| repo_dari_url(&u));
    Ok(Some(g))
}

/// None bila bukan repo Git. `true` hanya bila folder diabaikan dan tidak berisi berkas yang dilacak.
pub fn diabaikan(akar: &Path, nama: &str) -> Option<bool> {
    git(akar, &["rev-parse", "--git-dir"]).ok()?;
    let dilacak = git(akar, &["ls-files", "--", nama]).map(|s| !s.trim().is_empty()).unwrap_or(true);
    Some(!dilacak && git(akar, &["check-ignore", "-q", "--", nama]).is_ok())
}

/// Pekerjaan yang hanya ada di laptop ini, dalam kalimat untuk ditampilkan sebelum proyek dihapus.
pub fn belum_aman(folder: &Path) -> Vec<String> {
    if !folder.join(".git").exists() {
        return vec!["Proyek ini tidak punya repo Git sendiri. Folder ini mungkin satu-satunya salinan.".into()];
    }
    let mut p = Vec::new();
    // Git yang tidak bisa dibaca dianggap berisiko, bukan dianggap bersih.
    let mut hitung = |arg: &[&str], pesan: &str| match git(folder, arg) {
        Ok(s) => {
            let n = s.lines().filter(|b| !b.trim().is_empty()).count();
            if n > 0 {
                p.push(format!("{n} {pesan}"));
            }
        }
        Err(e) => p.push(format!("Git tidak terbaca: {e}")),
    };
    hitung(&["status", "--porcelain", "--untracked-files=all"], "berkas diubah atau baru dan belum di-commit.");
    hitung(&["log", "--format=%h", "--branches", "--tags", "--not", "--remotes"], "commit belum dikirim ke GitHub atau remote lain.");
    hitung(&["stash", "list"], "simpanan sementara (stash) hanya ada di laptop ini.");
    if git(folder, &["remote"]).is_ok_and(|s| s.trim().is_empty()) {
        p.push("Repo ini belum tersambung ke GitHub atau remote lain.".into());
    }
    if std::fs::read_dir(folder.join(".git/worktrees")).is_ok_and(|mut d| d.next().is_some()) {
        p.push("Repo ini punya worktree di folder lain yang akan ikut rusak.".into());
    }
    p
}

pub fn ambil(folder: &Path) -> Result<(), String> {
    git(folder, &["fetch", "--prune", "origin"]).map(drop)
}
/// Hanya maju lurus: tidak pernah membuat merge atau menimpa pekerjaan lokal.
pub fn tarik(folder: &Path) -> Result<(), String> {
    git(folder, &["pull", "--ff-only"]).map(drop)
}
/// Tanpa paksa. Cabang yang belum punya pasangan di GitHub dibuatkan dengan nama sama.
pub fn dorong(folder: &Path) -> Result<(), String> {
    let s = status(folder)?.ok_or("Proyek ini belum memakai Git.")?;
    if s.cabang == "(detached)" {
        return Err("Proyek tidak sedang berada di cabang mana pun.".into());
    }
    if s.punya_hulu { git(folder, &["push"]) } else { git(folder, &["push", "-u", "origin", &s.cabang]) }.map(drop)
}

pub fn akun() -> Result<Option<String>, String> {
    match gh(&["auth", "token", "--hostname", "github.com"]) {
        Err(e) if e.contains("belum terpasang") => Err(e),
        Err(_) => Ok(None),
        Ok(_) => gh(&["api", "user", "--jq", ".login"]).map(|s| Some(s.trim().into())),
    }
}
/// Login berlangsung di jendela gh sendiri, jadi kode dan token tidak melewati Bilikode.
pub fn masuk() -> Result<(), String> {
    Command::new("gh")
        .args(["auth", "login", "--hostname", "github.com", "--git-protocol", "https", "--web"])
        .creation_flags(JENDELA_BARU)
        .spawn()
        .map_err(|_| "GitHub CLI belum terpasang di laptop ini.".to_string())?
        .wait()
        .map(drop)
        .map_err(|e| e.to_string())
}
pub fn daftar_repo() -> Result<Vec<Repo>, String> {
    let s = gh(&["repo", "list", "--limit", "200", "--json", "nameWithOwner,description,isPrivate,isArchived,pushedAt"])?;
    serde_json::from_str(&s).map_err(|e| format!("Jawaban GitHub tidak dikenali: {e}"))
}
pub fn klon(repo: &str, induk: &Path) -> Result<std::path::PathBuf, String> {
    if !repo_sah(repo) {
        return Err("Nama repo tidak sah.".into());
    }
    let tujuan = induk.join(repo.split_once('/').map(|x| x.1).unwrap_or(repo));
    if tujuan.exists() {
        return Err(format!("Folder {} sudah ada. Tidak ada yang ditimpa.", tujuan.display()));
    }
    let t = tujuan.to_string_lossy().into_owned();
    gh(&["repo", "clone", repo, &t])?;
    Ok(tujuan)
}

#[cfg(test)]
mod uji {
    use super::*;
    #[test]
    fn status_diurai() {
        let g = urai_status("# branch.oid abc\n# branch.head main\n# branch.upstream origin/main\n# branch.ab +2 -1\n1 .M N... a\n? b\n");
        assert_eq!(g, StatusGit { cabang: "main".into(), perubahan: 2, depan: 2, belakang: 1, punya_hulu: true, github: None });
        assert!(!urai_status("# branch.head baru\n").punya_hulu);
    }
    #[test]
    fn url_dan_nama_repo() {
        for u in ["https://github.com/a/b.git", "git@github.com:a/b.git", "https://rahasia@github.com/a/b\n"] {
            assert_eq!(repo_dari_url(u).as_deref(), Some("a/b"));
        }
        assert_eq!(repo_dari_url("https://gitlab.com/a/b"), None);
        for r in ["a", "a/../b", "a/..", "-x/b", "a/-b", "a/b c", "a/b/c", "/b"] {
            assert!(!repo_sah(r), "{r}");
        }
    }
    #[test]
    fn repo_lokal_sungguhan() {
        let d = tempfile::tempdir().unwrap();
        let (jauh, a) = (d.path().join("jauh.git"), d.path().join("a"));
        std::fs::create_dir(&a).unwrap();
        assert_eq!(status(&a).unwrap(), None);
        git(d.path(), &["init", "-q", "--bare", &jauh.to_string_lossy()]).unwrap();
        git(&a, &["init", "-q", "-b", "utama"]).unwrap();
        git(&a, &["remote", "add", "origin", &jauh.to_string_lossy()]).unwrap();
        std::fs::write(a.join("x"), "1").unwrap();
        assert_eq!(status(&a).unwrap().unwrap().perubahan, 1);
        git(&a, &["add", "."]).unwrap();
        git(&a, &["-c", "user.name=u", "-c", "user.email=u@u", "commit", "-qm", "x"]).unwrap();
        assert!(belum_aman(&a).iter().any(|p| p.starts_with("1 commit")));
        dorong(&a).unwrap();
        assert!(belum_aman(&a).is_empty());
        std::fs::write(a.join("y"), "1").unwrap();
        assert_eq!(belum_aman(&a).len(), 1);
        std::fs::remove_file(a.join("y")).unwrap();
        assert_eq!(belum_aman(d.path()).len(), 1);
        let s = status(&a).unwrap().unwrap();
        assert!(s.punya_hulu && s.perubahan == 0 && s.depan == 0);
        tarik(&a).unwrap();
        assert!(klon("a/a", d.path()).unwrap_err().contains("sudah ada"));
    }
}
