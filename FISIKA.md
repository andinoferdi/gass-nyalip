# Gass Nyalip • acuan fisika dan verifikasi

Acuan dari permainan lokal Low Sun (Copy). Kolom usulan menunjukkan tujuan, hasil aktual dicatat terpisah. Tidak ada kode atau aset referensi yang diimpor.

## Sepuluh kelompok perilaku

**Main** berarti terlihat saat mengendalikan permainan di browser 854 × 480. **Ukur** berarti saya menjalankan simulasi asli dengan kondisi awal yang ditentukan, tanpa mengubah berkasnya. **Baca** berarti perilaku ditemukan di aturan sumber dan masih perlu dibuktikan lewat permainan. Satu kelompok bisa punya beberapa jenis bukti.

| No. | Perilaku di d dan buktinya | Yang harus tampak di mobil jika disetujui |
|---|---|---|
| 1. Turunan | **Main, ukur.** Mulai dalam keadaan bergerak. Makin curam, makin cepat. Hambatan udara makin kuat saat laju naik. Merunduk mengurangi hambatan. Berdiri bisa tetap menambah laju di jalan curam. Belokan berat ikut mengikis laju. **Baca.** Ada batas bawah 3 m/detik selama berkendara. | Gas mengambil peran merunduk. Saat dilepas mobil tetap menggelinding. Bandingkan pertambahan kecepatan pada dua kemiringan, lalu pada jalan yang melandai. |
| 2. Bobot dan momentum | **Ukur.** Sesudah kemudi dilepas, gerak menyamping berlanjut dan mereda. **Baca.** Kemudi masuk bertahap dan kembali lebih cepat. Kepala, pinggul, bahu dan papan merespons pada waktu berlainan. Perubahan arah tetap berangkat dari pose sebelumnya. | Gerak menyamping mengikuti hasil ukur. Bodi miring dan suspensi tertekan lalu kembali. Kepala pengemudi menyusul. Uji banting setir balik sebelum mobil kembali tegak. |
| 3. Belok | **Main, ukur.** Papan mengikuti sebagian lengkungan jalan. Pemain memilih jalur. Jalur dalam lebih pendek. Merunduk mengurangi kemampuan membelok. Pada laju tinggi, membelok penuh bisa tetap membuat pemain melebar. **Baca.** Di awal ada bantuan belok dan slide. Pemain yang mengulang bisa mengambil alih lebih awal. | Bantuan kecil di tikungan pertama. Selebihnya pemain memilih jalur sendiri. Uji masuk dari sisi dalam dan luar, dengan gas dan tanpa gas. |
| 4. Cengkeraman | **Ukur, baca.** Kebutuhan gaya belok naik empat kali saat kecepatan berlipat dua pada radius sama. Batas nominal tegak 9 m/detik², merunduk 6,4 dan bisa turun ke 3,2, slide penuh 15. Bagian awal rute pertama lebih toleran. Getaran memperhitungkan tikungan hingga 0,6 detik ke depan. Dekat tepi, bantuan tambahan berlaku saat slide atau mengoreksi ke dalam. | Saat gas ditahan ban bisa kehilangan daya belok. Ban dan kamera memberi peringatan sebelum keluar. Uji terlambat mengoreksi, segera mengoreksi dan membiarkan setir netral. |
| 5. Rem dan selip | **Main, ukur, baca.** Satu tombol. Di atas 7 m/detik, arah mengikuti kemudi atau arah tikungan ketika kemudi netral. Ketukan di bawah 0,24 detik memperpanjang gerak singkat hingga sekitar 0,40 detik. Awal slide menarik ke dalam. Tahan untuk membuang laju sambil memperkuat belokan. Saat dilepas, papan perlu waktu untuk lurus. Slide lurus tidak memberi poin. | Rem tangan yang sama untuk mengetuk dan menahan. Buritan bergeser, mobil tetap bisa diarahkan. Uji batas waktu ketukan, pelepasan di tengah gerak, arah berlawanan dan kecepatan rendah. |
| 6. Guncangan dan benda lepas | **Baca.** Tidak ditemukan kendali lompat atau fase terbang bebas saat melaju normal. Roda dan tubuh bergetar. Batu menggelinding, memantul lalu kehilangan energi. Kerikil mengurangi laju 2%. Batu berjari-jari di atas 12,5 cm menjatuhkan pemain. Kerucut terpental dan memotong 2,2 m/detik. **Ukur.** Peristiwa batu muncul di dua rute. | Suspensi mengikuti jalan dan bereaksi saat melindas benda. Pertahankan konsekuensi kecil dan besar. Ukuran benda yang membahayakan disesuaikan dengan roda mobil. Tidak ada tombol lompat. |
| 7. Tabrakan | **Main, ukur.** Kontak kendaraan biasa mengakhiri percobaan. Jarak, arah dan laju kendaraan menentukan hasilnya. **Baca.** Mobil lain mengerem sampai berhenti, hidungnya menukik. Senggolan dengan lawan mendorong keduanya menjauh dan masih bisa dipulihkan. | Gunakan tepi bodi untuk menentukan celah. Uji salip aman, sentuh lawan, tabrak dari belakang, berlawanan arah dan kendaraan diam. Hindari hasil tabrakan yang sama di semua sudut. |
| 8. Keluar jalan dan jatuh | **Main, ukur, baca.** Ada getaran di garis tepi. Pada rute pertama posisi pusat melampaui 3,95 m dari tengah memicu jatuh. Salah potong jalur dalam dibedakan dari terlalu cepat di luar. Kendali putus dan gerak awal dibawa ke lereng. Kecepatan rendah cenderung membuat tubuh meluncur. Saat cepat dan ada yang tersangkut, tubuh bisa berputar. | Peringatan saat ban menyentuh marka. Setelah melewati ambang yang setara, mobil meluncur, berputar atau terguling sesuai arah, kecepatan dan bentuk bahu jalan. Uji kedua sisi dan benturan kedua di lereng. |
| 9. Ragdoll | **Main.** Jatuh ke rumput, terbawa di depan mobil dan terlempar ke lereng menghasilkan gerak berbeda. **Baca.** Papan lepas. Tubuh meneruskan pose dan kecepatan awal. Sendi dibatasi, otot menegang sebelum benturan lalu mengendur. Lengan melindungi kepala. Bagian tubuh bergesekan dan menabrak tanah, kendaraan atau penghalang sampai diam. Kamera mengejar dan menjaga tubuh tetap terlihat. | Usulan utama memakai pengemudi bersabuk. Panggul tertahan, kepala dan anggota badan bereaksi pada tiap benturan. Bodi mobil bergerak bebas. Kamera mendekat dari luar agar respons tubuh terlihat. Ini berbeda dari jatuh bebas di d dan perlu persetujuan. |
| 10. Lawan, lalu lintas dan pengulangan | **Ukur, baca.** Lawan cepat di lurusan, sering terlambat mengerem dan mengambil sisi luar. Ia menghindar, menyesuaikan tempo dan lebih mudah setelah kekalahan berulang. Pertemuan lalu lintas diatur di bagian tertentu. Ada antrean, kendaraan lambat, perbaikan jalan dan batu. Percobaan awal lebih mudah. Salip rapat dan cepat bernilai lebih. Rangkaian dalam 4,5 detik memberi pengali hingga 3 kali. Drift dihitung terpisah berdasarkan laju, jarak dan ketajaman tikungan. Saat finis laju turun. Jatuh bisa dipersingkat dan susunan yang sama bisa diulang. | Satu lawan bernama, lalu lintas dua arah dan variasi bahaya yang bisa diulang. Beri hadiah untuk memilih celah dan keluar tikungan dengan baik. Pisahkan posisi finis dari skor. Uji rangkaian salip, pengulangan tanpa poin ganda dan usaha mengejar dari belakang. |

