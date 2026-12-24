# Rencana rombak Gass Nyalip

Disetujui pemilik pada 2026-12-24 ("Setuju, mulai"). Berkas ini satu-satunya catatan kemajuan.
BASE: `84a8ae1` (cabang `rewrite`, pohon bersih). Pelaksana: inline, tanpa subagen; hampir semua tahap menyentuh berkas yang sama.
Izin unduh diberikan pada 2026-12-24 ("Boleh, unduh semua"): MPFB 2.0.18, paket CC0 MakeHuman, 26 rekaman CC0 Freesound. Semuanya sudah selesai.
Belum diizinkan: commit, push, deploy, memasang alat, unduhan lain, menghapus tiga berkas uji yang tidak dipakai.

## Tujuan (dari permintaan pemilik)

1. Tidak ada detail yang berubah, hilang atau muncul tiba-tiba, termasuk bayangan.
2. Memori stabil; ponsel tidak tersendat dan tidak berkedip.
3. Mobil pemain dan Supri dibuat ulang dari nol: mobil umum Indonesia.
4. Mengemudi ringan seperti GTA; Supri bisa ditabrak.
5. Dua pengemudi baru yang tampak seperti orang Indonesia sungguhan.
6. Tabrakan dan ragdoll lentur seperti Low Sun, disesuaikan untuk mobil.
7. Matahari, cahaya dan kompas sesuai arah sebenarnya (laut = selatan).
8. Riset dan rencana ditinjau pemilik lebih dulu (selesai).
9. Semua suara diganti dengan suara mobil.

## Patokan sebelum perubahan (84a8ae1)

| Hal | Nilai |
| --- | --- |
| Tes engine | 16 lulus |
| Memori renderer | puncak 956 MB di detik 7, lalu 270 sampai 290 MB |
| VRAM | sekitar 1.575 sampai 1.700 MiB, sama untuk ukuran ponsel |
| Segitiga per gambar | 3,7 sampai 5,6 juta; lompatan 230 ribu antar gambar |
| GPU 1920x1080 (RTX 3050) | 11,7 sampai 16,4 ms |
| Menabrak Supri, 36 percobaan | kontak 11, Supri celaka 0, laju berubah paling banyak 8 m/s tanpa kerusakan |
| Keluar aspal 20 cm | permainan langsung berakhir |

## Tahap

| No | Tahap | Status |
| --- | --- | --- |
| 1 | Tes pengaman dan patokan | DONE |
| 2 | Fisika mobil baru | DONE |
| 3 | Supri bisa ditabrak | DONE |
| 4 | Memori, detail, ponsel | DONE di komputer; ponsel sungguhan NOT_VERIFIED |
| 5 | Matahari dan kompas | DONE |
| 6 | Dua mobil baru | DONE |
| 7 | Dua pengemudi baru | DONE |
| 8 | Kerusakan dan ragdoll | DONE |
| 9 | Suara | DONE |
| 10 | Uji akhir | DONE |

## Pemeriksaan awal

- T2 menghasilkan `Badan` (laju, arah, gelincir, rpm, gigi) -> dipakai T3 (tabrakan), T8 (rangka jatuh), T9 (suara mesin).
- T6 menghasilkan ukuran mobil dan titik sendi -> dipakai T3 (kotak tabrakan), T7 (posisi duduk), T8 (bagian lepas).
- Ruling: tes `the_car_moves_exactly_as_recorded_under_the_same_inputs` dihapus bersama fisika lama - tujuan 4 meminta cara mengemudi yang lain - bila salah, rekaman lama masih ada di git.
- Ruling: keluar aspal tidak lagi mengakhiri permainan; yang mengakhiri adalah jatuh dari tebing atau benturan keras - tujuan 4 dan 6 - bila salah, satu ambang di `game.rs` mengembalikannya.

### Gerbang pembuatan ulang fisika

- Boundary PASS: `game.rs` (gerak, tabrakan, Supri, autopilot), `chassis.rs` (pose), input di `jalan.rs`. Dunia, lalu lintas, batu, skor dan kamera tetap.
- Contract PASS: `Ride::{step, view, start, reset, mate_gap}`, acara, skor, waktu, `window.GAME`.
- Baseline PASS: tabel di atas dan 16 tes.
- Risk PASS: 154 pemakaian di 21 berkas sudah didaftar.
- Safety PASS: tes balapan sampai garis akhir, lalu lintas, batu, kerucut, kamera tetap dijalankan.
- Scope PASS: pemilik menyetujui penulisan ulang.

