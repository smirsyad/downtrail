<p align="center"><a href="README.md">English</a> · <b>Bahasa Indonesia</b> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Logo Downtrail"></p>

<h1 align="center">Downtrail</h1>
<p align="center">Pengelola unduhan multi-koneksi yang cepat untuk desktop, dengan antarmuka beranimasi dan ekstensi peramban pendamping.</p>

Downtrail ditulis dengan Rust. Fiturnya mengikuti [AB Download Manager](https://github.com/amir1376/ab-download-manager), dengan desain sendiri. Dibangun dengan **egui/eframe** (antarmuka) serta **tokio** + **reqwest** (jaringan, TLS rustls).

Sebelum versi 0.3.0, Downtrail bernama **ByteRush**; pembaruan tetap mempertahankan daftar unduhan dan pengaturan Anda.

## Unduh

Downtrail 0.4.0 untuk Windows 10 dan 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">Penginstal</a></b><br>
      <sub>7,8 MB. Menambahkan Downtrail ke menu Start dan Kirim ke. Memperbarui diri lewat Pengaturan → Tentang.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">Zip portabel</a></b><br>
      <sub>8,2 MB. Tanpa pemasangan: ekstrak lalu jalankan Downtrail.exe. Untuk flashdisk, tambahkan file kosong bernama <code>portable</code> di sebelahnya.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Add-on Firefox</a></b><br>
      <sub>Dari Firefox Add-ons. Untuk Chrome, Edge, dan peramban Chromium lainnya, ambil <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">zip ekstensi</a> (<a href="#install-unpacked">cara memasang</a>).</sub>
    </td>
  </tr>
</table>

Sudah terpasang? Pengaturan → Tentang → **Perbarui sekarang** memasang versi terbaru di tempat yang sama. Versi lama dan checksum ada di [halaman rilis](https://github.com/smirsyad/downtrail/releases).

## Sorotan fitur

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="Tur Downtrail selama 60 detik: beberapa koneksi per berkas, satu koneksi dibanding delapan, panel detail koneksi, memulai unduhan sekarang atau pada waktu tertentu, antrean dan penjadwal, mengganti tema, pemakaian unduhan, serta pemakaian CPU dan memori. Teks di video berbahasa Inggris." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Tonton dengan suara (MP4, 60 dtk)</a></p>

## Tangkapan layar

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Jendela utama Downtrail dalam tema gelap Graphite: tiga unduhan berjalan sekitar 7,8 MB/s masing-masing, daftar dengan unduhan yang gagal, dijeda, menunggu antrean dan selesai, bilah sisi dengan pustaka, kategori, tag, tampilan tersimpan dan kartu penggunaan, serta panel detail dengan grafik kecepatan dan 8 koneksi." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="Dialog Unduhan baru: tautan sudah diperiksa (3,19 GB, dapat dilanjutkan, multi-koneksi), dengan pilihan saat selesai, nama berkas, checksum opsional, folder, jumlah koneksi dan antrean."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Menu klik kanan pada unduhan yang selesai, setiap item dengan ikon dan pintasannya."></td>
  </tr>
  <tr>
    <td align="center">Tautan diperiksa sebelum dimulai; pilih apa yang terjadi setelah selesai</td>
    <td align="center">Klik kanan untuk semua tindakan, termasuk tag dan batas kecepatan per unduhan</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Halaman penggunaan unduhan 30 hari terakhir: total, rata-rata harian, grafik per hari, situs teratas dengan kecepatan rata-rata, jenis berkas dan jam tersibuk."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Pengaturan dengan tab Umum, Jaringan, Tampilan, Integrasi, Aturan dan Tentang; tab Umum dikelompokkan dengan judul: Aplikasi (bahasa, perilaku saat ditutup, mulai bersama Windows, tautan yang disalin), lalu Penyimpanan berkas."></td>
  </tr>
  <tr>
    <td align="center">Berapa banyak yang diunduh, dari mana, apa saja, dan kapan</td>
    <td align="center">Melanjutkan setelah jaringan terputus dan mencoba ulang unduhan yang gagal; aturan situs memiliki tab sendiri</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Jendela utama dalam tema terang Daylight dengan tiga unduhan berjalan dan panel detail."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 tema terang dan gelap; di sini Daylight</td>
  </tr>
</table>

## Merek

Logonya berupa panah unduhan yang meluncur cepat dengan garis kecepatan, mendarat di sebuah baki, dengan gradasi ungu → biru → sian (`#8B5CFF → #5B7CFF → #17C3F2`).

- Sumber: [assets/icon.svg](assets/icon.svg)
- Di dalam aplikasi, logo menampilkan gambar ikon saat diam, lalu berganti ke gambar vektor ([src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`) yang garisnya mengalir ke bawah saat ada unduhan. Selama mengunduh, medan bintang "warp" muncul di belakang logo dan wordmark: bintang melesat dari panah, makin cepat seiring kecepatan dan makin banyak seiring jumlah koneksi.
- Wordmark-nya "Down" dengan warna teks dan "trail" dengan warna aksen, sehingga mengikuti aksen yang dipilih di Pengaturan; gradasi merek hanya ada pada logo.
- Bagian lain antarmuka dibuat tenang: ikon bilah sisi monokrom (aksen menandai yang dipilih), dan warna dipakai untuk status: progres, titik aktif, lencana status.
- Warna aksen bawaan adalah nila "Downtrail" (`#6270FF`).

Untuk membuat ulang semua ikon (jendela, `.exe`, ekstensi) setelah mengubah SVG:

```sh
cargo run --example gen_icons --features icons
```

## Fitur

| Bagian | Fungsinya |
|---|---|
| **Mengunduh** | |
| Unduhan multi-koneksi | Membagi berkas menjadi hingga 32 bagian yang diunduh paralel melalui koneksi HTTP/1.1 terpisah (HTTP/2 akan menyatukannya menjadi satu), ditulis langsung ke posisinya di berkas sparse yang sudah diberi ukuran, sehingga unduhan besar tidak menunggu disk |
| Pembagian segmen dinamis | Saat sebuah koneksi selesai, ia mengambil alih separuh dari bagian terbesar yang tersisa, sehingga tidak ada koneksi yang menganggur di akhir |
| Peka batas laju | Saat menerima `429`/`503`, aplikasi mengurangi jumlah koneksi alih-alih gagal; bagian yang ditolak diambil oleh koneksi yang kosong |
| Jeda / lanjutkan | Progres disimpan per bagian; melanjutkan dari titik berhenti setiap bagian, bahkan setelah aplikasi dimulai ulang. Jika file di server berubah sementara itu, unduhan dimulai ulang alih-alih mencampur dua versi |
| Percobaan ulang | Jeda eksponensial per koneksi; koneksi yang terus mengalami kemajuan mengatur ulang hitungan percobaannya |
| Lanjutkan saat koneksi kembali | Unduhan yang berhenti karena jaringan hilang berlanjut sendiri saat jaringan kembali (aktif secara bawaan) |
| Coba ulang unduhan yang gagal | Unduhan yang dihentikan galat server (5xx, dibatasi laju) dicoba lagi setelah 2, 5 dan 10 menit, hingga 3 kali, bahkan setelah dimulai ulang (aktif secara bawaan). Daftar menunjukkan waktunya, dan bilah status menghitungnya |
| Pelindung disk penuh | Saat sisa ruang drive tinggal 300 MB, unduhan dijeda dengan notifikasi alih-alih gagal di tengah jalan |
| Koneksi berkuota dan baterai | Pengaturan → Umum: tetap berjalan, melambat ke 1 MB/s, atau dijeda; unduhan yang dijeda berlanjut saat kembali ke Wi-Fi tanpa kuota atau tersambung ke listrik. Bilah status menunjukkan saat ini berlaku |
| Jaga PC tetap menyala | Selama unduhan berjalan, Windows tidak masuk mode tidur sendiri; layar tetap bisa mati (Pengaturan → Umum, aktif secara bawaan) |
| Server tanpa dukungan range | Terdeteksi otomatis; beralih ke satu aliran |
| FTP | Tautan `ftp://` (anonim, atau dengan login di tautan): ukuran dan kemampuan melanjutkan diperiksa lebih dulu, dan berkas diunduh lewat beberapa koneksi jika server mengizinkan |
| Sesi peramban | Unduhan dari ekstensi memakai cookie, referrer dan user agent halaman; jika server menolak header peramban, aplikasi mencoba lagi hanya dengan cookie |
| **Kontrol** | |
| Batas kecepatan | Batas global (klik kecepatan di bilah status, atau Pengaturan → Jaringan), batas untuk jam dan hari tertentu (misalnya saat bekerja; Pengaturan → Jaringan), batas per antrean yang dibagi oleh unduhannya yang berjalan (Antrean; bilah status menunjukkan saat berlaku), dan batas per unduhan (klik kanan → Batas kecepatan) |
| Antrean dan penjadwal | Antrean sebanyak yang diperlukan, masing-masing dengan batas "unduhan sekaligus", waktu mulai/berhenti dan hari |
| Mulai pada jam tertentu | Satu unduhan dapat menunggu jamnya sendiri (Unduhan baru → Pada jam tertentu); jam yang terlewat saat komputer mati dijalankan saat aplikasi dibuka lagi |
| Setelah gagal | Coba lagi semua unduhan yang gagal sekaligus dari bilah status atau Ctrl+K |
| Buka dengan… | Klik kanan berkas yang selesai untuk membukanya dengan program lain, lewat pilihan bawaan Windows |
| Saat unduhan selesai | Menu baki: tidak melakukan apa pun, tidur atau mematikan komputer setelah semuanya selesai |
| Berkas yang sudah ada | Simpan keduanya (yang baru diganti namanya) atau ganti; diatur per unduhan di dialog Unduhan baru, dengan bawaan di Pengaturan → Umum |
| Aturan situs dan login | Pengaturan → Aturan: folder, koneksi, batas kecepatan dan antrean khusus untuk sebuah situs, dipakai oleh dialog Unduhan baru (yang memberi tahu saat aturan berlaku). Aturan dapat menyimpan login untuk situs dan server FTP yang memerlukannya; kata sandi disimpan di Windows Credential Manager dan hanya dikirim ke situs tersebut |
| Menghapus | "Hapus beserta berkas" memindahkan berkas ke Recycle Bin (Pengaturan → Umum dapat menghapus permanen); menghapus dari daftar dapat dibatalkan |
| Checksum | Downtrail menemukan checksum yang diterbitkan situs unduhan (header server, berkas bergaya `SHA256SUMS` di samping unduhan, SHA-256 per aset GitHub, atau hash yang ditampilkan halaman unduhan di samping tautan, dibaca oleh ekstensi peramban) atau menerima yang Anda tempelkan, lalu memeriksa berkas yang selesai. Daftar, panel detail dan notifikasi menunjukkan hasil dan asal checksum; jika tidak cocok, tersedia pilihan unduh ulang atau hapus berkas; klik kanan untuk memeriksa ulang atau menyalin checksum. Dapat diatur di Pengaturan → Umum |
| Pemindaian virus | Opsional: Microsoft Defender memindai setiap berkas yang selesai dan Downtrail memperingatkan jika ditemukan ancaman. Pemindaian berjalan di PC Anda |
| Mark of the Web | Berkas yang selesai ditandai berasal dari internet, seperti yang dilakukan peramban, sehingga SmartScreen dan Tampilan Terproteksi Office memeriksanya sebelum dijalankan atau dibuka. Berkas yang diekstrak dari arsip bertanda juga mendapat tanda itu |
| Ekstrak arsip | Opsional (Pengaturan → Umum): `.zip`, `.7z`, `.rar`, `.tar` atau `.tar.gz` yang selesai diekstrak ke folder bernama sama, lalu dapat dihapus; arsip yang checksum-nya tidak cocok tidak diekstrak, dan tidak ada yang ditulis di luar folder baru |
| **Menambah unduhan** | |
| Pemeriksaan info berkas | Dialog Unduhan baru mengambil nama, ukuran dan dukungan pelanjutan sebelum dimulai, dan memperingatkan duplikat |
| Tambah sekaligus | Tempel banyak tautan sekaligus, seret tautan atau berkas tautan ke jendela, atau biarkan Downtrail menawarkan tautan yang Anda salin di aplikasi lain. Beberapa tautan tampil sebagai daftar untuk dicentang, dengan ukuran tiap berkas, kotak filter, filter menurut jenis, dan tautan yang sudah Anda miliki bertanda "Sudah ditambahkan" |
| Tautan dari rentang | `photo[001-120].jpg` (atau `[a-z]`) menjadi setiap tautan dalam rentang, dihitung di dialog (hingga 1.000 sekaligus) |
| Templat nama | Pengaturan → Umum: menamai unduhan yang tidak Anda namai sendiri dari `{name}`, `{ext}`, `{date}`, `{site}` dan `{n}`, dengan pratinjau di dialog |
| Setelah selesai | Per unduhan: buka berkasnya, tampilkan di foldernya, atau jalankan perintah Anda sendiri (`{file}`, `{folder}`, `{name}`; hanya jika perintah diizinkan di Pengaturan) |
| Baris perintah dan Kirim ke | `Downtrail.exe --add <tautan>`, daftar tautan dan pintasan `.url`, serta **Kirim ke → Downtrail** di Explorer (lihat [Menggunakan aplikasi](#using-the-app)) |
| Kategori | Terkompresi, Dokumen, Musik, Program, Video, Gambar, Lainnya; secara opsional setiap jenis disimpan di subfolder sendiri, dengan nama folder yang dapat diubah (Pengaturan → Umum) |
| **Video** | |
| Aliran (HLS dan DASH) | Tautan daftar putar `.m3u8` atau `.mpd` diunduh oleh Downtrail sendiri, dengan koneksi, batas kecepatan, jeda dan lanjutnya sendiri: pilih kualitas, lalu potongannya diambil beberapa sekaligus dan ditulis berurutan. Aliran terenkripsi (AES-128) dan fMP4 didukung. Potongan HLS menjadi satu berkas `.ts`; trek suara yang terpisah digabung oleh ffmpeg dari paket video. Siaran langsung atau aliran yang dilindungi (DRM) ditolak dengan kata-kata yang jelas. Tidak butuh tambahan apa pun, dan ekstensi peramban menampilkan daftar aliran halaman di popup-nya |
| Situs video (paket video) | Opsional dan mati secara bawaan (Pengaturan → Video). Saat dinyalakan, aplikasi menampilkan apa yang akan diambil, lalu mengunduh [yt-dlp](https://github.com/yt-dlp/yt-dlp), build LGPL [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) dan [Deno](https://github.com/denoland/deno) (sekitar 150 MB), masing-masing diperiksa dengan SHA-256 yang diterbitkan rilisnya; program yang sudah ada di PC dapat dipakai. Tempel tautan halaman video YouTube, Vimeo atau situs lain, dan dialog Unduhan baru menampilkan judul, durasi dan daftar kualitas beserta ukurannya (MP4 diutamakan); videonya menjadi baris biasa dengan progres, jeda, lanjut, antrean, penjadwal, batas kecepatan dan "Saat selesai". Daftar putar dan kanal terbuka sebagai daftar untuk dicentang, 200 sekaligus dengan **Muat 200 lagi**. Saat paket mati, tidak ada yang diunduh dan tautan situs video hanya mendapat satu baris tenang yang menyebutnya. Programnya berjalan sendiri, tanpa jendela konsol, dan berhenti saat Downtrail berhenti. Mematikan paket tetap menyimpan program sampai Anda memilih **Hapus program yang diunduh** |
| Batasan | Layanan berpelindung DRM (Netflix, Disney+, Spotify dan sejenisnya) tidak bisa diunduh, dan siaran langsung tidak didukung. Patuhi ketentuan situs dan hukum di tempat Anda |
| **Penggunaan sehari-hari** | |
| Daftar | Diurutkan menurut tanggal ditambahkan, unduhan dikelompokkan menjadi Hari ini, Kemarin, Awal minggu ini dan Lebih lama (klik judul untuk melipat). Berkas yang selesai memakai ikon Windows, pencarian menyorot kecocokan, dan memilih beberapa baris memunculkan bilah dengan total ukuran dan tindakan untuk semuanya |
| Halaman penggunaan | Klik kartu penggunaan di bagian bawah bilah sisi, atau cari dengan Ctrl+K: berapa banyak yang diunduh selama 7 hari, 30 hari atau 12 bulan terakhir, situs teratas (dengan kecepatan rata-rata), jenis berkas dan jam tersibuk. Dihitung hanya di PC Anda |
| Panel detail | Terbuka di bawah daftar untuk unduhan yang dipilih (`Ctrl+D` menampilkan atau menyembunyikannya; seret tepinya untuk mengubah ukuran), dengan ukuran dan progres atau waktu selesai di samping status. **Info** (grafik kecepatan dengan puncaknya, ukuran, sisa waktu atau waktu selesai, peta koneksi), **Koneksi** (rentang, progres dan status setiap bagian) dan **Log** (riwayat unduhan: percobaan ulang, pembatasan laju, hasil checksum dan pemindaian; unduhan yang belum selesai menyimpan 50 baris terakhir setelah dimulai ulang). Tautan dan jalur yang panjang dipendekkan di tengah agar nama berkas tetap terlihat. Notifikasi kegagalan dan menu klik kanan memiliki **Tampilkan log** |
| Bilah sisi | Pustaka, kategori dan antrean, masing-masing dengan jumlahnya (jumlah nol memudar). Tag dan tampilan tersimpan memiliki bagian sendiri. Antrean menunjukkan kegiatannya ("Berjalan · 2 dari 3", "Mulai 02.00", batas); seret unduhan ke antrean untuk memindahkannya; **+** membuat antrean baru. Cincin di sekitar *Mengunduh* terisi sesuai progres keseluruhan. Tombol panah berpindah antar-item, `Enter` membukanya |
| Bilah atas | Tambah, lanjutkan / jeda / hapus (tanpa pilihan: **Lanjutkan semua** dan **Jeda semua**), nama antrean saat ini, pencarian dengan jumlah kecocokan ("3 dari 120"), filter, sakelar panel detail, Antrean (`Ctrl+Q`) dan Pengaturan |
| Tag | Beri tag pada unduhan ("kerja", "kursus") dari menu klik kanan; tag muncul di bilah sisi dan panel detail, dan pencarian menemukannya (`#kerja` hanya untuk tag) |
| Filter dan tampilan | Ikon corong di samping kotak pencarian menyaring menurut ukuran, tanggal ditambahkan dan situs, digabung dengan bilah sisi dan pencarian; **Simpan tampilan** menyimpan kombinasinya di bilah sisi dengan sebuah nama |
| Palet perintah | **Ctrl+K**: ketik sebagian perintah, tempat (antrean, kategori, tag, tampilan), tema atau nama berkas, lalu tekan Enter |
| Bilah status | Kecepatan total dan batas (klik untuk mengubah; batas terjadwal menunjukkan sampai kapan), jumlah aktif, antre dan selesai (klik untuk menyaring daftar), sisa waktu, antrean terjadwal berikutnya, ruang disk kosong (klik untuk membuka folder) dan status integrasi peramban |
| Ekspor dan impor | Pengaturan → Umum: daftar unduhan, antrean dan pengaturan dalam satu berkas, sebagai cadangan atau untuk pindah ke PC lain |
| Tema | 8 tema (Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, Kontras tinggi) plus *Ikuti sistem*, dan enam warna aksen; pergantian tema memudar halus di seluruh antarmuka. `Ctrl +` / `Ctrl −` mengubah ukuran antarmuka |
| Bahasa | English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文, 日本語; mengikuti bahasa sistem secara bawaan |
| Baki sistem | Saat jendela ditutup, Anda ditanya sekali apakah ingin meminimalkan ke baki (unduhan tetap berjalan, tautan dari peramban tetap masuk) atau keluar; pilihan diingat dan dapat diubah di Pengaturan → Umum. Menu baki berisi jeda/lanjutkan semua, unduhan terbaru dan *Saat unduhan selesai*, dan tombol bilah tugas menunjukkan progres keseluruhan serta jumlah unduhan yang berjalan. Pratinjaunya memiliki tombol **Jeda semua** / **Lanjutkan semua**, dan klik kanan menawarkan Unduhan baru, Unduh tautan yang disalin dan Buka folder unduhan |
| Mulai bersama Windows | Opsional (Pengaturan → Umum): Downtrail terbuka saat Anda masuk, secara bawaan langsung ke baki (*Mulai diminimalkan*). Memakai entri Run per pengguna, sehingga juga muncul di Aplikasi Startup Task Manager, dan menonaktifkannya di sana tetap dihormati |
| Pembaca layar | Daftar, bilah alat, bilah sisi, bilah status, panel detail, dialog dan pengaturan memiliki nama dan status untuk Narrator dan NVDA, dan notifikasi dibacakan saat muncul |
| Mode portabel | Letakkan berkas kosong bernama `portable` di samping `Downtrail.exe` dan semua data disimpan di folder `data` di sampingnya (untuk flashdisk) |
| Pembaruan | Pengaturan → Tentang memberi tahu jika ada rilis lebih baru di GitHub (saat mulai dan sekali sehari, dapat dimatikan). **Perbarui sekarang** mengunduh penginstal, memeriksanya, memasangnya dan memulai ulang Downtrail; **Catatan perubahan** menampilkan catatan rilis |
| Bilah judul ringkas | Aktif secara bawaan: bilah judul sistem diganti bilah milik aplikasi dengan minimalkan/maksimalkan/tutup, seret untuk memindahkan, klik ganda untuk memaksimalkan dan tepi untuk mengubah ukuran |

Animasi dipakai untuk menunjukkan sebab dan akibat: bintang mengalir di belakang logo saat mengunduh, dialog membesar dari titik yang diklik, kartu melayang dari **Unduh** ke baris baru, baris yang dihapus terbang ke tempat sampah, tombol putar dan jeda saling berubah bentuk, hasil checksum muncul seperti stempel, kecepatan tertinggi baru mendapat kilau "Rekor baru", dan ikon sedikit bereaksi terhadap kursor dan klik. Semua animasi melewati [src/ui/anim.rs](src/ui/anim.rs), sehingga **Pengaturan → Tampilan → Kecepatan animasi / Kurangi gerakan** mengatur semuanya. Jika efek animasi dimatikan di Windows, Kurangi gerakan aktif dengan sendirinya.

<a id="browser-extension"></a>
## Ekstensi peramban

Folder [extension/](extension) berisi ekstensi Manifest V3 untuk Chrome, Edge, Brave, Opera dan peramban Chromium lainnya. Firefox (140 atau lebih baru) memakai paket dengan background script alih-alih service worker (lihat di bawah).

Fungsinya:

- **Menangkap unduhan.** Saat Anda mengklik tautan unduhan yang jenisnya ada di daftar (zip, exe, mp4, pdf…) atau berukuran lebih dari 25 MB, unduhan peramban dibatalkan dan tautan terbuka di dialog *Unduhan baru* Downtrail, beserta cookie halaman. Jika aplikasi tidak berjalan, peramban tetap mengunduhnya.
- **Menu konteks.** *Unduh tautan dengan Downtrail*, *Unduh media dengan Downtrail* (gambar, video, audio) dan *Unduh semua tautan di halaman ini…*
- **Popup.** Menunjukkan status koneksi, sakelar penangkapan, kotak untuk mengirim tautan, dan tombol untuk mengirim semua tautan yang dapat diunduh di halaman saat ini.
- **Video dan aliran di halaman ini.** Popup menampilkan berkas video yang diputar halaman (termasuk di pemutar tersemat) dan aliran yang dimuat per potongan (HLS dan DASH), masing-masing dengan tombol Unduh; Downtrail mengambil aliran sendiri. Saat paket video menyala, **Kirim video halaman ini** mengirim tautan halaman agar Downtrail mencari videonya. Peramban Chromium menyembunyikan tombol itu di YouTube; Firefox menampilkannya.
- **Tautan dalam pilihan.** Pilih teks yang berisi tautan, klik kanan dan pilih *Unduh tautan dalam pilihan*.
- **Checksum dari halaman.** Saat mengirim tautan, atau semua tautan di halaman, ekstensi mencari checksum yang ditampilkan di samping setiap tautan atau di baris yang menyebut nama berkasnya, dan hanya meneruskan hash tersebut agar Downtrail dapat memeriksa berkas yang selesai. Jika tidak jelas hash mana milik suatu berkas (beberapa hash di sampingnya, atau satu hash untuk dua tautan), berkas itu tidak mendapat checksum.
- **Halaman opsi.** Port aplikasi, jenis berkas, ambang ukuran, situs yang dikecualikan dan berbagi cookie.

<a id="install-unpacked"></a>
### Pasang (tanpa paket)

**Chrome / Edge / Brave**
1. Buka `chrome://extensions` (atau `edge://extensions`).
2. Aktifkan **Mode pengembang**.
3. Klik **Muat yang belum dikemas** lalu pilih foldernya: ekstrak dulu [zip ekstensi](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) dari rilis, atau pakai folder `extension` dari repositori.
4. Sematkan ikon Downtrail di bilah alat.

**Firefox**

Pasang dari [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). Untuk mencoba build dari kode sumber:
1. Buka `about:debugging#/runtime/this-firefox`.
2. Jalankan `scripts\package-extension.ps1` (lihat [Pengemasan](#packaging-for-the-stores)), lalu klik **Load Temporary Add-on…** dan pilih `dist\downtrail-extension-firefox-<versi>.zip`.
3. Firefox meminta izin sebelum memberi akses situs; izinkan agar ekstensi dapat menjangkau aplikasi dan membaca cookie.

Ekstensi berkomunikasi dengan aplikasi di `http://127.0.0.1:15160`. Jika Anda mengubah port di aplikasi (Pengaturan → Integrasi), ubah juga di opsi ekstensi.

<a id="packaging-for-the-stores"></a>
### Pengemasan untuk toko ekstensi

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Perintah ini menulis dua zip ke `dist\`, masing-masing dengan manifest yang diharapkan tokonya:

| Berkas | Unggah ke | Perbedaan manifest |
|---|---|---|
| `downtrail-extension-chrome-<versi>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Hanya `background.service_worker`; kunci Firefox dihapus |
| `downtrail-extension-firefox-<versi>.zip` | addons.mozilla.org | `background.scripts`, id add-on, `data_collection_permissions: none` |

Naikkan `version` di `extension/manifest.json` sebelum setiap unggahan; toko menolak versi yang sudah pernah diterima.

### Daftar toko

[store/](store) berisi semua bahan pengajuan: [teks daftar, alasan izin dan jawaban penggunaan data](store/listing.md), [kebijakan privasi](store/privacy-policy.md) (beserta [versi HTML](store/privacy-policy.html)), dan gambar di `store/assets` (lima tangkapan layar 1280×800, ubin promo 440×280 dan 1400×560, serta ikon toko). Gambar dibuat dari `store/src/*.html` dengan `scripts\render-store-assets.ps1`.

### Privasi

- Tautan dan cookie hanya dikirim ke aplikasi di komputer Anda sendiri (`127.0.0.1`).
- Cookie hanya dikirim untuk pengiriman satu tautan, hanya ke situs tautan tersebut, dan dapat dimatikan di opsi.
- Dari halaman, hanya checksum untuk tautan yang dikirim yang diteruskan, tidak pernah teks halamannya.
- Aplikasi menghapus cookie unduhan dari data tersimpan setelah unduhan selesai.
- Tidak ada yang diunduh tanpa konfirmasi Anda di aplikasi.

## Performa

Downtrail dibuat agar tetap cepat dengan riwayat panjang. Diukur dengan simulasi penggunaan berat selama 6–12 bulan (10.000 dan 30.000 unduhan, dengan log untuk yang belum selesai) di Windows 11, setelah versi 0.2.8:

| | 10.000 unduhan | 30.000 unduhan |
|---|---|---|
| Waktu mulai hingga jendela muncul | ~0,3 dtk | ~0,3–1,0 dtk |
| Kerja aplikasi per frame | 0,7–1,1 md | 0,9–1,5 md |
| CPU saat diam (fokus / diminimalkan) | ~0–1% / 0% | ~0–1% / 0% |
| CPU dengan 3 unduhan aktif (fokus / latar belakang) | ~22–25% / ~7% dari satu inti | ~25% / ~6% |
| Berkas status / waktu simpan | 3,9 MB / 18 md | 11,8 MB / 49 md |

Caranya:
- **Baris bertahap:** daftar menyimpan cache baris tampilan dan hanya membaca ulang unduhan yang berjalan atau berubah ([src/ui/rows.rs](src/ui/rows.rs)); satu penghitung perubahan untuk seluruh aplikasi memberi tahu saat tidak ada yang berubah, sehingga riwayat panjang tidak membebani setiap frame. Penyaringan, pengurutan dan jumlah di bilah sisi hanya dihitung ulang saat sesuatu yang memengaruhinya berubah, dan hanya baris yang terlihat yang dianimasikan.
- **Pengaturan laju frame:** penggambaran ulang terus-menerus hanya saat ada yang bergerak, dibatasi 60 fps saat fokus dan 30 fps di latar belakang. Jendela yang diminimalkan atau di baki tidak menggambar apa pun; unduhan tetap berjalan dan jendela menyusul saat dibuka kembali (terukur 0,3% CPU di baki dengan satu unduhan berjalan).
- **Baki tanpa busy-waiting:** "minimalkan ke baki" meminimalkan jendela dan menghapus tombol bilah tugasnya, bukan menyembunyikannya. eframe melakukan busy-wait pada 100% CPU untuk penggambaran ulang yang tidak pernah dikirim Windows ke jendela tersembunyi.
- **Perender:** wgpu dengan Vulkan jika GPU mendukung, jika tidak Direct3D 12 (termasuk WARP, perender perangkat lunak Windows, di PC dan VM tanpa GPU yang dapat dipakai), dan OpenGL terakhir. Driver OpenGL Windows melakukan busy-wait untuk tampilan (terukur sekitar 100% vs 22% satu inti pada 120 fps), sehingga hanya menjadi cadangan. Jika perender gagal dimulai, Downtrail memulai ulang dirinya dengan perender berikutnya. Di laptop dengan dua chip grafis, aplikasi meminta yang terintegrasi agar GPU khusus tetap tidur.
- **Memori:** sekitar 200 MB dengan jendela terbuka (Task Manager; sekitar 260 MB dengan 30.000 unduhan) dan 2–20 MB saat diminimalkan atau di baki, ketika memori yang tidak terpakai dikembalikan ke Windows. Font dibaca dari disk sesuai kebutuhan alih-alih disalin ke memori.
- **Penulisan disk:** setiap koneksi menampung hingga 256 KB dan menulis setidaknya setiap 150 md, di luar thread async, sehingga banyak koneksi cepat tidak menjadi ribuan penulisan kecil.
- **Penyimpanan:** unduhan yang selesai membuang peta bagian per koneksi, berkas status berupa JSON ringkas, dan penyimpanan berjalan di luar thread async. Progres unduhan yang berjalan disimpan setiap 15 dtk agar hanya sedikit yang hilang jika aplikasi crash.

Diagnostik (variabel lingkungan):
- `BYTERUSH_PERF=<berkas>` menambahkan waktu per bagian (rata-rata, p95, maks) dan penyebab penggambaran ulang ke `<berkas>` setiap 5 dtk.
- `BYTERUSH_RENDERER=glow|vulkan|dx12` memaksa perender; `BYTERUSH_SOFTWARE=1` memakai perender perangkat lunak Windows.
- `BYTERUSH_DATA_DIR=<folder>` menjalankan salinan terpisah dengan datanya di folder itu, di samping Downtrail yang terpasang tanpa menyentuhnya (tanpa serah-terima instans tunggal, tanpa perubahan Mulai bersama Windows). Berguna untuk pengujian dan pengukuran.
- Dengan `BYTERUSH_PERF` aktif, log juga mencatat langkah awal, jarak antar-frame (`ui.frame_gap`) dan frame yang terlambat ("hitch").
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` mengukur waktu muat dan simpan untuk riwayat tertentu.

## Bahasa

Teks antarmuka ada di [locales/](locales), satu berkas JSON per bahasa, disematkan saat build. Untuk menambah bahasa:

1. Salin `locales/en.json` menjadi `locales/<kode>.json` lalu terjemahkan nilainya. Pertahankan setiap `{placeholder}`.
2. Tambahkan varian ke `Language` di [src/i18n.rs](src/i18n.rs) (`ALL`, `native_name`, `source` dan `detect`).
3. Jalankan `cargo test`. Sebuah tes gagal jika ada kunci yang hilang, berlebih, kosong, atau placeholder-nya berbeda dari bahasa Inggris.

Bahasa Mandarin dan Jepang memakai font bawaan Windows (Microsoft YaHei, Yu Gothic) sebagai cadangan, sehingga nama berkas dalam aksara tersebut tampil di semua bahasa.

<a id="using-the-app"></a>
## Menggunakan aplikasi

- **Tambah**: `Ctrl+N`, tombol **Tambah**, tempel tautan di mana saja di jendela (`Ctrl+V`), atau seret tautan atau berkas tautan ke jendela
- **Mulai dari dialog**: `Ctrl+Enter`
- **Cari**: `Ctrl+F`
- **Pilihan**: klik, `Ctrl`+klik, `Shift`+klik, `Ctrl+A`; tombol panah, `Home`, `End`, `PgUp`, `PgDn` untuk berpindah, `Shift` + panah untuk memperluas
- **Enter** atau **klik ganda** membuka berkas yang selesai (atau menjeda dan melanjutkan yang sedang berjalan), **Spasi** menjeda atau melanjutkan pilihan, **Ctrl+C** menyalin tautannya
- **Delete** menghapus pilihan dari daftar (berkas tetap ada), **Shift+Delete** juga menghapus berkasnya
- **Ctrl+K** membuka palet perintah, **Ctrl+D** menampilkan atau menyembunyikan panel detail, **Ctrl+Q** membuka Antrean, **Ctrl+,** membuka Pengaturan; **Ctrl +**, **Ctrl −**, **Ctrl 0** mengubah ukuran antarmuka
- **Seret** baris ke antrean di bilah sisi untuk memindahkannya; berkas yang selesai dapat diseret keluar jendela ke Explorer atau aplikasi lain
- **Klik kanan** baris untuk buka, tampilkan di folder, tampilkan log, lanjutkan, jeda, perbarui tautan, unduh ulang, pindah ke antrean, batas kecepatan, salin tautan, periksa ulang berkas, salin checksum dan hapus
- **F1** (atau `?`) menampilkan semua pintasan

Dari baris perintah atau skrip:

```sh
Downtrail.exe --add https://example.com/file.zip      # satu tautan (ulangi --add untuk lebih banyak)
Downtrail.exe links.txt                               # semua tautan di berkas teks atau pintasan .url
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

Jika Downtrail sudah berjalan, tautan dikirim ke sana; jika belum, aplikasi dimulai dengan tautan di dialog Unduhan baru. Penginstal juga menambahkan Downtrail ke menu **Kirim ke** di Explorer (pilih pintasan `.url` atau daftar tautan → Kirim ke → Downtrail).

## Membangun dari kode sumber

```sh
cargo run --release
cargo test
```

Dengan toolchain MSVC bawaan (Visual Studio Build Tools terpasang), tidak perlu pengaturan tambahan. Dengan toolchain `x86_64-pc-windows-gnu`, pasang MinGW-w64 (misalnya `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), salin [.cargo/config.example.toml](.cargo/config.example.toml) menjadi `.cargo/config.toml` dan isi jalurnya.

Data aplikasi (daftar unduhan, antrean, pengaturan) disimpan di `%APPDATA%\Downtrail\Downtrail\data\state.json` (atau `data\` di samping exe dalam mode portabel). Selama unduhan berjalan, progresnya ditulis ke `progress.json` kecil di sampingnya setiap 15 dtk, sehingga seluruh riwayat tidak ditulis ulang setiap kali.

### Penginstal

```powershell
winget install JRSoftware.InnoSetup   # sekali; memerlukan Inno Setup 6.7 atau lebih baru
scripts\build-installer.ps1           # membangun exe rilis, lalu dist\Downtrail-<versi>-setup-x64.exe
```

Penginstal ([installer/downtrail.iss](installer/downtrail.iss)):

- memasang untuk pengguna saat ini tanpa permintaan admin (`%LOCALAPPDATA%\Programs\Downtrail`), atau untuk semua pengguna di Program Files jika Anda memilihnya;
- menambahkan pintasan menu Start (dan opsional di desktop) yang membawa ID notifikasi aplikasi, sehingga notifikasi Windows dan pengelompokan bilah tugas berfungsi;
- tersedia dalam 7 bahasa dan mengikuti mode terang atau gelap Windows;
- meminta Downtrail yang sedang berjalan untuk menyimpan dan keluar sebelum pembaruan atau pencopotan;
- saat dicopot, menanyakan apakah daftar unduhan dan pengaturan juga ingin dihapus (berkas yang sudah diunduh tidak pernah disentuh).

Instalasi senyap: `Downtrail-<versi>-setup-x64.exe /VERYSILENT /CURRENTUSER`. Penginstal dan zip portabel menyertakan [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) (dibuka dari Pengaturan → Tentang); buat ulang dengan `python scripts/gen-third-party-licenses.py` saat dependensi berubah. Gambar wizard dibuat dari logo oleh `scripts\render-installer-art.ps1`.

## Struktur kode

```
assets/            logo (SVG source, window PNG, .exe ICO)
build.rs           embeds the icon and version info into the .exe
examples/
  gen_icons.rs     renders the SVG into every icon size
extension/         browser extension (manifest, background, popup, options, icons)
installer/         Inno Setup script, wizard artwork, Indonesian and Chinese installer translations
docs/              GitHub Pages site (privacy policy) and README screenshots
locales/           UI text, one JSON file per language
scripts/           installer, extension packaging, store art and third-party license scripts
store/             browser store listing, privacy policy, store images
winget/            winget package manifests
src/
  main.rs          start-up: renderer choice and fallback, single instance, command-line links
  engine.rs        download engine: segments, splitting, scheduling, retries, limiters, queues,
                   network/disk/power guards, updates, persistence, export/import, per-download log
  engine_tests.rs  end-to-end tests against a local HTTP server
  integration.rs   localhost endpoint used by the extension and the command line
  checksum.rs      finding a download's published checksum (headers, checksum files, GitHub)
  ftp.rs           minimal FTP client for downloads (login, size, resume, passive data)
  logins.rs        saved site logins (Windows Credential Manager)
  model.rs         records, segments, queues, settings, categories, site rules
  dropzone.rs      links from dropped files, .url shortcuts and text
  notify.rs        Windows notifications
  autostart.rs     Start with Windows (per-user Run entry)
  win32.rs         Windows calls: tray window, taskbar progress and buttons, jump list, file icons,
                   disk space, metered/battery state
  i18n.rs          languages and translation lookup
  perf.rs          BYTERUSH_PERF timing log
  util.rs          formatting, file names, positional writes
  ui/              animation system, theme, widgets, list, sidebar, details panel, dialogs, toasts, tray
```

(Struktur kode di atas sengaja dibiarkan dalam bahasa Inggris, sama dengan komentar di kode.)

## Lisensi

[MIT](LICENSE)