## Patokan angka yang bisa diuji ulang

Saya menjalankan simulasi bawaan rute pertama tanpa lawan, memakai langkah 1/120 detik. Titik awal diukur sepanjang lintasan referensi. Semua percobaan di bawah dimulai dari tengah, kecuali uji tepi. Kemudi netral kecuali bila disebutkan. Angka ditampilkan dengan pembulatan. Gunakan kemiringan dan kelengkungan setara pada bagian uji buatan sendiri.

| Kondisi dan masukan | Hasil di d |
|---|---|
| Meter 300 dan 360, mulai 72 km/jam, merunduk 1 detik | 82,64 dan 88,36 km/jam. Bagian kedua lebih curam. |
| Meter 300, mulai 72 km/jam, selama 1,5 detik | Merunduk 87,75 km/jam. Lepas 80,23. Ketuk 0,10 detik menghasilkan 79,07. Tahan menghasilkan 57,29. Semuanya 0 poin drift. |
| Meter 300, 72 km/jam, arah kanan penuh 0,25 detik lalu lepas | Posisi 0,52 m ke kanan pada detik 0,5 dan 1,06 m pada detik 1,5. Kecepatan menyamping turun dari 1,05 ke 0,23 m/detik di antara kedua sampel. |
| Meter 406, 79,2 km/jam, tikungan sempit | Merunduk keluar pada 0,85 detik. Lepas keluar pada 1,05. Belok penuh ke dalam tanpa slide keluar pada 1,07. Ketuk 0,10 detik keluar pada 1,45. Tahan 1,5 detik masih di aspal, 60,83 km/jam dan 0,57 m dari tengah. |
| Meter 300, 72 km/jam, ketuk 0,23 atau 0,25 detik | Kedalaman slide maksimum sekitar 48% dan 8% dalam satu detik. Sedikit melewati batas ketukan bisa menghasilkan slide lebih lemah. Pertahankan sebagai kasus uji. |
| Meter 300, posisi 3,94 lalu 3,96 m dari tengah | Posisi pertama bertahan 0,5 detik. Posisi kedua jatuh pada langkah pertama. |
| Kendaraan searah, laju pemain 93,6 km/jam, jarak melintang antarpusat di titik temu | 1,12 m tabrakan. 1,14 m memberi 560 poin. 2 m memberi 230. 2,46 m memberi 0. Kendaraan berlawanan pada 1,20 m memberi 540. Angka jarak ini khusus bentuk pemain di d. |