## Catatan tahap

### Tahap 1 sampai 3 (selesai, belum di-commit)

- Modul baru: `kendali.rs` (ban, mesin, gigi, rem, rem tangan), `tumbuk.rs` (kotak yang saling dorong), `tepi.rs` (pohon, tiang, pagar, tebing), `pengemudi.rs` (garis balap dan pengemudi otomatis), `saingan.rs` (Supri). `game.rs` turun dari 2.574 menjadi 1.976 baris (`wc -l`, akhir tahap 10).
- Angka mobil: 0 sampai 100 km/jam 7,3 detik, puncak 162 km/jam, 100 ke 0 dalam 34 m, belok 6 m/s2 dalam 0,08 sampai 0,17 detik, mengerem sambil berbelok bergeser 5,5 m.
- Supri: 240 dari 240 balapan sampai garis (24 di tes tetap), di 24 balapan terakhir ia terlambat 0 sampai 4,2 detik dari targetnya. Ditabrak dengan selisih 6 m/s penyok dan jalan terus, dengan selisih 30 m/s celaka.
- Dicoba di Chrome (halaman produksi) dengan tombol: gas, rem, belok, rem tangan, ulang; mundur (s 159,8 ke 152,6 m, sampai 18 km/jam); menabrak Supri dari belakang pada 107 km/jam (kedua mobil penyok dan jalan terus). Tanpa pesan galat.
- Ruling: benturan yang mengubah laju lebih dari 9 m/s mengakhiri balapan (`HANCUR`), di bawah itu penyok - tujuan 4 dan 6 - bila salah, ubah satu angka.
- Ruling: di ponsel gas jalan sendiri, jempol kiri belok, jempol kanan rem dan rem tangan - layar sentuh tidak punya pedal bertingkat - bila salah, ubah `PEDAL_JARI` dan `input()`.
- `tests/fixtures/ride-of-d.json`, `tests/fixtures/reference-road.json` dan `engine/src/tes/json.rs` tidak dipakai lagi. Belum dihapus; menunggu izin pemilik.

### Tahap 4 (belum di-commit)

- Detail: pergantian bentuk sekarang memudar bertahap menurut jarak kamera, bukan mendadak. Tes `nothing_changes_its_detail_or_goes_away_at_a_stroke` menahan perubahan per 2/3 m di bawah 0,2 untuk ketiga mutu. Belum ada ukuran dari gambar layar yang membuktikan lompatan hilang; ukuran `loncat.mjs` terlalu dipengaruhi gerak biasa.
- Memori renderer: puncak 956 menjadi 629 MB, saat main 270-290 menjadi 338 MB. Pembangun dunia 578 menjadi 190 MB (`Store::berpeti`).
- VRAM 1.575-1.700 menjadi 1.077 MiB (laptop), 920 MiB (ponsel, sebelum peta bayangan dikecilkan 72 MB lagi); 295 MiB di antaranya milik Chrome sendiri.
- GPU 1920x1080, RTX 3050, tiga tempat: 17,4 ms (patokan di tempat yang sama 16,3).
- Ruling: dunia tetap dibangun di perangkat, bukan dikirim sebagai berkas - hasilnya 110-120 MB terkompresi, membangunnya 4,5 detik - bila salah, `pekerja.rs` bisa menulis berkas.
- Ruling: gambar dipadatkan sendiri di kartu grafis (BC7, `shader/kemas.wgsl`), tanpa memasang alat - PSNR gambar layar 40,6 sampai 44,7 dB terhadap `?bc=0`.
- Ruling: tiga mutu `PENUH`, `RINGAN`, `PONSEL` (`mutu.rs`); ponsel memakai gambar setengah ukuran, karena tidak semua ponsel punya BC7.
- Intel UHD (setara ponsel lemah), 1216x684: 150 ms per gambar. Dua mobil lama saja 56 ms (691 ribu segitiga). Angka terakhir ada di tahap 10.

### Tahap 5 (belum di-commit)

- `surya.rs`: arah di peta, posisi matahari dunia ini, dan rumus posisi matahari sebenarnya. Tes: cahaya di 247,2 derajat setinggi 6,8; matahari sebenarnya di -8,27/111,86 pada 23 Desember 17.17 WIB di 247,2 setinggi 6,7; matahari di gambar langit 246,3 setinggi 6,8; kiri jalan rata-rata 178 derajat (selatan).
- Ruling: jam di halaman menjadi 17.17 WIB - pada 17.10 matahari sebenarnya 1,5 derajat lebih tinggi daripada di gambar langit - bila salah, satu teks dan satu konstanta.
- Kompas di layar: pita 200 derajat dengan delapan arah, angka derajat dan titik matahari; dilihat di 1440, 768 dan 360 px.

