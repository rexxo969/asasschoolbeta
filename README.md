# Ruang Ujian (Rust, Android)

## Struktur layar
Siswa (awal) → Soal → Hasil. PIN Guru → Dashboard → Pelajaran → Form Soal.

## Teknologi
Rust + egui/eframe (NativeActivity). Data disimpan lokal di folder pribadi aplikasi.

## Bikin APK lewat GitHub
1. Buat repository **Private**, upload semua isi folder ini termasuk `.github`.
2. **Settings > Secrets and variables > Actions > New repository secret**:
   nama `PIN_GURU`, isi 6 sampai 8 angka. Jangan beri tahu siswa.
3. **Actions > Build APK > Run workflow**. Tunggu centang hijau.
4. Unduh `ruang-ujian-apk`, ekstrak, pasang di HP (Android 8+).
   Hapus versi lama dulu bila gagal dipasang.

## Soal
Untuk semua HP: edit `assets/soal.txt` lalu build ulang (`=` pelajaran, `?` soal, `-` salah, `*` benar).
Untuk satu HP: lewat Mode Guru.

## Coba di laptop
    PIN_GURU=123456 cargo run

## Uji di beberapa HP asli sebelum dipakai
Belum satu pun fitur Android di bawah ini diuji.
- [ ] Screenshot dan rekam layar ditolak
- [ ] Tekan Home: hitungan bertambah 1
- [ ] Recent apps: hitungan bertambah
- [ ] Tarik panel notifikasi: catat hasilnya
- [ ] Split screen / floating window: tidak bisa, atau terdeteksi
- [ ] Diam 2 menit di soal: layar tetap menyala, hitungan tidak bertambah
- [ ] Setelah dikumpulkan: layar bisa mati lagi
- [ ] Tutup paksa lalu buka: jawaban masih ada, hitungan bertambah
- [ ] Hitungan ke-3: otomatis dikumpulkan
- [ ] Tombol Kembali HP saat ujian
- [ ] Bagian atas tidak tertutup status bar

## Batasan
- Tidak bisa mencegah HP kedua, contekan kertas, atau bertanya ke teman.
- Hapus data / instal ulang mengulang ujian dan menghapus hasil.
- Soal dan kunci ada di dalam APK; orang yang paham teknis bisa membongkarnya.
- PIN disimpan sebagai hash Argon2, tapi PIN angka tetap bisa ditebak oleh orang yang membongkar APK.
- Hasil hanya tersimpan di HP masing-masing.