Sebagai pemeriksaan tambahan, pengendali otomatis bawaan menyelesaikan rute pertama dalam 45,20 detik dan kedua dalam 63,73 detik. Ini hanya membuktikan jalur simulasi sampai finis. Saya belum menguji kedua rute sampai finis dengan tangan, semua jenis rintangan, sentuhan HP, atau suara lewat pendengaran.

### Efek yang memperjelas fisika

Saat bermain, saya bisa melihat tikungan berikutnya meski pemain bergeser jauh dari tengah gambar. Saat jatuh, kamera masih bergerak setelah tubuh melambat. Pada rute pertama cahaya rendah memantul di aspal dan sisi jalan tampak kabur ketika melaju. Ini berguna sebagai patokan keterbacaan jalan saat mobil nanti menutup sebagian besar layar.

Aturan kamera memperhitungkan belokan hingga sekitar 1,5 detik ke depan. Sudut pandang melebar dari sekitar 62 ke 72 derajat ketika laju naik, lalu bertambah hingga 2 derajat saat slide. Saat jatuh kamera menyesuaikan jarak, arah dan lebar pandangan agar tubuh tidak keluar bingkai. Suara roda mengikuti laju dan batas cengkeraman. Nada mesin kendaraan lewat berubah, gesekan aspal dan tanah dibedakan. Angka kamera dan perilaku suara ini berasal dari pembacaan sumber.

### Jejak pemeriksaan di folder referensi

- `game.js` baris 22–46, 49–101, 104–165, 171–307 untuk gerak, skor, kontak, lawan dan kamera.
- `play.js` baris 38–55 dan 124–139 untuk masukan, bantuan awal, pengulangan dan peringatan. Di HP, sisi kiri dan kanan mengarahkan, tengah untuk slide dan mengangkat semua jari memicu posisi cepat.
- `motion.js` baris 21–83, `rocks.js` baris 1–48 dan `fall.js` baris 47–218 untuk berat, benda lepas dan jatuh.
- `sound.js` baris 178–184 untuk angin, roda, ban, kontak dan perubahan arah suara kendaraan. `run-coast.js` dan `run-canyon.js` mengatur perbedaan rute.

## Hasil Gass Nyalip

npm test memakai 120 langkah per detik, radius dan gradien pendekatan. Selisih dilaporkan apa adanya.

| Masukan | d | Gass Nyalip |
|---|---:|---:|
| Gas selama 1,5 detik dari 72 km/jam | 87,75 | 87,74 km/jam |
| Lepas | 80,23 | 80,23 km/jam |
| Ketuk | 79,07 | 78,92 km/jam |
| Tahan rem | 57,29 | 57,24 km/jam |
| Sisa geser | 1,06 | 1,059 m |
| Keluar dengan gas | 0,85 | 0,858 detik |
| Lepas di tikungan | 1,05 | 1,058 detik |
| Belok penuh | 1,07 | 1,075 detik |
| Ketuk di tikungan | 1,45 | 1,483 detik |
| Tahan di tikungan | 60,83 | 60,81 km/jam |

- 1–5 diuji di tests/drive.test.ts. Toleransi 0,6 km/jam pada lurusan dan 0,7 pada kelokan, 45 ms saat keluar. Bantuan awal 115 m. Batas keluar 3,95 m dari tengah dipertahankan dengan memperlebar aspal.
- 6–8 dan 10 di tests/race.test.ts dan tests/replay.test.ts. Kontak pada jarak melintang 1,8 m menyesuaikan bodi. Kerikil mengurangi kecepatan 2%, kerucut 2,2 m/detik. Batu ada di jalan, belum ada longsor. Lalu lintas berkecepatan tetap sebelum kecelakaan. Lawan mendapat bantuan di tepi jalan. Skor disesuaikan untuk lebar mobil. Waktu finis menentukan pemenang.
- 7–9 di tests/crash.test.ts. Kontak delapan sudut dengan bidang miring lokal. Panggul pengemudi tertahan sabuk. Sendi bereaksi pada percepatan dan putaran, lalu mereda. Tubuh tidak terlempar atau melindungi kepala seperti d. Belum ada tumbukan susulan dengan pohon atau pagar.
