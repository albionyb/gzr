# gzb — eksperimen port Gz ke Blood

`gzb` adalah eksperimen mem-port **core logic** [Gz Browser](https://github.com/albionyb/Gz)
(v0.0.53, Kotlin, 9.389 baris) ke bahasa [Blood](https://blood-lang.org) 0.0.23.

Ini **bukan browser** dan bukan pengganti Gz. Tidak ada WebView, tidak ada UI
Android, tidak ada jaringan di sini. Yang di-port hanya logika murni yang tidak
menyentuh Android API, lengkap dengan test yang mencerminkan test Kotlin-nya,
plus CLI kecil untuk mendemokan modul-modulnya. Gz asli tidak diubah sama sekali.

## Status

- Blood 0.0.23 (early pre-alpha, tanpa kompatibilitas mundur sebelum 1.0).
- `blood check` lulus, `blood test` **59/59 lulus** (termasuk 6 property/fuzz test).
- Build native Linux x86-64: 499.688 byte. Build wasm32: 374.047 byte.
  Naik dari 251.816/128.573 byte setelah kamus L10n (1.134 entri) masuk.
- Tanpa dependensi eksternal: easing dan konversi warna yang dulu memakai
  `pkg/motion`/`pkg/color` sekarang di-inline sebagai rumus standar.
- Belum ada jalur Android yang terbukti (lihat Batasan).

## Modul

| File Blood | Sumber Kotlin | Isi |
|---|---|---|
| `src/urlgate.blood` | `UrlGate.kt` | Gate URL: blokir skema berbahaya, upgrade http→https, bare host, `file:` hanya di folder games |
| `src/search.blood` | `SearchEngines.kt` + `MainActivity.load()` | 16 search engine, URL pencarian, keputusan address bar (search vs URL) |
| `src/adblock.blood` | `AdBlock.kt` | Parse blocklist, allowlist host game, matching domain/subdomain, cosmetic-hide JS |
| `src/downloads.blood` | `Downloads.kt` + `MainActivity.cleanName()` | Model item, list newest-first cap 200, clear-finished, sanitasi nama file |
| `src/library.blood` | `Bookmarks.kt`, `History.kt`, `Shortcuts.kt`, `Notes.kt` | Model + cap/dedup/batas impor bookmark, history cap 500, shortcut default, note counter, statistik drop tracker |
| `src/groups.blood` | `TabGroups.kt`, `Profiles.kt` | Tab group + profil: palet warna, name-taken, move, lookup Main |
| `src/fx.blood` | `SparkPanel.kt`, `DropsPanel.kt`, `ChestView.kt` (rumus saja) | Partikel Spark/Drop deterministik, easing, tier, lerp warna |
| `src/l10n.blood` + `src/l10n_data.blood` | `L10n.kt` | Kamus zh/ja 567 entri per bahasa, fallback Inggris; data digenerate `tools/gen_l10n.py` |
| `src/theme.blood` | `Theme.kt` + `MainActivity.applyTheme()` | 6 preset × 12 warna ARGB, 11 slot, 15 swatch, resolve override (0 = warna preset) |
| `src/bmicons.blood` | `BmIcons.kt` | 13 ikon picker + 12 ikon tool, nama drawable sebagai string, toolKey/res/name/short |
| `src/text.blood` | — | Helper teks ASCII bersama |
| `src/main.blood` | — | CLI demo |

Persistensi (JSON di SharedPreferences), jam, dan pembuatan id adalah API
Android / efek samping, jadi di port ini data dan id/waktu diteruskan sebagai
parameter. Logikanya yang di-port, bukan penyimpanannya.

## Peta kelayakan per file Gz

**Ter-port (logika murni):**
`UrlGate.kt`, `SearchEngines.kt`, `L10n.kt`, `Theme.kt`, `BmIcons.kt`
(minus resource drawable, lihat Perbedaan perilaku)

**Sebagian (model + aturan, tanpa persistensi/UI):**
`AdBlock.kt` (tanpa load asset), `Downloads.kt`, `Bookmarks.kt`, `History.kt`,
`Shortcuts.kt`, `Notes.kt`, `TabGroups.kt`, `Profiles.kt`,
`SparkPanel.kt` / `DropsPanel.kt` / `ChestView.kt` (rumus FX saja, rendering
Canvas tetap Android), `MainActivity.kt` (hanya keputusan address bar dan
`cleanName` yang diekstrak; 3.924 baris sisanya UI + WebView)

**Mentok di Android/WebView:**
`MainActivity.kt` (inti browser), `SettingsUi.kt`, `UiPanels.kt`, `FloatUi.kt`,
`FloatButtons.kt`, `EdgeDrawer.kt`, `NotesPanel.kt`, `Gestures.kt`,
`GestureArea.kt`, `GestureGroupView.kt`, `CropView.kt`, `ColorWheel.kt`,
`AdaptiveIcon.kt`, `ShotPreview.kt`

**Mentok di NDK/JNI:**
Embedding hasil port ini ke APK sebagai `.so` arm64. Target `android-arm64`
Blood butuh Android NDK API 28+, dan paket `jni` masih early. Belum dibuktikan
di eksperimen ini.

## Perbedaan perilaku dari Kotlin

- `UrlGate`: `File.canonicalPath` didekati dengan cek prefix + segmen `..`,
  jadi symlink di dalam folder games tidak ter-resolve. Parsing host
  `java.net.URI` didekati manual (huruf/angka/underscore/titik/dash).
- Lowercase hanya ASCII (Kotlin Unicode-aware); host, skema, dan id engine
  memang ASCII. Cap panjang string dihitung per byte, bukan per char UTF-16.
- AdBlock menyimpan domain di `Vec` (scan linear), bukan `HashSet`.
- Easing `snap` diganti rumus easeOutQuart; BackOut/ExpoOut rumus standar.
- `BmIcons`: `res` mengembalikan nama drawable (`"ic_bm_raid"`), bukan
  `R.drawable` id Android; shell Android yang harus me-resolve-nya kembali.
- `L10n`: bahasa diteruskan sebagai parameter `l10n_tr(lang, s)`, bukan
  state mutable `L10n.lang` dari prefs. Audit saat port: zh dan ja
  masing-masing 567 entri (bukan 563), tanpa key duplikat, key set identik,
  dan jumlah placeholder `%s` cocok dengan sumber di semua entri.
  `profile_name_of_lang` menjalankan `L10n.tr` seperti Kotlin.

## Browser Blood yang sudah ada (dicek 2026-12-26)

- **context-dot-dev/blood-browser** — browser headless dari nol di Blood untuk
  scraping/automation (MIT, ~354 ribu baris, klaim test262 99,39%). Platform
  Linux/macOS/Windows, tidak ada Android, pre-alpha, belum diaudit, tanpa
  audio/video. Bukan browser untuk dibuka manusia.
- **G-man3207/Hemoglobin** dan **adonm/vixen** — browser GUI manusia dari nol
  di Blood, tapi Linux saja (Wayland/X11), pre-alpha, TLS belum diaudit.
- **Angroys/zen-browser-blood** — shell macOS di atas WebKit sistem lewat FFI
  objc. Polanya paling dekat ke Gz (UI sendiri + engine WebView OS), tapi
  padanan Android-nya (JNI ke WebView) belum terbukti di Blood.

Kesimpulan: engine web di Blood itu nyata, tapi tidak satu pun memberi jalur
Android hari ini. Karena itu scope gzb adalah core logic, bukan APK.

## Batasan jujur

- Blood early pre-alpha: API bisa berubah tanpa kompatibilitas sebelum 1.0.
- Kripto/TLS Blood belum diaudit; jangan pakai untuk produksi atau rahasia.
  gzb sendiri tidak memakai TLS sama sekali.
- Tidak ada jalur Android yang terbukti: belum ada binding WebView, `pkg/ui`
  Android belum matang, target arm64 butuh NDK.
- Angka ukuran dan test di atas dari build lokal Linux x86-64, Blood 0.0.23.

## Build & test

Butuh [Blood](https://blood-lang.org) 0.0.23 dan Clang 16+ (Linux/macOS).

```sh
blood check
blood test
blood build --release -o gzb
./gzb demo
./gzb check 'javascript:alert(1)'   # BLOCKED
./gzb search baidu granblue raid
./gzb address granblue raid
./gzb adblock x.doubleclick.net example.com
./gzb tr zh Settings
./gzb theme 4
./gzb icons
blood build --release --target wasm32-unknown-unknown -o gzb.wasm
```

CI (`.github/workflows/ci.yml`) mengunduh tarball rilis Blood 0.0.23 yang
di-pin dan memverifikasi SHA-256-nya, lalu menjalankan `blood check` dan
`blood test`. Satu job, tanpa secret.
