# gzr — eksperimen port Gz ke Rust

`gzr` adalah port **core logic** [Gz Browser](https://github.com/albionyb/Gz)
(v0.0.53, Kotlin) ke Rust. Ini kelanjutan eksperimen Blood sebelumnya
(`gzb`): scope sama persis, hanya bahasanya diganti Rust dan namanya
jadi `gzr`, atas permintaan Keos (2026-12-26).

Ini **bukan browser** dan bukan pengganti Gz. Tidak ada WebView, tidak
ada UI Android, tidak ada jaringan di sini. Yang di-port hanya logika
murni yang tidak menyentuh Android API, lengkap dengan test yang
mencerminkan test Kotlin/gzb-nya, plus CLI kecil untuk mendemokan
modul-modulnya. Gz asli tidak diubah sama sekali.

## Status

- Rust edition 2021, **tanpa dependensi eksternal sama sekali**
  (`Cargo.toml` tanpa `[dependencies]`). Bukan adblock-rust dan bukan
  crate apa pun; ini port parity bersih.
- `cargo test` **59/59 lulus**, sama dengan jumlah test gzb (termasuk
  6 property/fuzz test, dengan generator deterministik sendiri di
  test code karena tidak ada crate).
- Build release Linux x86-64: 698.896 byte (rustc/cargo 1.101.0,
  profil minimal). Sebagai pembanding, gzb native 499.688 byte.
- `cargo clippy` belum dijalankan: komponennya tidak ada di profil
  minimal dan tidak diinstal hanya untuk itu.
- Belum ada integrasi Android/JNI yang dibangun di eksperimen ini
  (lihat Batasan).

## Modul

Mirror satu-satu dari gzb, supaya reviewer bisa diff per modul.

| File Rust | Sumber Kotlin | Isi |
|---|---|---|
| `src/urlgate.rs` | `UrlGate.kt` | Gate URL: blokir skema berbahaya, upgrade http→https, bare host, `file:` hanya di folder games |
| `src/search.rs` | `SearchEngines.kt` + `MainActivity.load()` | 16 search engine, URL pencarian, keputusan address bar (search vs URL) |
| `src/adblock.rs` | `AdBlock.kt` | Parse blocklist, allowlist host game, matching domain/subdomain, cosmetic-hide JS |
| `src/downloads.rs` | `Downloads.kt` + `MainActivity.cleanName()` | Model item, list newest-first cap 200, clear-finished, sanitasi nama file |
| `src/library.rs` | `Bookmarks.kt`, `History.kt`, `Shortcuts.kt`, `Notes.kt` | Model + cap/dedup/batas impor bookmark, history cap 500, shortcut default, note counter, statistik drop tracker |
| `src/groups.rs` | `TabGroups.kt`, `Profiles.kt` | Tab group + profil: palet warna, name-taken, move, lookup Main |
| `src/fx.rs` | `SparkPanel.kt`, `DropsPanel.kt`, `ChestView.kt` (rumus saja) | Partikel Spark/Drop deterministik, easing, tier, lerp warna |
| `src/l10n.rs` + `src/l10n_data.rs` | `L10n.kt` | Kamus zh/ja 567 entri per bahasa, fallback Inggris; data digenerate `tools/gen_l10n.py` |
| `src/theme.rs` | `Theme.kt` + `MainActivity.applyTheme()` | 6 preset × 12 warna ARGB, 11 slot, 15 swatch, resolve override (0 = warna preset) |
| `src/bmicons.rs` | `BmIcons.kt` | 13 ikon picker + 12 ikon tool, nama drawable sebagai string, toolKey/res/name/short |
| `src/text.rs` | — | Helper teks bersama |
| `src/lib.rs` + `src/main.rs` | — | Library + CLI demo |

Persistensi (JSON di SharedPreferences), jam, dan pembuatan id adalah
API Android / efek samping, jadi di port ini data dan id/waktu
diteruskan sebagai parameter. Logikanya yang di-port, bukan
penyimpanannya.

## Peta kelayakan per file Gz

Sama dengan gzb:

**Ter-port (logika murni):**
`UrlGate.kt`, `SearchEngines.kt`, `L10n.kt`, `Theme.kt`, `BmIcons.kt`
(minus resource drawable, lihat Perbedaan perilaku)

**Sebagian (model + aturan, tanpa persistensi/UI):**
`AdBlock.kt` (tanpa load asset), `Downloads.kt`, `Bookmarks.kt`,
`History.kt`, `Shortcuts.kt`, `Notes.kt`, `TabGroups.kt`,
`Profiles.kt`, `SparkPanel.kt` / `DropsPanel.kt` / `ChestView.kt`
(rumus FX saja, rendering Canvas tetap Android), `MainActivity.kt`
(hanya keputusan address bar dan `cleanName` yang diekstrak)

**Mentok di Android/WebView:**
`MainActivity.kt` (inti browser), `SettingsUi.kt`, `UiPanels.kt`,
`FloatUi.kt`, `FloatButtons.kt`, `EdgeDrawer.kt`, `NotesPanel.kt`,
`Gestures.kt`, `GestureArea.kt`, `GestureGroupView.kt`, `CropView.kt`,
`ColorWheel.kt`, `AdaptiveIcon.kt`, `ShotPreview.kt`

**Jalur Android (belum dibangun):**
Berbeda dengan Blood, jalur Rust ke Android itu matang: build `.so`
arm64 lewat NDK, dipanggil dari Kotlin lewat JNI. Itu spike terpisah
yang belum dikerjakan di eksperimen ini; permukaan JNI sebaiknya
sempit dan berbasis string dulu (misalnya satu panggilan UrlGate),
panic tidak boleh unwind melewati batas JNI, dan Kotlin tetap jadi
fallback sampai jalur Rust lulus test yang sama di app asli.

## Perbedaan perilaku

Dari Kotlin (warisan gzb, masih berlaku):

- `UrlGate`: `File.canonicalPath` didekati dengan cek prefix + segmen
  `..`, jadi symlink di dalam folder games tidak ter-resolve. Parsing
  host `java.net.URI` didekati manual (huruf/angka/underscore/titik/dash).
- Cap panjang string dihitung per byte, bukan per char UTF-16.
- Easing `snap` diganti rumus easeOutQuart; BackOut/ExpoOut rumus standar.
- `BmIcons`: `res` mengembalikan nama drawable (`"ic_bm_raid"`), bukan
  `R.drawable` id Android; shell Android yang harus me-resolve-nya kembali.
- `L10n`: bahasa diteruskan sebagai parameter `l10n_tr(lang, s)`, bukan
  state mutable `L10n.lang` dari prefs. Audit saat port (dijalankan
  ulang untuk gzr): zh dan ja masing-masing 567 entri, tanpa key
  duplikat, key set identik, dan jumlah placeholder `%s` cocok dengan
  sumber di semua entri. `profile_name_of_lang` menjalankan `L10n.tr`
  seperti Kotlin.

Berubah dari gzb, lebih dekat ke Kotlin:

- AdBlock menyimpan domain di `HashSet` lagi seperti Kotlin (gzb
  memakai `Vec` scan linear). Perilaku matching sama, hanya struktur
  datanya yang kembali.
- Lowercase host di AdBlock dan perbandingan name-taken tab
  group/profil sekarang Unicode-aware seperti Kotlin
  `lowercase()`/`equals(ignoreCase = true)` (gzb ASCII saja). Untuk
  nama non-ASCII hasilnya bisa beda dari gzb; untuk ASCII sama.
  Cek skema/host di UrlGate dan address bar tetap ASCII karena
  grammar-nya memang ASCII.
- Field download `where` jadi `where_` karena `where` kata kunci Rust.
- Tabel L10n jadi slice statis `&[(&str, &str)]`, bukan Vec yang
  dibangun tiap lookup; isi dan urutannya sama (1.134 entri).

## Batasan jujur

- Belum ada integrasi Android/JNI yang dibangun atau diuji di
  eksperimen ini, walaupun jalur NDK/JNI Rust matang. Ukuran APK dan
  cold start di HP belum diukur.
- Angka ukuran dan test di atas dari build lokal Linux x86-64,
  rustc 1.101.0. Target Android/wasm belum di-build.
- CLI adalah harness demo, bukan browser; daftar adblock di CLI hanya
  daftar demo kecil, bukan blocklist Gz.

## Build & test

Butuh Rust stable (edition 2021). Tanpa dependensi, jadi tidak ada
unduhan crate.

```sh
cargo test
cargo build --release
./target/release/gzr demo
./target/release/gzr check 'javascript:alert(1)'   # BLOCKED
./target/release/gzr search baidu granblue raid
./target/release/gzr address granblue raid
./target/release/gzr adblock x.doubleclick.net example.com
./target/release/gzr tr zh Settings
./target/release/gzr theme 4
./target/release/gzr icons
```

CI (`.github/workflows/ci.yml`) menjalankan `cargo test` dan
`cargo build --release` di toolchain stable yang di-pin (1.101.0),
tanpa secret.
