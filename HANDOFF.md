# mcloudfast: devir notu

Son güncelleme: 24 Aralık 2026

## Proje ne

mcloudfast, [Spotifast](https://github.com/crmne/spotifast) (Rust + egui ile
yazılmış native bir Spotify istemcisi) üzerine kurulu bir fork. Amacı
[mcloud](https://github.com/bulutakbulutt/mcloud) Spicetify temasını (Apple
Music görünümü) Spotifast'e native bir "arayüz stili" olarak taşımak. Hedef,
Spotify + Spicetify + mcloud ile sayfa sayfa birebir aynı görünüm.

Yeni kurulumda mcloud görünümü açık gelir. Değiştirmek için: **Ayarlar →
Appearance → Interface style**.

## Spotifast'ten ayrılan yerler

- **İsim:** `src/brand.rs`. Çeviriler upstream'deki gibi "Spotifast" der,
  `src/i18n.rs` gösterirken "mcloudfast" yapar. `.po` dosyalarına elle dokunma.
  Crate ve derlenen exe'nin adı `spotifast` kaldı, pakette `mcloudfast.exe` olur.
- **Klasörler:** `src/paths.rs`. İlk açılışta Spotifast'in ayarları kopyalanır,
  Spotifast'e dokunulmaz. Web API girişi bilerek kopyalanmaz: Spotify yenileme
  anahtarını değiştirebilir ve iki uygulamadan biri oturumdan düşebilir.
- **Güncelleyici:** `updates::ENABLED = false`. Kapalı kalmalı, yoksa
  Spotifast'in kendi sürümünü bizim yerimize kurar.
- **Yeni sürüm bildirimi:** `src/releases.rs`. Günde bir kez GitHub'daki
  sürümlerimize bakar. "Update" düğmesi kurulum betiğini çalıştırır.
- **Kurulum:** Windows için `install.ps1`, macOS ve Linux için `install.sh`.
  En yeni sürümdeki dosyayı indirir, aynı komut günceller. macOS'ta Spotifast'in
  kayıtlı anahtarları alınmaz, yoksa sistem kullanıcıya şifre sorar.
- **Sürüm çıkarma:** `mcloudfast-v0.18.0-beta.1` gibi bir etiket
  `mcloudfast-release.yml` iş akışını başlatır: üç sistem için derler, kurulum
  betiklerini dener ve taslak sürüm oluşturur. Beta adı `-beta.N` olmalı.
  `v*` etiketi atma, upstream'in `release.yml` dosyasını çalıştırır.

## Mac'te yapılacaklar: ilk beta (24 Aralık 2026)

GitHub'da boş Mac makinesi bulunamadığı için `mcloudfast-v0.18.0-beta.1`
yayınlanamadı. Windows ve Linux paketleri hazır, eksik olan macOS paketi.
Etiket doğru commit'te (`ef0b24dd`), taşımaya gerek yok.

**0. Önce bak, belki GitHub bitirmiştir.** Taslak sürüm görünüyorsa 1. adımdan
sonra 3. adımın sonundaki yayın komutuna geç.

```sh
gh auth status
gh release list --repo mcloudHQ/mcloudfast
```

**1. Derlemeden dene.** 24 Aralık gecesinin deneme paketi aynı uygulama kodudur.
Repo Mac'te zaten varsa klonlama, içinde `git pull --ff-only --tags` çalıştır:

```sh
git clone https://github.com/mcloudHQ/mcloudfast.git && cd mcloudfast
gh run download 51473816381 -n macos-universal -D target/trial
MCLOUDFAST_ARCHIVE=target/trial/mcloudfast-macos-universal.tar.gz sh install.sh
```

Bakılacaklar:
- [ ] Uygulama açılıyor, macOS "hasarlı" ya da "geliştirici doğrulanamadı" demiyor
- [ ] Spotifast'in ayarları gelmiş, Spotifast hâlâ açılıyor ve oturumu duruyor
- [ ] Giriş yapılıyor, kapatıp açınca oturum duruyor, sürekli şifre sorulmuyor
- [ ] Şarkı çalıyor (çalmazsa Ayarlar → Spotify Soloist), medya tuşları çalışıyor
- [ ] Cam player, açık ve koyu tema, sözler düzgün görünüyor
- [ ] Aynı komut uygulama açıkken de güncelliyor, `sh install.sh --uninstall` kaldırıyor

