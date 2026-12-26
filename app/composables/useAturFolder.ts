/** Tombol pemilih folder: membuka dialog Windows, menampilkan galat bila ditolak. */
export function useAturFolder() {
  const { asli, aturFolder } = useBilikode()
  const toast = useToast()
  return async (cara: 'pilih_lokasi' | 'tambah_folder' | 'lepas_folder', folder?: string) => {
    if (!asli) {
      toast.add({ title: 'Hanya di aplikasi desktop', description: 'Peramban ini menampilkan data contoh.', color: 'warning', icon: 'i-lucide-flask-conical' })
      return
    }
    try {
      await aturFolder(cara, folder)
    }
    catch (e) {
      toast.add({ title: 'Folder tidak bisa dipakai', description: pesanGalat(e), color: 'error', icon: 'i-lucide-triangle-alert' })
    }
  }
}