### Tahap 6 (belum di-commit)

```text
Three.js selection
Target: photoreal (assumed: tujuan 3 meminta mobil Indonesia yang umum dan nyata)
Renderer: other (WebGPU sendiri; model dibuat di Blender 5.3 lewat skrip)
Stage: dua mobil
Selected: tidak ada metode Three.js yang dipakai; semuanya untuk Three.js, sedangkan mesin ini tidak memakainya
Not needed: threejs-model-procedural-3d-cars, threejs-3d-generator - bentuk dibuat dari ukuran mobil sebenarnya di scripts/mobil
```

- `scripts/mobil`: MPV pemain (4,40 x 1,73 x 1,67 m, sumbu roda 2,75) dan hatchback Supri (3,80 x 1,68 x 1,49 m, sumbu roda 2,405), tanpa nama atau lambang merek. 16 bagian yang bisa bergerak sendiri. `kemas.py` menulis `public/drive/mobil.bin` (3,37 MB, 1,99 MB terkompresi gzip); dijalankan dua kali hasilnya sama persis.
- Mesin: `mobil.rs` (ukuran, dibaca fisika, bayangan bawah mobil, roda, suara sambungan jalan), `shader/mobil.wgsl` (cat, kaca, lampu, pelat). Mobil lama dibuang dari `build/hero.rs` dan `shader/hero.wgsl`; keduanya tinggal berisi orang, sampai tahap 7.
- Segitiga: 72 ribu (MPV) dan 63 ribu (hatchback), versi ringan 22 ribu dan 20 ribu. Mobil lama 691 ribu berdua.
- Kamera kejar dinaikkan 35 cm dan dimundurkan 55 cm, karena atap MPV menutupi jalan.
- Tes: 30 lolos, 0 gagal, 3 dilewati; 240 dari 240 balapan sampai garis; `the_two_cars_are_as_big_as_the_ride_believes` membandingkan berkas dengan ukuran di `mobil.rs`.
- Chrome: mundur, mengejar dan menabrak Supri pada 103 km/jam (penyok 1, keduanya jalan terus), tanpa pesan galat.
- GPU: RTX 3050 1920x1080 di tiga tempat 15,3 ms (sebelumnya 17,4). Intel UHD: `ringan` 1216x684 98 ms (sebelumnya 150), `ponsel` 608x342 37 ms (sebelumnya 58,5). Dari 37 ms itu mobil dan orang sekitar 6 ms; orangnya masih model lama yang berat.
- Ruling: berkas model boleh dikirim (tes halaman dulu melarang semua kecuali `sky.bin`) - pemilik menyetujui model dari Blender - bila salah, bentuknya harus ditulis ulang sebagai kode.
- Ruling: tahap 8 bagian mobil dikerjakan sebelum tahap 7 - memasang MPFB menunggu izin - bila salah, tidak ada yang hilang.

### Tahap 8 (belum di-commit)

