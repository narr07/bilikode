#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Bilikode hanya mendukung Windows.");

mod alat;
mod baru;
mod git;
mod hapus;
mod jalan;
mod pengaturan;
mod paket;
mod perintah;
mod pindai;
mod sumber;

use tauri::{Manager, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(perintah::Peta::default())
        .manage(perintah::Pemasangan::default())
        .manage(jalan::Penyala::default())
        .on_window_event(|w, e| {
            let WindowEvent::CloseRequested { api, .. } = e else { return };
            let n = w.state::<jalan::Penyala>().port_dipakai().len();
            if n == 0 {
                return;
            }
            api.prevent_close();
            let app = w.app_handle().clone();
            // Saat proses Bilikode berakhir, Windows menutup semua proses di dalam job-nya.
            w.dialog()
                .message(format!("{n} bilik masih menyala. Matikan semuanya lalu tutup Bilikode?"))
                .title("Tutup Bilikode")
                .buttons(MessageDialogButtons::OkCancelCustom("Matikan dan tutup".into(), "Batal".into()))
                .show(move |ya| {
                    if ya {
                        app.exit(0);
                    }
                });
        })
        .invoke_handler(tauri::generate_handler![
            perintah::baca_pengaturan,
            perintah::pilih_lokasi,
            perintah::tambah_folder,
            perintah::lepas_folder,
            perintah::pindai_proyek,
            perintah::status_git,
            perintah::ukuran_folder,
            perintah::ukuran_proyek,
            perintah::alat_terpasang,
            perintah::git_ambil,
            perintah::git_tarik,
            perintah::git_dorong,
            perintah::akun_github,
            perintah::masuk_github,
            perintah::daftar_repo,
            perintah::klon_repo,
            perintah::nyalakan,
            perintah::matikan,
            perintah::buka,
            perintah::buka_repo,
            perintah::cari_alat,
            perintah::pasang_alat,
            perintah::batal_pasang,
            perintah::hapus_alat,
            perintah::hapus_folder,
            perintah::tinjau_hapus,
            perintah::hapus_proyek,
            perintah::daftar_paket,
            perintah::ubah_paket,
            perintah::keadaan_disk,
            perintah::hapus_cache,
            perintah::daftar_stack,
            perintah::kebutuhan_stack,
            perintah::buat_proyek,
        ])
        .run(tauri::generate_context!())
        .expect("Bilikode gagal dijalankan");
}