**2. Yayın paketini Mac'te derle.** Deneme paketi yayına konmaz: beta olduğunu
bilmez, sonraki betaları haber vermez.

```sh
git checkout mcloudfast-v0.18.0-beta.1
export MCLOUDFAST_RELEASE=0.18.0-beta.1
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --locked --target aarch64-apple-darwin
cargo build --release --locked --target x86_64-apple-darwin
mkdir -p target/dist target/files
lipo -create -output target/mcloudfast \
  target/aarch64-apple-darwin/release/spotifast \
  target/x86_64-apple-darwin/release/spotifast
bash packaging/macos/bundle.sh target/mcloudfast target/dist/mcloudfast.app "$MCLOUDFAST_RELEASE"
tar -czf target/files/mcloudfast-macos-universal.tar.gz -C target/dist mcloudfast.app
MCLOUDFAST_ARCHIVE=target/files/mcloudfast-macos-universal.tar.gz sh install.sh
```

**3. Diğer paketleri indir, taslağı oluştur, sonra yayınla.**

```sh
git checkout main
for name in windows-x64 linux-x64 linux-arm64; do
  gh run download 51562713979 -n "$name" -D target/files
done
ls target/files   # dört dosya olmalı
gh release create mcloudfast-v0.18.0-beta.1 target/files/* --draft --prerelease --verify-tag \
  --title "mcloudfast 0.18.0-beta.1" \
  --notes-file packaging/release-notes/mcloudfast-v0.18.0-beta.1.md
```

Taslağa bakıp yayınla (bu andan sonra herkes indirebilir). Taslağı GitHub
oluşturduysa notu boştur, bu komut onu da ekler:

```sh
gh release edit mcloudfast-v0.18.0-beta.1 --draft=false --prerelease \
  --notes-file packaging/release-notes/mcloudfast-v0.18.0-beta.1.md
```

Sonra README'deki kurulum komutunu bir kez gerçekten çalıştır ve bu bölümü sil.

## Repo

- `origin`: github.com/f0rknturkoglu/mcloudfast, artık github.com/mcloudHQ/mcloudfast
  adresine yönleniyor. Çalışma branch'i `main`.
- `upstream`: crmne/spotifast. Taban şu an **v0.18.0**. Geçmiş tek bir başlangıç
  commit'ine sıkıştırıldığı için güncelleme `git merge` ile değil, yama olarak
  gelir (bkz. "Upstream güncellemesi").
- Yerelde `backup/full-history` ve `backup/upstream-main` yedek branch'leri var.

### Upstream güncellemesi

1. `git fetch upstream --tags`
2. Eski taban ile yeni sürüm arasındaki farkı, çeviriler hariç yama yap:
   `git diff --binary <eski> <yeni> -- . ':!assets/i18n/*.po' ':!assets/i18n/spotifast.pot'`
3. `git apply --3way` ile uygula, çakışmaları çöz. Çakışmalar çoğunlukla
   `app.rs`, `ui/mod.rs`, `ui/lyrics.rs`, `ui/widgets.rs`, `session_reads.rs`.
4. Çeviriler: `update-translations.sh` çalıştır, sonra her dil için
   `msgmerge --compendium=<upstream .po>`. Çoğul metinler compendium'dan
   gelmeyebilir, onları elle aktar.
5. `#~` ile başlayan eski kayıtları temizle, script'i yeniden çalıştır.

Son taban: 0.17.1 → 0.18.0. Bir sonraki yamanın eski tabanı `v0.18.0`.

0.18.0 ile Spotifast'in menüleri ve şarkı tablosu fastframe-ui bileşenlerine
geçti. mcloud'un karşılıkları:

- **Menüler:** `widgets::menu(ctx)` ile açılır, `egui::Popup` + `menu_frame` ile
  değil. Görünüm `widgets::McloudMenuStyle`; `look::mcloud_look` onu bütün
  menülere verir. Kart ve satırların "…" butonu için `widgets::context_popup`.
- **Tablo:** `collection.rs` içinde `SongRows` + `SongTableStyle`. Başlıkları
  `paint_heading` çizer, araç çubuğunun altında kalan başlık
  `mcloud_stuck_header`.
- **Hücreler:** satırın parçaları `widgets.rs` içindeki `*_cell` fonksiyonları.

## Kod nerede

