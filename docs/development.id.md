# Pengembangan

[← README](../README.id.md)

## Membangun dari kode sumber

```sh
cargo run --release
cargo test
node scripts/check.js   # semuanya: cargo test serta pemeriksaan ekstensi dan terjemahan
```

Dengan toolchain MSVC bawaan (Visual Studio Build Tools terpasang), tidak perlu pengaturan tambahan. Dengan toolchain `x86_64-pc-windows-gnu`, pasang MinGW-w64 (misalnya `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), salin [.cargo/config.example.toml](../.cargo/config.example.toml) menjadi `.cargo/config.toml` dan isi jalurnya.

Data aplikasi (daftar unduhan, antrean, pengaturan) disimpan di `%APPDATA%\Downtrail\Downtrail\data\state.json` (atau `data\` di samping exe dalam mode portabel). Selama unduhan berjalan, progresnya ditulis ke `progress.json` kecil di sampingnya setiap 15 dtk, sehingga seluruh riwayat tidak ditulis ulang setiap kali.

### Penginstal

```powershell
winget install JRSoftware.InnoSetup   # sekali; memerlukan Inno Setup 6.7 atau lebih baru
scripts\build-installer.ps1           # membangun exe rilis, lalu dist\Downtrail-<versi>-setup-x64.exe
```

Penginstal ([installer/downtrail.iss](../installer/downtrail.iss)):

- memasang untuk pengguna saat ini tanpa permintaan admin (`%LOCALAPPDATA%\Programs\Downtrail`), atau untuk semua pengguna di Program Files jika Anda memilihnya;
- menambahkan pintasan menu Start (dan opsional di desktop) yang membawa ID notifikasi aplikasi, sehingga notifikasi Windows dan pengelompokan bilah tugas berfungsi;
- tersedia dalam 8 bahasa dan mengikuti mode terang atau gelap Windows;
- meminta Downtrail yang sedang berjalan untuk menyimpan dan keluar sebelum pembaruan atau pencopotan;
- saat dicopot, menanyakan apakah daftar unduhan dan pengaturan juga ingin dihapus (berkas yang sudah diunduh tidak pernah disentuh).

Instalasi senyap: `Downtrail-<versi>-setup-x64.exe /VERYSILENT /CURRENTUSER`. Penginstal dan zip portabel menyertakan [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) (dibuka dari Pengaturan → Tentang); buat ulang dengan `python scripts/gen-third-party-licenses.py` saat dependensi berubah. Gambar wizard dibuat dari logo oleh `scripts\render-installer-art.ps1`.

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

<a id="packaging-for-the-stores"></a>
## Pengemasan untuk toko ekstensi

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

Perintah ini menulis dua zip ke `dist\`, masing-masing dengan manifest yang diharapkan tokonya:

| Berkas | Unggah ke | Perbedaan manifest |
|---|---|---|
| `downtrail-extension-chrome-<versi>.zip` | Chrome Web Store, Microsoft Edge Add-ons | Hanya `background.service_worker`; kunci Firefox dihapus |
| `downtrail-extension-firefox-<versi>.zip` | addons.mozilla.org | `background.scripts`, id add-on, `data_collection_permissions: none` |

Naikkan `version` di `extension/manifest.json` sebelum setiap unggahan; toko menolak versi yang sudah pernah diterima.

## Daftar toko

[store/](../store) berisi semua bahan pengajuan: [teks daftar, alasan izin dan jawaban penggunaan data](../store/listing.md), [kebijakan privasi](../store/privacy-policy.md) (beserta [versi HTML](../store/privacy-policy.html)), dan gambar di `store/assets` (lima tangkapan layar 1280×800, ubin promo 440×280 dan 1400×560, serta ikon toko). Gambar dibuat dari `store/src/*.html` dengan `scripts\render-store-assets.ps1`.

<a id="performance"></a>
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
- **Baris bertahap:** daftar menyimpan cache baris tampilan dan hanya membaca ulang unduhan yang berjalan atau berubah ([src/ui/rows.rs](../src/ui/rows.rs)); satu penghitung perubahan untuk seluruh aplikasi memberi tahu saat tidak ada yang berubah, sehingga riwayat panjang tidak membebani setiap frame. Penyaringan, pengurutan dan jumlah di bilah sisi hanya dihitung ulang saat sesuatu yang memengaruhinya berubah, dan hanya baris yang terlihat yang dianimasikan.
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

Teks antarmuka ada di [locales/](../locales), satu berkas JSON per bahasa, disematkan saat build. Untuk menambah bahasa:

1. Salin `locales/en.json` menjadi `locales/<kode>.json` lalu terjemahkan nilainya. Pertahankan setiap `{placeholder}`.
2. Tambahkan varian ke `Language` di [src/i18n.rs](../src/i18n.rs) (`ALL`, `native_name`, `source` dan `detect`).
3. Jalankan `cargo test`. Sebuah tes gagal jika ada kunci yang hilang, berlebih, kosong, atau placeholder-nya berbeda dari bahasa Inggris.

Bahasa Mandarin dan Jepang memakai font bawaan Windows (Microsoft YaHei, Yu Gothic) sebagai cadangan, sehingga nama berkas dalam aksara tersebut tampil di semua bahasa.

## Merek

Logonya berupa panah unduhan yang meluncur cepat dengan garis kecepatan, mendarat di sebuah baki, dengan gradasi ungu → biru → sian (`#8B5CFF → #5B7CFF → #17C3F2`).

- Sumber: [assets/icon.svg](../assets/icon.svg)
- Di dalam aplikasi, logo menampilkan gambar ikon saat diam, lalu berganti ke gambar vektor ([src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`) yang garisnya mengalir ke bawah saat ada unduhan. Selama mengunduh, medan bintang "warp" muncul di belakang logo dan wordmark: bintang melesat dari panah, makin cepat seiring kecepatan dan makin banyak seiring jumlah koneksi.
- Wordmark-nya "Down" dengan warna teks dan "trail" dengan warna aksen, sehingga mengikuti aksen yang dipilih di Pengaturan; gradasi merek hanya ada pada logo.
- Bagian lain antarmuka dibuat tenang: ikon bilah sisi monokrom (aksen menandai yang dipilih), dan warna dipakai untuk status: progres, titik aktif, lencana status.
- Warna aksen bawaan adalah nila "Downtrail" (`#6270FF`).

Untuk membuat ulang semua ikon (jendela, `.exe`, ekstensi) setelah mengubah SVG:

```sh
cargo run --example gen_icons --features icons
```
