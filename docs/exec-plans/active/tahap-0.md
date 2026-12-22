# Gass Nyalip — usulan tahap 0

22 Desember 2026 · Menunggu keputusan pemilik · Belum ada implementasi

Dasar usulan ini adalah brief pemilik, [konsep awal](../../../konsep-game-mobil.md), tiga percobaan dengan keyboard di Low Sun (Copy), pengukuran simulasi aslinya dan pemeriksaan portfolio. Semua angka hasil uji di bawah milik **d**. Belum ada hasil Gass Nyalip.

## Apa yang ingin dibuktikan

Orang yang baru pertama main bisa turun gunung, melihat celah di tikungan, menyalip satu lawan dan langsung ingin mencoba lagi. Momen terpenting terjadi ketika pemain sadar bahwa ia bisa masuk lebih cepat kalau berani mengerem sedikit lebih awal. Jalan polos dan mobil kotak harus sudah cukup untuk merasakan itu.

Di percobaan pertama saya terlambat menggeser papan dan keluar jalan pada detik 6,6. Saat mengulang, saya mengerem lebih dini, lolos, lalu menabrak mobil dari depan pada detik 13,8. Di percobaan ketiga saya lolos dari mobil itu. Satu drift memberi 205 poin. Saya keluar jalur di kelokan berikutnya pada detik 22,7. Saya tidak mencapai finis dengan keyboard.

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

## Keputusan pemain yang menunggu persetujuan

1. **Kontrol.** Saya menyarankan kiri, kanan, gas dan satu rem tangan seperti konsep awal. Mobil sudah melaju saat dibuka. Menahan gas mengorbankan sebagian kemampuan belok. Untuk HP saya usulkan ibu jari kiri mengarahkan, kanan memilih gas atau rem. Dibanding otomatis ngebut saat semua jari diangkat seperti di d, melepas layar memberi kesempatan menata arah.
2. **Batas gagal.** Usulan terdekat dengan d mempertahankan senggolan lawan yang bisa diselamatkan, sedangkan kontak dengan lalu lintas, batu besar dan keluar jauh dari aspal mengakhiri percobaan. Pilihan lebih ramah memberi kesempatan pulih saat menyerempet mobil biasa, dengan risiko salip mepet terasa kurang menegangkan.
3. **Ragdoll.** Saya menyarankan pengemudi tetap bersabuk. Mobil yang terpelanting menjadi pusat perhatian. Pilihan lain ialah pengemudi terlempar keluar seperti pemain yang lepas dari papan. Gerak tubuh lebih mudah terlihat, tetapi benturan terasa lebih keras.
4. **Tujuan.** Saya mengusulkan satu balapan sekitar 60–90 detik. Siapa yang finis lebih dulu menang. Skor drift dan salip mepet menjadi rekor terpisah. Pemain bisa kalah balapan tetapi ingin mengulang karena hampir memecahkan rekor.

## Urutan tahap 0 setelah disetujui

Semua bagian di bawah masih menunggu persetujuan. Saya mengerjakannya sendiri. Belum ada aplikasi, dependensi atau rangkaian tes di proyek ini. Perintah uji dan daftar paket akan ditetapkan setelah rancangan disetujui dan sebelum implementasi terkait.

| Urutan | Hasil yang bisa diperiksa | Pemeriksaan sebelum lanjut |
|---|---|---|
| 1. Acuan | Rekaman manuver d dan daftar sumber foto jalan gunung, kebun teh, sawah, pantai, langit dan permukaan. Pisahkan gambar penelitian dari aset yang boleh masuk game. | Catat pembuat, URL, lisensi, bukti izin, perubahan dan atribusi tiap aset. Sisihkan sumber yang izinnya tidak jelas. Jangan ambil bagian apa pun dari d. |
| 2. Kendali | Satu mobil kotak, jalan polos orisinal, kemudi HP dan keyboard. Mulai di punggung bukit, kamera rendah naik saat jalan tiba-tiba terbuka ke turunan. | Tulis tes yang gagal dulu untuk kelompok 1–5. Bandingkan perubahan laju, pergeseran, awal selip, kemampuan pulih dan titik keluar. Periksa tepat sebelum dan sesudah batas ketukan. |
| 3. Balapan | Tikungan awal terbantu, lalu lintas berjarak renggang, satu lawan, kesempatan salip di jalur dalam, kelokan tajam, lurusan pemulihan dan finis. | Uji kelompok 6, 7 dan 10. Bandingkan kontak kiri dan kanan, skor dari kedua arah, papan skor, finis serta ulang satu sentuhan. Pastikan drift di lurusan tidak menguntungkan. |
| 4. Benturan | Gerak lepas saat gagal, suspensi, pengemudi bersendi, kamera dan suara mengikuti tiap kejadian. | Uji kelompok 8–9 dan kontak ulang. Periksa arah gerak sebelum dan sesudah benturan, lama melayang, jumlah putaran, bagian yang membentur lebih dulu dan waktu sampai diam. Ulang dengan sudut berbeda. |
| 5. Bukti dan uji awam | Versi lokal yang bisa dimainkan, rekaman dua game berdampingan dan lembar pengamatan untuk pemilik. | Uji 360, 768 dan 1440 px, sentuh dan keyboard, lalu perangkat asli. Ukur muatan awal dan kelancaran. Catat hasil tiap butir sebagai sama, berbeda, padanan disetujui atau belum diuji. Tunggu penilaian pemilik. |

