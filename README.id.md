<p align="center"><a href="README.md">English</a> · <b>Bahasa Indonesia</b> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">Pengelola unduhan gratis dan sumber terbuka untuk Windows 10 dan 11 yang memverifikasi checksum yang dipublikasikan, dan bisa Anda kendalikan dari ponsel tanpa akun. Unduhan cepat multi-koneksi, HLS/DASH dan situs video, ekstensi peramban untuk Firefox, Chrome, dan Edge, serta aplikasi Android sebagai pengendali.</p>

<p align="center"><a href="#unduh"><b>Unduh</b></a> · <a href="#unduhan-anda-di-ponsel"><b>Kendali dari ponsel</b></a> · <a href="#sorotan-fitur"><b>Sorotan fitur</b></a> · <a href="#tangkapan-layar"><b>Tangkapan layar</b></a> · <a href="#ekstensi-peramban"><b>Ekstensi peramban</b></a> · <a href="#menggunakan-aplikasi"><b>Menggunakan aplikasi</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Unduh

Downtrail 0.6.3 untuk Windows 10 dan 11. Tombol di bawah untuk PC x64; untuk ARM64 tersedia [installer](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe) dan [zip portabel](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip). Versi ARM64 belum diuji pada perangkat keras ARM.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">Penginstal</a></b><br>
      <sub>8,7 MB. Menambahkan Downtrail ke menu Start dan Kirim ke. Memperbarui diri lewat Pengaturan → Tentang.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">Zip portabel</a></b><br>
      <sub>9,8 MB. Tanpa pemasangan: ekstrak lalu jalankan Downtrail.exe. Untuk flashdisk, tambahkan file kosong bernama <code>portable</code> di sebelahnya.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Add-on Firefox</a></b><br>
      <sub>Dari Firefox Add-ons. Untuk Chrome, Edge, dan peramban Chromium lainnya, ambil <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip">zip ekstensi</a> (<a href="#pasang-tanpa-paket">cara memasang</a>).</sub>
    </td>
  </tr>
</table>