mcloud'a ait her şey `src/ui/mcloud/` altında. Spotifast'in kendi
dosyalarına sadece küçük dallanmalar eklendi, böylece upstream çakışmaları az kalıyor.

| Dosya | Ne yapıyor |
|---|---|
| `mod.rs` | `active(ctx)` bayrağı, kare başına renk durumu: `ink()`, `tone()`, `accent()`, `is_dark()` |
| `glass.rs` | Liquid glass: GPU paint callback (egui_glow). Tarif mcloud'un `theme.js` → `toolbarLens` (state `player`) kodundan alındı |
| `player.rs` | Yüzen player kapsülü (mcloud `#am-player` ölçüleri) |
| `sidebar.rs` | Apple Music sidebar'ı |
| `topbar.rs` | Üst çubuk (geri/ileri, ev, arama) |
| `pages.rs` | Albüm ve playlist başlığı, Shuffle/Play butonları |
| `artist.rs` | Sanatçı sayfası (başlık görseli, Top Songs ızgarası, raflar) |
| `mix.rs` | Mix kapakları: şerit, istasyon, gradient; adresten fotoğraf çözme |
| `now_playing.rs` | Şimdi Çalan: cam kart, kenar paneli, yalnızca panel |
| `search.rs` | Apple bölümleri, see-all sayfaları, öneri penceresi |
| `library.rs` | Kütüphane ızgarası, filtre, sıralama |
| `lyrics.rs` | Kelime kelime doldurma, Spicy Lyrics glow'u, satır ölçeği, ara noktaları — hem tam ekran hem sağ panel ortak |

Lyrics'e ait diğer dosyalar:

| Dosya | Ne yapıyor |
|---|---|
| `src/lyrics.rs` | Kaynak ayrıştırma (Spotify `color-lyrics`, LRC/enhanced LRC, LRCLIB), `pieces()` zamanları, yazarlar (`writers_from_credits`) |
| `src/ui/lyrics.rs` | Panel ve tam ekran çizimi, `painted_words()`, `writers_line()`, `repaint_for_lyrics()` |
| `src/player.rs` | `lyrics_json()` ve `track_credits_json()` (spclient) |
| `src/backend.rs` | Lirik + yazar akışı; önbellek `spotify-<id>.json` |

Spotifast'te kancaların olduğu yerler:

- **`ui/mod.rs`:** player ve sidebar seçimi, sanatçı rengi, header wash.
- **`collection.rs`:** `hero` ve `actions_row` fonksiyonları.
- **`artist.rs`:** sanatçı sayfası.
- **`topbar.rs`:** `search_box` ortak fonksiyonu.
- **`widgets.rs`:** kartlar, tablo başlığı ve satır çizgileri.
- **`home.rs`:** selamlama başlığı.
- **`theme.rs`:** `Palette::mcloud()` ve `Mcloud*` ikonları.
- **`settings.rs`:** `interface` ve `mcloud_glass` ayarları.
- **`session_reads.rs`:** `PageExtras.header_image`, sanatçı başlık görseli.

## Kurallar

- Ölçüleri tahminle değil, mcloud'un `user.css` ve `theme.js` dosyalarından al.
  mcloud reposu her seferinde yeniden klonlanabilir.
- Yeni her kullanıcı metni **16 dilin hepsine** çevrilmeli
  (`tests/localization.rs` eksik çeviriye izin vermiyor).
  - Önce `src/ui/mcloud/*` dosyasını `assets/i18n/POTFILES` listesine ekle.
  - Sonra `.github/scripts/update-translations.sh` çalıştır ve boş kalan
    `msgstr` alanlarını doldur.
  - `--check` ile doğrula. `cargo fmt` sonrasında satır referansları kaydığı
    için script'i bir kez daha çalıştırmak gerekiyor.
- egui context kilitleri reentrant değil: `ctx.data_mut(|d| …)` içinde başka
  bir `ctx.` çağrısı yapma; deadlock'a sokar. Değeri önce dışarıda oku.
- Kontroller:
  - `cargo fmt --all --check`
  - `cargo clippy --locked --all-targets --all-features -- -D warnings`
  - `cargo test --locked --all-targets`
  - çeviri script'i `--check` ile

## Karşılaştırma nasıl yapılıyor