### Batas teknis dan uji untuk online

Pakai pola Next.js dan dunia Three.js yang terpisah seperti di portfolio. Saya memeriksa `package.json` portfolio (Next.js 16.4.6 dan Three.js 0.186.1), `src/three/experience.ts` dan daftar asal aset di `public/world/manifest.json`. Versi itu milik portfolio. Belum ada versi terpasang di Gass Nyalip.

Simulasi mengolah masukan pada waktu tetap, terpisah dari gambar dan suara. Simpan versi aturan, lintasan, keadaan awal, benih lalu lintas serta masukan tiap pemain. Ulangi satu rekaman pada laju gambar berbeda dan bandingkan posisi, tabrakan, skor dan waktu finis. Jalankan juga dua sampai empat aliran masukan lokal. Jika ada selisih, cari penyebabnya sebelum mengandalkan rekaman untuk bayangan teman. Hasil ini belum membuktikan jaringan langsung.

Rute dan bentuk mobil dibuat sendiri. Tahap 0 hanya memakai bentuk sederhana. Tahap 1 mematangkan satu mobil dan satu jalan, lalu perlu penjadwalan model lain sampai hatchback, pikap dan angkot selesai. Tahap 2 untuk bayangan teman lewat tautan dan tahap 3 untuk balapan langsung 2–4 pemain. Setiap tahap perlu persetujuan baru. Pemasangan paket, biaya, commit, push dan deploy masing-masing perlu izin tersendiri.

### Perbandingan kualitas yang wajib ditunjukkan

| Aspek | Adegan dan pertanyaan penilaian |
|---|---|
| Gerakan | Saat membalik kemudi, apakah roda, bodi dan kepala bereaksi berurutan dengan bobot yang meyakinkan? |
| Shader | Saat bergerak dari bayangan ke cahaya rendah, apakah pantulan, silau dan tekstur tetap stabil? |
| Grafik | Apakah tepi jalan, celah dan lawan terbaca sejak jauh meski latar terang? |
| Ragdoll | Apakah dua benturan berbeda menghasilkan gerak yang sesuai, tanpa tubuh menembus kabin atau tanah? |
| Kamera | Apakah arah keluar tikungan terlihat sebelum pemain membelok? Apakah benturan masih terbaca saat mobil masuk lereng? |
| Suara | Apakah pemain bisa mendengar ban mulai menyerah, kendaraan lewat dari arah yang tepat dan tiap benturan susulan? |
| Rasa main | Apakah risiko bisa diperkirakan, kesalahan bisa dipahami dan percobaan berikutnya bisa dimulai seketika? |

Bandingkan rekaman dengan laju masuk, kemiringan, radius tikungan dan jarak bebas yang setara. Sinkronkan saat kemudi atau rem mulai ditekan dan saat kontak pertama. Tampilkan selisih angka mentah. Perbedaan yang belum disetujui tetap tercatat. Grafik dan shader akhir dinilai pada tahap 1, bersama kelancaran di HP kelas menengah. Target muatan awal di bawah 20 MB.

### Lembar uji lima orang

Pemilik memberikan tautan kepada setiap peserta secara terpisah. Katakan “Coba mainkan ini. Berhenti kapan saja.” Jangan memberi petunjuk kontrol atau menyarankan mengulang. Setelah mereka berhenti, tanyakan “Tadi apa yang membuat kamu ingin lanjut atau berhenti?” Catat tindakan yang terlihat sebelum menanyakan pendapat.

| Peserta | Perangkat | Aksi pertama dan kebingungan | Hasil percobaan pertama | Memulai lagi sendiri? | Komentar |
|---|---|---|---|---|---|
| 1 | | | | | |
| 2 | | | | | |
| 3 | | | | | |
| 4 | | | | | |
| 5 | | | | | |

Ulang otomatis tidak dihitung. Tahap 0 baru lolos setelah pemilik menyatakan fisika cocok per butir atau menyetujui padanannya, dan kelima orang mengulang tanpa diminta. Persetujuan untuk melanjutkan ke tahap 1 tetap terpisah.

**Langkah berikutnya** adalah keputusan pemilik atas empat usulan di atas. Belum ada izin membangun.