- `rusak.rs`: bodi sebagai jaring 7 x 13 x 5 titik yang terdorong di tempat yang terpukul. Kap, pintu, bagasi, bumper, spion dan roda bisa longgar (berayun di engselnya) lalu lepas sebagai benda sendiri. Delapan kaca: kaca samping pecah berhamburan, kaca depan retak seperti jaring.
- `tubuh.rs`: tubuh pengemudi 18 titik dengan otot per sendi (diturunkan dari `fall.js` Low Sun), ditambah hal khusus mobil: kursi, sabuk pinggang dan dada dengan batas gaya, setir, dasbor, pintu, atap, dan tangan yang bisa terlepas dari setir. Dipakai pemain dan Supri.
- `tumble.rs`: roda berpegas; tiang, mobil lain dan pagar menekan bodi dengan gaya yang naik menurut dalamnya penyok, jadi mobil tidak berhenti seketika.
- Kamera memutari bangkai mobil lewat sisi jalan sampai moncong dan pengemudinya terlihat. Uap radiator dan pecahan kaca ikut keluar.
- Model mobil mendapat balok bumper, radiator, mesin dan aki. `mobil.bin` 3.485.880 byte.
- Alat uji `?step=1`: `window.CELAKA = ["tiang" | "guling", x, "" | "supri"]`.
- Angka tiang di bahu jalan (tes `celaka.rs`): 36 km/jam penyok 0,23 m, 58 km/jam 0,44 m dan berhenti sekitar 0,4 dtk, 86 km/jam 0,78 m, 122 km/jam 0,85 m; kepala maju paling jauh 0,56 m.
- Pemeriksaan: tes mesin 38 lulus, 3 sengaja dilewati, 240 dari 240 balapan sampai garis akhir; tes halaman 3 dari 3; eslint dan tsc bersih. Chrome: menabrak Supri dengan tombol pada sekitar 104 km/jam, keduanya penyok dan jalan terus.
- Biaya GPU RTX 3050 1920x1080, mobil dari dekat: utuh sekitar 11,1 sampai 11,9 ms, hancur sekitar 13,2 sampai 13,8 ms.
- Ruling: tiang diam memakai remuk bertahap, sedangkan mobil lawan mobil tetap satu dorongan lalu penyok sedalam kecepatannya - kedua mobil harus sepakat soal arah dan kecepatan sesudahnya - biayanya kalau keliru: tabrakan antarmobil terasa sedikit lebih mendadak daripada menabrak tiang.
- Ruling: pengemudi tetap terikat sabuk di dalam mobil - usulan bawaan dalam rencana yang disetujui - biayanya kalau keliru: perlu gerak terlempar keluar.
- Belum diperiksa: ponsel sungguhan. Bentuk orang lama belum pas dengan tubuh baru (leher bisa memanjang saat kepala terlempar ke samping); selesai bersama tahap 7.

### Tahap 7 (belum di-commit)

- `scripts/orang`: dua pengemudi dari MPFB 2.0.18 dan aset CC0 MakeHuman, dibentuk dan diwarnai sendiri: pemain berkaus, Supri berkumis dan berbatik kawung. Kulit, baju dan batik dilukis oleh `warna.py`. `kemas.py` menulis `orang.bin` (1,72 MB) dan empat `orang_*.webp`.
- `orang.rs` dan `shader/orang.wgsl`: tulang mengikuti 18 titik `tubuh.rs`; tangan memegang setir, mata menutup saat pingsan. Bentuk utuh dipakai dari dekat, bentuk sederhana untuk jauh dan ponsel. `build/hero.rs`, `build/net.rs` dan `shader/hero.wgsl` dibuang.
- Tes `tes/orang.rs` (4): tubuh pas di mobilnya, tangan di setir, dan tidak ada tulang yang melompat saat tabrakan dimulai.
- Dilihat di Chrome: wajah, sisi, belakang, dan tabrakan tiang 24 m/dtk dari dalam kabin.
- Ruling: siku dibetulkan dengan faktor yang sama dengan peralihan ke pose tabrakan - tes menemukan lompatan 38 mm - bila salah, siku sedikit menembus pintu pada awal tabrakan.
- Belum rapi: mulut sedikit terbuka. Ujung atas sabuk yang meruncing dibetulkan di tahap 10.

### Tahap 9 (belum di-commit)

- `scripts/suara/olah.py` membuat 43 berkas suara (1,3 MB) dari 19 rekaman CC0 Freesound dan hitungan. 50 rekaman lama Low Sun dibuang dari `public/drive`.
- `engine/src/suara`: `mesin.rs` (tujuh rekaman mesin yang dicampur menurut putaran, gas dan pindah gigi), `telinga.rs` (ban, benturan, seretan; tanpa peramban, jadi bisa dites), `lalu.rs` (empat kendaraan terdekat dengan Doppler), `alam.rs` (JLS), `mod.rs` (campuran, angin, laut, klakson). Mobil Supri berbunyi dari tempatnya.
- Tes `tes/suara.rs` (6): semua berkas ada dan terpakai, campuran mesin tidak berlubang, ban hanya mendecit saat selip, tabrakan berupa beberapa benturan dan bukan rentetan.
- Direkam dari game di Chrome dan diukur: gas penuh sekitar -16 LUFS, lepas gas -18, diam -28, tabrakan 6 sampai 7 dB di atas suara menyetir, puncak -2,6 dBFS.
- Ruling: suara diam sampai rekaman selesai dimuat, tanpa suara pengganti buatan - kedua suara tidak pernah sama, jadi pergantiannya terdengar - bila salah, detik pertama hening pada sambungan lambat.
- Belum diperiksa: telinga manusia. Penilaian di atas dari angka dan spektrum.