- **Spotify tarafı:** `open -g spotify:<tür>:<id>` sayfayı arka planda açar.
  Pencere `screencapture -l <pencere-id>` ile yakalanır; pencere kimliği
  CoreGraphics'ten okunur (küçük bir Swift yardımcısıyla).
- **Spotifast tarafı:** `./target/debug/spotifast spotify:<tür>:<id>`,
  çalışan uygulamada aynı sayfayı açar.
- **Örnek veriyle:** `--demo --demo-show mcloud[,glass-full|glass-eco]
  --demo-page <sayfa> --demo-shot out.png` Spotify'a bağlanmadan görüntü alır.
- **Gerçek sayfa kimlikleri:** `~/Library/Caches/me.paolino.spotifast/`
  içindeki JSON dosyalarında.

## Durum

Özellik özellik gerçek durum [MCLOUD-GOREVLER.md](MCLOUD-GOREVLER.md) dosyasında.
Orada "Tamam", "Doğrula", "Kısmi" ve "Yapılamaz" ayrımı var; buraya kopyalanmaz.

**Yeni kod için kural:** mcloud görünümünde sabit beyaz kullanma. `mcloud::ink(alpha)`
ya da `palette.text.gamma_multiply(...)` yaz, yoksa light mode bozulur. Sanatçı
sayfası bilerek koyu kalır.

**`ui.add_space` tuzağı:** Negatif boşluk ya da `scope_builder` ile sayfanın
soluna taşan alan, üst `ui`'nin imlecini kaydırır ve sonraki her satır daha solda
başlar. Sola taşacak alan için `ui.new_child` + `advance_cursor_after_rect` kullan.

## Lyrics (2 Kasım 2026)

Sağ panel ve tam ekran aynı yolu kullanıyor (`ui/lyrics.rs` → `mcloud::lyrics`).

**Bitenler.**
- Kelime kelime dolum: kaynak kelime zamanı veriyorsa o (Spotify
  `SYLLABLE_SYNCED`, enhanced LRC `<mm:ss.xx>`), yoksa tahmin.
- Spicy Lyrics'in görselleri (kaynaktan alınan değerlerle):
  - glow: kelime eğrisi 0→0.15→0.6→1 (0→1→1→0), satır eğrisi 0→0.5→1;
    yarıçap satır 0.06–0.32 em, kelime 0.05–0.20 em; 4 halka × 12 kopya,
    kopya alpha 0.06; söylenmiş kelimede 0.28 iz; satırın son kelimesi ×1.5.
    Bloom sadece ışığın ulaştığı kelimelerle sınırlı.
  - pasif satırlar 0.95 ölçekte, söylenen satır yerine büyüyor
    (`words_drawn_from`); harfler yalnız iki boyutta çiziliyor, arası ölçekleniyor, satır yeniden
    sarılmıyor (test: `mcloud_lines_grow_into_place_without_rewrapping`).
  - tek şeritte süpürme: `EDGE = 0.55 em`, 16 şerit; ışık kelime
    boşluklarını kesintisiz geçiyor.
  - ara noktaları: `dot_state()` — 0.75→1.05→1 şişme, −0.12 em yükselme,
    dolumla birlikte 3 halkalı glow.
  - yazarlar: son satırın altında `Written by {names}`, 16 dilde.
- Tahmin modeli: kelimeler `karakter × 85 ms` tempoda dolar; satırın artan
  süresi **son kelimede tutulur** (nota tutma). Dar satırlarda kelimeler eşit
  sıkışır. Uzatılmış ünlü (`loooove`) daha ağır (`drawn_out()`).
- Düzeltilen hata: bir kelime tamamen söylendiğinde f32 glyph genişlik
  toplamı bir milyonluk kısa düşüp ışığı o kelimenin sonunda **kalıcı olarak**
  durduruyordu (`SLACK`), satırın kalanı hiç yanmıyordu.
- `Lyrics.writers` alanı Spotify `songWriters`'tan veya
  spclient `track-credits-view/v0/experimental/{id}/credits` yanıtından
  (`roleCredits`, önce `roleTitle`, yoksa ikinci rol) geliyor; lirik
  önbelleğiyle saklanıyor.
- Sağ panel oynarken kare istemiyordu (takılma); `repaint_for_lyrics()`
  artık kelime doldururken her kareyi, satır yanarken her kareyi, yoksa
  sıradaki satırı istiyor.

