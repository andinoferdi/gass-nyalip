import { Logo } from "../logo";
import { bagikan } from "../situs";
import s from "./tentang.module.css";

/* eslint-disable @next/next/no-html-link-for-pages -- the game starts with a full load of its page */

export const metadata = bagikan(
  "Tentang Gass Nyalip: rute, kontrol, dan lisensi",
  "Siapa Supri, lewat mana rute 5,2 km dari Dlodo ke Pantai Sine, tombol apa saja yang dipakai, dan boleh tidaknya klip game ini diposting.",
  "/tentang",
);

const TOMBOL = [
  ["Panah kiri, kanan", "belok"],
  ["Panah atas", "gas"],
  ["Panah bawah", "rem, lalu mundur"],
  ["Spasi", "rem tangan"],
  ["C", "tahan untuk melihat ke belakang"],
  ["H", "bunyikan klakson"],
  ["V, lalu 1–7", "pilih suara di menu Canda"],
  ["M", "matikan atau nyalakan suara"],
  ["R", "rekam klip"],
  ["K", "sembunyikan angka"],
  ["P", "jeda"],
];

export default function Tentang() {
  return (
    <main className={s.lembar}>
      <article className={s.isi}>
        <a className={s.rumah} href="/">
          <Logo />
        </a>
        <h1>Supri sudah di depan.</h1>
        <p className={s.awal}>
          Gass Nyalip itu game balap di browser. Salip Supri sebelum Pantai Sine
          atau ajak teman balapan bareng.
        </p>
        <a className={`tombol ${s.main}`} href="/">
          Main sekarang
        </a>

        <h2>Rutenya</h2>
        <p>
          Panjangnya 5,2 km, dari Dlodo lewat Tebing Sine dan Kalibatur sampai
          Sine. Tikungan dan tanjakannya mengikuti peta Jalur Lintas Selatan di
          Tulungagung, Jawa Timur. Di game, daerahnya bernama Tulungono. Jamnya
          selalu 17.17 WIB, sehabis hujan.
        </p>
        <p>
          Jalannya nggak kosong. Ada truk, motor, dan mobil lain yang tetap jalan
          di lajurnya. Saat melawan Supri, di sekitar km 4,2 ada batu jatuh dari salah satu tebing,
          dan sisinya bisa pindah waktu kamu mengulang.
        </p>

        <h2>Supri</h2>
        <p>
          Dia naik mobil merah, kamu yang putih. Setelah kamu mencatat waktu, dia
          menyesuaikan targetnya dengan waktu terbaikmu. Jadi menang sekali belum
          tentu menang lagi.
        </p>

        <h2>Balap bareng</h2>
        <p>
          Pilih Multiplayer, lalu Buat ruang. Bagikan kodenya ke satu atau dua
          teman. Mereka tinggal masukkan kode dan pilih Gabung. Tiap pemain
          dapat mobil berbeda. Pembuat ruang bisa mulai begitu semua siap.
        </p>
        <p>
          Balapan terus jalan tanpa jeda. Kalau tabrakan, mobilmu kembali
          ke jalan setelah tiga detik. Begitu ada yang finis, pemain lain
          punya 45 detik untuk menyusul.
        </p>

        <h2>Kontrol</h2>
        <dl className={s.tombol}>
          {TOMBOL.map(([tombol, guna]) => (
            <div key={tombol}>
              <dt>{tombol}</dt>
              <dd>{guna}</dd>
            </div>
          ))}
        </dl>
        <p>
          Di HP, jempol kiri untuk belok dan jempol kanan untuk rem. Gasnya jalan
          sendiri. Tahan ikon spion untuk melihat ke belakang, lalu lepas untuk
          kembali melihat jalan di depan. Ketuk ikon klakson untuk membunyikannya
          atau ikon gelombang suara untuk membuka Canda. Di multiplayer,
          tiap pemain punya waktu tunggu sendiri untuk Canda dan klakson. Kamu bisa
          menyahut saat pemain lain masih bersuara.
        </p>
        <p>
          Game ini butuh browser yang mendukung WebGPU atau WebGL 2.
        </p>

        <h2>Nyalipnya di sini saja</h2>
        <p>
          Jalan aslinya dipakai warga, dan polisi sudah menindak balap liar di
          sana. Kalau ketemu truk di jalan beneran, sabar dulu di belakangnya.
        </p>

        <h2>Boleh diposting?</h2>
        <p>
          Boleh. Rekam, potong, jadikan meme, unggah ke mana saja, termasuk di
          akun yang menghasilkan uang. Sebut Gass Nyalip kalau sempat.
        </p>

        <h2>Kredit dan lisensi</h2>
        <p>
          Dibuat oleh Andino Ferdiansah. Mesin grafisnya diadaptasi dari game web
          Low Sun buatan Brandon Galang. Izin dan lisensi bagian itu belum
          dipastikan, jadi kodenya belum boleh dipakai ulang.
        </p>
        <p>
          Peta jalan ©{" "}
          <a href="https://www.openstreetmap.org/copyright">
            kontributor OpenStreetMap
          </a>
          , ODbL. Ketinggian dari Terrain Tiles (SRTM). Tekstur dari{" "}
          <a href="https://polyhaven.com">Poly Haven</a>, rekaman suara dari{" "}
          <a href="https://freesound.org">Freesound</a>, badan pengemudi dari{" "}
          <a href="https://static.makehumancommunity.org">MakeHuman</a>, semuanya
          CC0. Tujuh suara Canda dan klakson pemain berasal dari berkas terpisah
          yang lisensinya belum tercatat. Rinciannya ada di{" "}
          <a href="/drive/credits.json">daftar sumber</a> dan{" "}
          <a href="https://github.com/andinoferdi/gass-nyalip/blob/main/LICENSE.md">
            berkas lisensi
          </a>
          .
        </p>
      </article>
    </main>
  );
}