Sudah terpasang? Pengaturan → Tentang → **Perbarui sekarang** memasang versi terbaru di tempat yang sama. Versi lama dan checksum ada di [halaman rilis](https://github.com/smirsyad/downtrail/releases).

Dengan [Scoop](https://scoop.sh), yang memasang versi portabel dan memperbaruinya dengan `scoop update`:

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Tur Downtrail 71 detik yang digambar seperti peta transit: menambahkan tautan, hingga 32 koneksi, daftar unduhan, antrean, kualitas video, dan ekstensi peramban. Juga memperlihatkan pemeriksaan checksum dan kendali dari ponsel, lalu diakhiri dengan proxy, aturan penyortiran, dan riwayat." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Tonton dengan suara (MP4, 71 dtk)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Unduhan Anda, di ponsel

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="Ilustrasi: daftar unduhan yang sama di PC dan di ponsel, terhubung lewat jalur terenkripsi."></p>

**Downtrail untuk Android**, baru di 0.6.0, adalah remote control untuk Downtrail di PC Anda. Berkas disimpan di PC, bukan di ponsel.

- **Pantau langsung.** Kecepatan, sisa waktu, dan bagian-bagian tiap berkas saat berjalan.
- **Pegang kendali.** Jeda, lanjutkan, ulangi, atau hapus unduhan dari seberang ruangan. Menghapus dari ponsel tidak pernah menghapus berkas.
- **Kirim tautan.** Bagikan dari peramban ponsel atau aplikasi lain, lalu PC yang mengunduhnya.
- **Memberi tahu saat selesai.** Notifikasi saat unduhan selesai atau gagal, dan Anda bisa menjeda PC serta memulai atau menghentikan antreannya.
- **Menemukan PC lagi.** Jika router memberi PC alamat baru, aplikasi menemukannya kembali tanpa perlu dipasangkan ulang. Ubin Setelan Cepat menjeda PC selama satu jam.
- **Tetap di rumah.** Dipasangkan lewat kode QR, terenkripsi, di jaringan Anda sendiri. Tanpa akun dan tanpa server. Di PC, sebuah ponsel bisa diatur hanya untuk memantau.

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Unduh APK Android</b></a> (1,8 MB, Android 8 atau lebih baru) · <a href="#android-app">Siapkan dalam tiga langkah</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Sorotan fitur

<p align="center"><img src="assets/readme/journey.id.svg" width="800" alt="Perhentian sebuah unduhan: Mengantre, Menghubungkan, Mengunduh, Memeriksa, Selesai."></p>

- **Cepat.** Hingga 32 koneksi per berkas. Koneksi yang selesai mengambil alih separuh bagian terbesar yang tersisa, jadi tidak ada yang menganggur. Unduhan berlanjut setelah aplikasi dimulai ulang dan setelah jaringan putus.
- **Video.** Aliran HLS dan DASH diunduh tanpa tambahan apa pun. Paket video opsional menambahkan YouTube dan situs video lain, dengan kualitas dan ukuran yang terdaftar, serta daftar putar yang Anda centang dari sebuah daftar.
- **Ekstensi peramban.** Chrome, Edge, dan Firefox mengirim unduhan beserta cookie halaman, menampilkan video dan aliran yang diputar halaman, dan mengirim tautan dalam teks yang dipilih.
- **Antrean dan penjadwal.** Antrean sebanyak yang Anda mau dengan jam masing-masing, batas kecepatan per antrean atau per unduhan, batas untuk jam tertentu, dan waktu mulai untuk satu unduhan.
- **Memeriksa hasil unduhan.** Menemukan checksum yang dipublikasikan situs dan memverifikasi berkas. Pemindaian Microsoft Defender opsional, serta Mark of the Web agar SmartScreen tetap memeriksanya.
- **Terbaca sekilas.** Garis di sisi daftar menunjukkan apa yang sedang dilakukan tiap unduhan: memeriksa atau mengekstrak, menunggu untuk mencoba lagi, menghitung mundur ke waktu mulai, atau berjalan di luar tampilan. Yang selesai menampilkan lama waktu dan kecepatan rata-rata. Suara singkat memberi tahu apa yang terjadi: unduhan atau antrean selesai, ada yang gagal, ada berkas yang tidak aman; semuanya bisa dimatikan.
- **Membawa daftar Anda.** Impor dari berkas sesi aria2 atau Motrix, berkas ekspor IDM, basis data Gopeed, JSON yang disalin dari AB Download Manager, berkas teks berisi tautan, atau daftar unduhan peramban Anda. Anda memilih yang ditambahkan; yang sudah selesai masuk sebagai selesai, sisanya dijeda.
- **Sesuai kebutuhan Anda.** Aturan penyortiran menaruh berkas ke folder menurut namanya, unduhan dapat lewat proxy HTTP atau SOCKS5, dan riwayat membantu menemukan serta mengunduh lagi yang sudah dihapus. Tautan yang ditambahkan bersamaan bisa disatukan sebagai grup bernama dalam satu baris, dan tautan `ftps://` bekerja seperti `ftp://`, tetapi terenkripsi.
- **Tidak kehilangan jejak.** Pencarian menemukan unduhan lewat judul halaman asalnya, dan dapat membuka halaman itu lagi. Berkas rilis GitHub bisa dipantau, dengan pemberitahuan saat versi baru terbit.
- **Kendali dari ponsel.** Downtrail untuk Android menampilkan unduhan di PC secara langsung, menjeda dan melanjutkannya, serta mengirim tautan ke PC lewat jaringan Anda sendiri.

Semua fitur tercantum di [Fitur](docs/features.id.md).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Tangkapan layar

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Jendela utama Downtrail dalam tema gelap Graphite: tiga unduhan berjalan sekitar 8,1 MB/s masing-masing, daftar dengan unduhan yang gagal, dijeda, menunggu antrean dan selesai, bilah sisi dengan pustaka, kategori, tag, tampilan tersimpan dan kartu penggunaan, serta panel detail dengan grafik kecepatan dan 8 koneksi." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Dialog Unduhan baru: tautan sudah diperiksa (3,19 GB, dapat dilanjutkan, multi-koneksi), dengan nama berkas, folder, dan Opsi lainnya untuk jumlah koneksi, waktu mulai dan antrean."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menu klik kanan pada unduhan yang selesai, setiap item dengan ikon dan pintasannya."></td>
  </tr>
  <tr>
    <td align="center">Tautan diperiksa sebelum dimulai; pilih apa yang terjadi setelah selesai</td>
    <td align="center">Klik kanan menampilkan yang berlaku untuk unduhan itu, dengan semua tindakan salin di satu tempat</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Halaman penggunaan unduhan 30 hari terakhir: total, rata-rata harian, grafik per hari, situs teratas, jenis berkas dan jam tersibuk."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Pengaturan dengan kotak pencarian dan halaman-halamannya sebagai halte di sisi kiri; halaman Umum terbuka."></td>
  </tr>
  <tr>
    <td align="center">Berapa banyak yang diunduh, dari mana, apa saja, dan kapan</td>
    <td align="center">Setiap halaman pengaturan adalah halte di sisi, dan pencarian menemukan opsi apa pun</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="Pengaturan jaringan: pilihan proxy sebagai tiga halte pada satu garis (sama dengan Windows, tanpa proxy, diisi sendiri), dengan alamat proxy, login opsional, dan situs yang melewati proxy."></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="Halaman Aturan dengan tiga aturan penyortiran, masing-masing berisi pola nama berkas dan folder tujuannya."></td>
  </tr>
  <tr>
    <td align="center">Proxy HTTP atau SOCKS5, dengan situs yang bisa dilewatkan</td>
    <td align="center">Aturan penyortiran menaruh berkas ke folder menurut namanya</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="Jendela riwayat: unduhan yang sudah dihapus beserta situs, tanggal, dan ukurannya, masing-masing dengan tombol unduh lagi, serta kotak pencarian."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">Riwayat menemukan yang sudah dihapus dan mengunduhnya lagi</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Jendela utama dalam tema terang Daylight dengan tiga unduhan berjalan dan panel detail."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 tema terang dan gelap; di sini Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="Delapan tema: Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, dan High contrast."></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="Dari ByteRush ke Downtrail: nama baru, ikon baru, dan desain ala peta transit, sebelum dan sesudah." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">Ganti nama dan desain ulang, dengan suara (MP4, 48 dtk)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## Aplikasi Android

Downtrail untuk Android menampilkan dan mengendalikan unduhan di PC Anda. Aplikasi ini tidak mengunduh apa pun ke ponsel.

1. Unduh [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) di ponsel lalu buka. Android akan meminta izin untuk memasang dari peramban Anda. Memerlukan Android 8 atau lebih baru.
2. Di PC, nyalakan **Pengaturan → Integrasi browser → Kendalikan dari ponsel** lalu pilih **Pasangkan ponsel**. Jika Windows Firewall bertanya, izinkan Downtrail di jaringan privat.
3. Di aplikasi, pindai kode QR. Ponsel harus berada di jaringan yang sama dengan PC.

Ponsel hanya berbicara dengan PC pasangannya, lewat koneksi terenkripsi tanpa server di tengah. Apa yang diterimanya tercantum di [kebijakan privasi](https://smirsyad.github.io/downtrail/privacy-policy.html) (bahasa Inggris).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## Ekstensi peramban

Folder [extension/](extension) berisi ekstensi Manifest V3 untuk Chrome, Edge, Brave, Opera dan peramban Chromium lainnya. Firefox (140 atau lebih baru) memakai paket dengan background script alih-alih service worker (lihat di bawah).

### Pasang (tanpa paket)

**Chrome / Edge / Brave**
1. Buka `chrome://extensions` (atau `edge://extensions`).
2. Aktifkan **Mode pengembang**.
3. Klik **Muat yang belum dikemas** lalu pilih foldernya: ekstrak dulu [zip ekstensi](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip) dari rilis, atau pakai folder `extension` dari repositori.
4. Sematkan ikon Downtrail di bilah alat.

**Firefox**

Pasang dari [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Untuk mencoba build dari kode sumber:
1. Buka `about:debugging#/runtime/this-firefox`.
2. Jalankan `scripts\package-extension.ps1` (lihat [Pengemasan](docs/development.id.md#packaging-for-the-stores)), lalu klik **Load Temporary Add-on…** dan pilih `dist\downtrail-extension-firefox-<versi>.zip`.
3. Firefox meminta izin sebelum memberi akses situs; izinkan agar ekstensi dapat menjangkau aplikasi dan membaca cookie.

Ekstensi berkomunikasi dengan aplikasi di `http://127.0.0.1:15160`. Jika Anda mengubah port di aplikasi (Pengaturan → Integrasi), ubah juga di opsi ekstensi.

### Privasi

- Tautan dan cookie hanya dikirim ke aplikasi di komputer Anda sendiri (`127.0.0.1`).
- Cookie hanya dikirim untuk pengiriman satu tautan, hanya ke situs tautan tersebut, dan dapat dimatikan di opsi.
- Dari halaman, hanya checksum untuk tautan yang dikirim yang diteruskan, tidak pernah teks halamannya.
- Aplikasi menghapus cookie unduhan dari data tersimpan setelah unduhan selesai.
- Tidak ada yang diunduh tanpa konfirmasi Anda di aplikasi.

<a id="using-the-app"></a>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Menggunakan aplikasi

- **Tambah**: `Ctrl+N`, tombol **Tambah**, tempel tautan di mana saja di jendela (`Ctrl+V`), atau seret tautan atau berkas tautan ke jendela
- **Mulai dari dialog**: `Ctrl+Enter`
- **Cari**: `Ctrl+F`
- **Pilihan**: klik, `Ctrl`+klik, `Shift`+klik, `Ctrl+A`; tombol panah, `Home`, `End`, `PgUp`, `PgDn` untuk berpindah, `Shift` + panah untuk memperluas
- **Enter** atau **klik ganda** membuka berkas yang selesai (atau menjeda dan melanjutkan yang sedang berjalan), **Spasi** menjeda atau melanjutkan pilihan, **Ctrl+C** menyalin tautannya
- **Delete** menghapus pilihan dari daftar (berkas tetap ada), **Shift+Delete** juga menghapus berkasnya, **Ctrl+Z** mengembalikan yang baru dihapus
- **Ctrl+Enter** menampilkan berkas terpilih di foldernya
- **Ctrl+K** membuka palet perintah, **Ctrl+D** menampilkan atau menyembunyikan panel detail, **Ctrl+Q** membuka Antrean, **Ctrl+,** membuka Pengaturan; **Ctrl +**, **Ctrl −**, **Ctrl 0** mengubah ukuran antarmuka
- **Seret** baris ke antrean di bilah sisi untuk memindahkannya; berkas yang selesai dapat diseret keluar jendela ke Explorer atau aplikasi lain
- **Klik kanan** baris untuk buka, tampilkan di folder, tampilkan log, lanjutkan, jeda, perbarui tautan, unduh ulang, pindah ke antrean, batas kecepatan, salin tautan, periksa ulang berkas, salin checksum dan hapus
- **F1** (atau `?`) menampilkan semua pintasan

Dari baris perintah atau skrip:

```sh
Downtrail.exe --add https://example.com/file.zip      # satu tautan (ulangi --add untuk lebih banyak)
Downtrail.exe links.txt                               # semua tautan di berkas teks atau pintasan .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # atau --resume-all
```

Opsi untuk tautan: `--folder`, `--name`, `--queue`, `--connections` (1 sampai 32), `--checksum`, dan `--start`. `--start` melewati dialog Unduhan baru setelah Anda menyalakan **Pengaturan → Integrasi → Izinkan baris perintah memulai unduhan tanpa bertanya**. Opsi yang salah keluar dengan kode 2.

Jika Downtrail sudah berjalan, tautan dikirim ke sana; jika belum, aplikasi dimulai dengan tautan di dialog Unduhan baru. Penginstal juga menambahkan Downtrail ke menu **Kirim ke** di Explorer (pilih pintasan `.url` atau daftar tautan → Kirim ke → Downtrail).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Selengkapnya

- [Fitur](docs/features.id.md): semua yang bisa dilakukan Downtrail, per bidang
- [Pengembangan](docs/development.id.md): membangun dari kode sumber, penginstal, struktur kode, pengemasan ekstensi, angka performa, menambah bahasa, merek
- [Panduan desain (PDF, bahasa Inggris)](docs/Downtrail-design-guideline.pdf): sistem penunjuk arah, ikon, warna, huruf, dan gerak

Downtrail ditulis dengan Rust. Fiturnya mengikuti [AB Download Manager](https://github.com/amir1376/ab-download-manager), dengan desain sendiri. Dibangun dengan **egui/eframe** (antarmuka) serta **tokio** + **reqwest** (jaringan, TLS rustls).

Sebelum versi 0.3.0, Downtrail bernama **ByteRush**; pembaruan tetap mempertahankan daftar unduhan dan pengaturan Anda.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Lisensi

[MIT](LICENSE)