### Tahap 10 (belum di-commit)

Yang ditemukan dan dibetulkan saat uji akhir:

- Pemain menembus bangkai mobil Supri. Sekarang bangkai dan mobil saling mendorong (`game.rs` `bangkai`, `terpukul`; `tumble.rs` `terpukul`). Tes `a_wreck_stops_whoever_runs_into_it` ditulis sesudah perbaikan, jadi tidak pernah dilihat gagal pada kode lama.
- Mode ponsel terlalu lambat. Ditambah saklar `HEMAT` di `common.wgsl` dan jarak bentuk halus yang lebih pendek untuk ponsel (`mutu.rs`).
- Perubahan jarak itu membuat tanaman singkong berganti bentuk di bawah 5 m; tes `nothing_changes_its_detail_or_goes_away_at_a_stroke` gagal (0,22, batas 0,2). Diperbaiki dengan `TERDEKAT` 7 m di `see.rs`. Batas tes tidak dilonggarkan.
- Di ponsel, jempol yang masih menyetir memotong adegan tabrakan sesudah 0,35 detik. Sekarang ketukan baru dihitung sesudah 1,5 detik (`TONTON` di `jalan.rs`). Dicoba dengan sentuhan tiruan: ketukan di 0,6 detik tidak memotong, ketukan di 1,9 detik memulai lagi. Belum ada tes otomatisnya.
- Tulisan tombol "rem tangan" keluar dari lingkarannya; sekarang dua baris. Dilihat di 390x844 dan 844x390.
- Sisa kode skateboard yang nilainya selalu nol dibuang (kamera, `Life.yaw`, `Opening.back`, parameter `remuk` dan `strike`, tiga nilai `Lewat`).

Hasil ukur:

| Hal | Sebelum | Sesudah |
| --- | --- | --- |
| GPU RTX 3050, 1920x1080 | 16,3 ms (84a8ae1, 3 tempat) | 14,8 ms (8 tempat, 10,9 sampai 16,4) |
| GPU Intel UHD, mutu ponsel, 608x342 | 58,5 ms (tahap 4; mutu ponsel belum ada di 84a8ae1) | 28,2 ms (3 tempat, 26,9 sampai 30,6), sekitar 35 gambar per detik |
| VRAM, ukuran laptop / ponsel | 1.575 sampai 1.700 MiB, sama | 867 sampai 871 / 668 MiB |
| Proses GPU | sekitar 2.335 MB | 1.703 / 1.435 MB |
| Memori renderer saat memuat | puncak 956 MB | puncak 653 / 705 MB |
| Memori renderer saat main | 270 sampai 290 MB | 247 sampai 260 / 256 sampai 285 MB |

Tempat ukur GPU tidak sama di semua baris, jadi selisihnya perkiraan. Memori diukur sebelum perbaikan `TERDEKAT` dan `TONTON`, yang tidak menambah data.

Pemeriksaan terakhir: tes mesin 52 lulus, 0 gagal, 3 sengaja dilewati; 240 dari 240 balapan Supri sampai garis tanpa penyok (sebelum `TONTON`, yang hanya mengubah halaman); tes halaman 3 dari 3; `tsc`, `eslint`, `cargo check` wasm dan `npm run engine -- --check` bersih. Build tes mesin memberi 6 peringatan fungsi atau nilai yang hanya dipakai versi wasm.

Tinjauan: `git diff 84a8ae1` dibaca bersama berkas baru yang belum dilacak. Skrip Python di `scripts/` dibaca sebagian dan dicari sisa debug serta alamat pribadinya. Ditinjau oleh pembuatnya sendiri, jadi tidak independen.

