# Referensi visual dunia Gass Nyalip

Enam bahan fotografis dari sumber berlisensi terbuka. Empat foto lanskap Indonesia dipakai untuk mempelajari bentuk lingkungan, warna, jarak, dan pola material. Dua aset CC0 menjadi file tekstur game di `public/world/`.

## Lanskap (studi visual)

Semua gambar studi di bawah merupakan foto yang diunduh dari Wikimedia Commons, diperkecil ke lebar 1.280 px dengan rasio asli dipertahankan (FFmpeg Lanczos, JPEG q:v 4). Lisensi dan atribusi masing-masing tetap berlaku. Foto ini tidak berada di direktori publik game.

### 1. Jalan pegunungan — Kelok 9, Sumatra Barat

![Kelok 9](jalan-pegunungan.jpg)

- Judul: *Kelok 9 payakumbuh.jpg*. Fotografer: Jnsenaleo (27 Oktober 2019).
- Lisensi: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- [Halaman sumber](https://commons.wikimedia.org/wiki/File:Kelok_9_payakumbuh.jpg) · [JPG asli](https://upload.wikimedia.org/wikipedia/commons/7/7a/Kelok_9_payakumbuh.jpg).
- Foto memperlihatkan lembah hijau, tikungan berlapis, tebing potongan batu, dan detail pembatas jalan. Huruf "KELOK 9" sudah terdapat pada foto sumber. Gunakan karakter geometri tikungan, skala tebing dan vegetasi sebagai panduan.

### 2. Kebun teh — Puncak, Bogor, Jawa Barat

![Kebun teh Puncak](kebun-teh.jpg)

- Judul: *Tea garden at Puncak Bogor.jpg*. Fotografer: Baqotun0023 (2 Februari 2025).
- Lisensi: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- [Halaman sumber](https://commons.wikimedia.org/wiki/File:Tea_garden_at_Puncak_Bogor.jpg) · [JPG asli](https://upload.wikimedia.org/wikipedia/commons/2/2b/Tea_garden_at_Puncak_Bogor.jpg).
- Barisan semak hijau pendek mengikuti kontur lereng, dengan jarak berupa celah gelap. Pohon tinggi tersebar di sela kebun.

### 3. Sawah — Bali

![Sawah Bali](sawah.jpg)

- Judul: *Rice harvest in Bali.jpg*. Fotografer: Shura (7 Juni 2010).
- Lisensi: [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/).
- [Halaman sumber](https://commons.wikimedia.org/wiki/File:Rice_harvest_in_Bali.jpg) · [JPG asli](https://upload.wikimedia.org/wikipedia/commons/9/94/Rice_harvest_in_Bali.jpg).
- Pertumbuhan padi yang matang berwarna hijau-kuning dan emas, sementara vegetasi batas sawah lebih tinggi dan gelap. Siluet kelapa membentuk garis horizon.

### 4. Pantai — Pandawa, Bali

![Pantai Pandawa](pantai.jpg)

- Judul: *Pantai Pandawa, Bali.jpg*. Fotografer: 22Kartika (31 Oktober 2013).
- Lisensi: [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/).
- [Halaman sumber](https://commons.wikimedia.org/wiki/File:Pantai_Pandawa,_Bali.jpg) · [JPG asli](https://upload.wikimedia.org/wikipedia/commons/5/57/Pantai_Pandawa,_Bali.jpg).
- Peralihan warna pasir terang, buih ombak, air biru kehijauan dekat pesisir, dan biru tua menuju horizon menjadi acuan warna serta kedalaman pantai.

## Aset game (CC0)

### 5. Langit senja — Grasslands Sunset

![Panorama langit](../../public/world/sky.jpg)

- Fotografer: Dimitrios Savva. Pemrosesan sumber: Jarod Guest.
- Lisensi: [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
- [Halaman aset](https://polyhaven.com/a/grasslands_sunset) · [JPG tonemapped sumber](https://dl.polyhaven.org/file/ph-assets/HDRIs/extra/Tonemapped%20JPG/grasslands_sunset.jpg).
- `public/world/sky.jpg` (4096 × 2048, 1.601.525 byte). JPG tonemapped resmi diperkecil dengan FFmpeg Lanczos (JPEG q:v 4). Tidak dipotong atau diberi perubahan warna kreatif.
- Panorama equirectangular 2:1; langit biru pastel dengan awan bertekstur alami, semburat jingga pucat dan matahari kuning rendah. Di bawah horizon terdapat padang rumput, sehingga geometri lanskap menutupi bagian tersebut dari kamera.
- Pusat matahari diperkirakan pada piksel (2454, 987), sehingga u ≈ 0,599 dan v ≈ 0,482 bila titik awal atas, atau v ≈ 0,518 bila titik awal bawah. Horizon sekitar v = 0,5. Atur rotasi langit dan arah cahaya sesuai orientasi dunia.
- JPG berwarna sRGB digunakan sebagai latar langit. Gunakan pencahayaan dinamis terpisah.

### 6. Aspal — Asphalt 01

![Aspal](../../public/world/asphalt.jpg)

- Fotografer: Charlotte Baglioni. Pemrosesan sumber: Dario Barresi.
- Lisensi: [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).
- [Halaman aset](https://polyhaven.com/a/asphalt_01) · [JPG diffuse 1K](https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/asphalt_01/asphalt_01_diff_1k.jpg).
- `public/world/asphalt.jpg` (1024 × 1024, 739.513 byte). Tidak dimodifikasi, cocok dengan MD5 API Poly Haven `43c88946c38109d77a24456686a376f9`.
- Permukaan cokelat keabu-abuan dengan agregat halus dan variasi tonal lembut; sumber menyediakan tekstur berulang untuk area sekitar 2,1 m. Gunakan sebagai base color sRGB, RepeatWrapping, mipmap, dan anisotropi sesuai batas renderer. Uji sambungan pada sudut kamera rendah sewaktu integrasi.

## Verifikasi

Halaman aset asli dan bagian lisensinya diperiksa dengan pencarian web dan pembacaan halaman sumber. File JPEG yang berhasil diunduh dibuka secara visual; kedua aset game diuji dimensinya dengan ffprobe. Ukuran langit di bawah 2 MB. Berkas game memiliki metadata sumber pada [manifest.json](../../public/world/manifest.json). Total file game 2.341.038 byte (~2,23 MiB); uji render, sambungan tekstur di dalam game dan arah cahaya akhir memerlukan integrasi renderer Three.js 0.186.1.