**Neden bazı parçalarda tutma kayıyor.** Kaynakta kelime zamanı yok:
önbellekteki 952 satırın tamamı `LINE_SYNCED`. Spotify kelime zamanı
verdiğinde (log: `spotify lyrics for <id> are SYLLABLE_SYNCED`) tutma doğru.
Aynı işi yapan eklentilerin kaynakları:
- Spicy Lyrics: `api.spicylyrics.org` (TTML, kendi sunucusu).
- Liquid Lyrics: Spicy API + `spclient…/color-lyrics/v2/track/`.
- Beautiful Lyrics: `beautiful-lyrics.socalifornian.live/lyrics/{id}`
  (kullanıcının Spotify token'ı ile kendi backend'i).
- Lyrics Plus: Musixmatch RichSync (`apic-appmobile.musixmatch.com`,
  `richsync_compact_type=words`, app token'ı).
Hiçbiri metinden/sesten çıkarmıyor; hepsi gerçek kelime zamanı verisi kullanıyor.
mcloudfast bu üçüncü taraf/hosted kaynaklara bağlanmıyor (repo kuralları:
hosted servis yok, bakım riski).

## Kalanlar

Sıradaki iş gerçek hesapla gezinti, liste `MCLOUD-GOREVLER.md` başında.

Şimdi Çalan paneli (`mcloud/now_playing.rs`): cam kart ya da kenara yapışık;
kapak, kayan başlık, yıldız, "…" ve altında sözler. Ayarlar: stil, arka plan,
sözler, yalnızca panel.

Lyrics'te kalanlar:
- **Harf dalgası** (`RefreshedEmphasis`): harf başına ölçek, tam hali harf harf galley ister.
- **Duet / arka vokal:** Spotify `color-lyrics` bu veriyi vermiyor. TTML'de `ttm:agent` var, okunmuyor.
- **Romanizasyon:** Japonca/Korece dönüşüm. Büyük iş, sözlük gerekir.
- **Gerçek blur:** Şimdilik uzaklığa göre opaklıkla taklit ediliyor.
- **Üçüncü taraf söz kaynağı:** ToS ve kırılganlık nedeniyle varsayılan yapılmadı.

Yapılabilir, henüz yapılmadı:
- Browse tür sayfası: kategori görselleri `browseAll` ile geliyor, tile tıklaması hâlâ aramaya gidiyor; Spotify'ın sayfası `browsePage` sorgusunda.
- Uyku zamanlayıcısı: Spotify'ın menüsünde var, burada yok.

Web API izin vermediği için yapılamayanlar:
- Aramadaki "Featuring X" rafı (Spotify'ın editoryal listeleri).
- Liked Songs tür çipleri: sanatçı türleri geliştirici uygulamasına gelmiyor;
  tür gelirse çipler kendiliğinden görünür.

Not: Kullanıcının Spotify'ındaki mcloud eski bir sürüm (ⓘ yok). Karşılaştırmada
fark görülürse önce güncel repoya bak.

## Bilinen durumlar

- Lirik testleri `--features demo` ister
  (`cargo test --features demo --lib lyrics::tests`). `cargo test` demo'suz
  derlerse `target/debug/spotifast` da demo'suz kalır; görüntü almadan önce
  `cargo build --features demo` çalıştır.
- Kullanıcı CI beklemek istemiyor, kontroller lokalde yapılır.
- Lyrics yazarları resmî olmayan `track-credits-view` uç noktasından geliyor;
  ayrıştırma rol başlığına, o yoksa ikinci role bakıyor. Yanıt değişirse
  log'da `spotify credits unavailable` görünür.
- Kullanıcının Spotify geliştirici uygulamasının kotası doldu ("Development
  Mode quota is exhausted"). Bu yüzden diskografi gelmiyor; sanatçı
  sayfasında Latest Release ve albüm rafları boş görünüyor. Kod tarafında
  sorun yok.
- Liquid glass referansı: github.com/emribilemir/liquid-glass-research
- Uygulama, `cargo test` ile aynı anda açılırsa macOS anahtar zinciri geç
  yanıt verebilir ve giriş ekranı çıkar ("system credential store did not
  respond"). Testler bitince yeniden açmak yetiyor; oturum silinmiyor.
- Ekran yakalamada Spotify ve Spotifast pencere genişlikleri eşit olmalı:
  mcloud'un boşlukları ve kenar çubuğu pencere genişliğine göre değişiyor.
