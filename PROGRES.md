# Gass Nyalip • catatan lanjutan

Brief terakhir menggantikan batas persetujuan di [usulan awal](docs/exec-plans/active/tahap-0.md). Target satu pemain lengkap. Pekerjaan dan commit hanya lokal di main. Jangan push, publikasi atau deploy. Proyek referensi hanya dibaca. Konsep asli milik pemilik, tetap utuh dan tidak dimasukkan secara otomatis dalam commit.

## Urutan dan bukti

1. Selesai. Awalnya tanpa kode dan tanpa commit. Portfolio dan d sudah diperiksa. Tiga percobaan keyboard di d dan pengukuran dicatat di FISIKA.md. npm list --depth=0 menunjukkan Next 16.4.6, Three 0.186.1, Playwright 1.66.1. Node 26.13.0, Chrome dan ffmpeg tersedia. Belum ada tes sebelum proyek diinisialisasi.
2. Aktif. Uji aturan di src/sim dengan node --test. Urutannya laju, belok dan drift, lawan dan skor, kecelakaan dan sendi, kemudian replay. Uji ulang data dengan langkah 1/120 detik. Persiapkan bahan terbuka dan video d secara terpisah. Jangan membuat visual sampai simulasi diuji.
3. Berikutnya dunia 3D, tiga kendaraan asli, kamera dan suara, alur menu sampai hasil, kontrol sentuh dan keyboard.
4. Verifikasi build, permainan dan pengulangan pada lebar 360, 768 dan 1440. Simpan bukti lokal di artifacts, lalu perbarui LAPORAN.md. Jangan klaim perangkat asli atau pemain awam tanpa bukti.

## Keputusan dan kendala

Pemilik menyetujui empat usulan awal. Pakai gas manual, rem tangan dua fungsi, lawan bisa disenggol, kontak lalu lintas menggagalkan ronde, pengemudi bersabuk. Posisi finis menentukan kemenangan, poin terpisah. Izin sudah ada untuk paket terbuka, aset terbuka, pengujian lokal, commit lokal dan maksimal tiga agen bersamaan. Tidak ada izin untuk tindakan eksternal lain. Belum ada uji pada HP fisik atau peserta awam.

### Pengereman dan bahan acuan

Lima tes kendali lulus setelah pembetulan lereng uji dan kecepatan kembalinya ban dari ketukan singkat. Perintah node --test tests/drive.test.ts. Enam sumber dunia ada di docs/referensi, aspal dan langit CC0 di public/world. Rekaman ulang referensi ada di artifacts/reference/{crash,descent-brake-slide}.mp4 (lokal, tidak dilacak Git) dengan catatan waktunya. Selanjutnya balapan, kontak dan pengulangan.

### Simulasi selesai diuji

npm test 19/19, npm run check lulus. Hasil di FISIKA.md. Jumlah kekalahan kini masuk rekaman agar skor dan posisi lawan cocok saat empat aliran kendali diputar ulang terpisah. Belum ada jaringan. Solver bentuk kotak dan sendi dibuat sendiri. Lanjutkan dunia, kendaraan, audio, kamera dan UI.

### Tampilan terpadu

Jalur dan menu sudah dirender di Chrome lokal. Bukti awal di artifacts/second-menu.jpg, second-phone.jpg dan second-race.jpg. Perbaikan pertama mengganti batas 24 prop karena objek ke-25 menggagalkan render. Cahaya, lapisan gunung dan batas bawah posisi mobil diperbaiki setelah melihat hasil pertama. Tiga model di src/three/cars.ts, pengemudi di driver.ts, vegetasi dan relief di flora.ts serta nature.ts, sky dan jalan di landscape.ts, kamera di view.ts, audio murni di audio.ts, menu di app. Selanjutnya uji lengkap, ukuran muat, video perbandingan, dan penyesuaian berdasarkan hasil.

### Uji produksi pertama

npm run build lulus. Jalankan npm run start -- --hostname 127.0.0.1 --port 3211 lalu node scripts/drive.mjs dan node scripts/play.mjs. Di artifacts/drive ada tiga hasil penuh dan screenshot. Papan hasil 1440 hatchback 3890 menang, 768 pikap 1833 menang, 360 angkot 2798 kalah cocok dengan replay. Di artifacts/play ada bukti sentuhan dua jari, pengaturan, pause dan uji waktu nyata. Transfer awal 2726212 byte. Sampel awal Intel UHD di 1440 32 fps p95 55,5 ms dan 360 mode ringan 75 fps. Masih perlu optimasi desktop, perbaikan benturan, uji ulang, video berdampingan dan laporan. Server dev lama tidak aktif.