| Tujuan | Tempat | Bukti |
| --- | --- | --- |
| 1 Detail tetap | `see.rs` `versi`, `TERDEKAT`; `world.wgsl` | `nothing_changes_its_detail_or_goes_away_at_a_stroke`; tampilan di layar NOT_VERIFIED oleh ukuran |
| 2 Memori, ponsel | `mutu.rs`, `kemas.wgsl`, `gpu.rs`, `build/kit.rs` | tabel di atas, `a_phone_and_a_weak_laptop_are_told_from_a_strong_one`; ponsel sungguhan dan kedipan NOT_VERIFIED |
| 3 Dua mobil | `mobil.rs`, `mobil.wgsl`, `scripts/mobil` | `the_two_cars_are_as_big_as_the_ride_believes`, gambar layar |
| 4 Mengemudi | `kendali.rs`, `game.rs` | lima tes di `kemudi.rs`; rasa "seperti GTA 6" NOT_VERIFIED |
| 4 Menabrak Supri | `saingan.rs`, `tumbuk.rs` | `supri_can_be_bumped_and_both_drive_on`, `supri_can_be_crashed`, `a_wreck_stops_whoever_runs_into_it` |
| 5 Pengemudi | `orang.rs`, `orang.wgsl`, `scripts/orang` | empat tes di `tes/orang.rs`, gambar layar |
| 6 Tabrakan | `tumble.rs`, `tubuh.rs`, `rusak.rs` | sembilan tes di `celaka.rs`, gambar layar |
| 7 Matahari, kompas | `surya.rs`, `light.rs`, `game.tsx` | tiga tes di `tes/surya.rs` |
| 8 Riset dan rencana | berkas ini | disetujui pemilik |
| 9 Suara | `engine/src/suara`, `scripts/suara` | enam tes di `tes/suara.rs`; telinga manusia NOT_VERIFIED |

Terlihat tetapi tidak dikerjakan:

- 15 berkas di `credits.json` belum jelas asalnya (`sky.bin`, `sky.jpg`, `ta_*.webp`, `tn_*.jpg`, `waves.png`), dan Low Sun tidak punya berkas lisensi. Perlu dibereskan sebelum game diterbitkan.
- Clippy bawaan memberi 29 galat dan 232 peringatan; clippy bukan bagian dari pemeriksaan proyek ini.

## Tampilan dan suara baru (24 Desember 2026, belum di-commit)

Diminta pemilik: selama balapan tidak ada latar di belakang angka dan tombol, preload memakai gambar HD dari game sendiri, lalu suara dikerjakan ulang. Huruf Plus Jakarta Sans, putih dan satu merah. Grafik dunia dan cara main tidak diubah.

Tampilan:

- Preload: tiga gambar yang digambar oleh game ini sendiri (`public/muat`, 2560x1440, 1440x810 dan 1080x1920, AVIF), berganti tiap tujuh detik. Balok putih (pemain) menyalip balok merah (Supri) sesuai kemajuan sebenarnya (`web.rs`, `Muat::sampai`). Balapan mulai dari tombol Gas, Enter, tombol kemudi, atau tombol gamepad. Demo otomatis di belakang petunjuk tidak ada lagi.
- Layar balap: posisi, jarak ke Supri, laju, arah angin (`papan.rs`), tulisan putih bertepi gelap langsung di atas gambar. Peta kecil (`peta.rs`), kompas pita, jam dan angka poin tetap dihapus dari layar; poin muncul sebentar setelah menyalip dan ada di layar hasil.
- Putaran mesin adalah garis putih di bawah angka laju. Warna indikator mengikuti mobilnya: pemain putih, Supri merah (`--aku`, `--supri` di `globals.css`).
- Jeda, hasil, kartu klip dan pedal juga tanpa kotak latar. Saat jeda, ukuran jendela yang berubah sekarang menggambar ulang.

Suara:

- `scripts/suara/olah.py` sekarang membuat 57 berkas. Mesin dipotong per siklus kerja dari dua rekaman CC0 (gas penuh di atas dyno, dan gas yang dilepas), disamakan putarannya, lalu disusun menjadi putaran tanpa sambungan.
- `mesin.rs`: 11 rekaman per mobil, dicampur menurut putaran dan menurut gas, semuanya berputar serempak. Mobil Supri memakai enam rekaman bergas sendiri. Tanpa distorsi buatan seperti sebelumnya. Pindah gigi memutus gas dan berbunyi pelan.
- Rekaman asli menggantikan bunyi buatan: ombak, tonggeret, motor, klakson telolet untuk truk. Bunyi obrolan warung, burung dan kerikil pantai yang dibuat dengan osilator dihapus.
- `telinga.rs`: sambungan jalan berbunyi sampai garis akhir (dulu tabel Low Sun yang berhenti di sekitar 1,1 km).
- Tes `tes/suara.rs` (8), dua di antaranya baru: rekaman mesin berputar serempak, sambungan jalan ada sampai akhir.

NEXT ACTION: pemilik mendengarkan suaranya dan mencoba di ponsel sungguhan (merek dan peramban yang berkedip belum diketahui), lalu memutuskan commit dan penghapusan tiga berkas uji.
