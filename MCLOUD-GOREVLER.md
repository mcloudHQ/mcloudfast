# mcloud'dan mcloudfast'a görevler

Son güncelleme: 24 Aralık 2026. Kaynak: mcloud `main` (`c520d2b`), Spotifast tabanı `v0.18.0`.

Bu dosya her mcloud özelliğinin mcloudfast'teki gerçek durumunu tutar. Eski
sürümde 42 maddenin hepsi "Tamamlandı" yazıyordu, oysa bazıları eksikti. O
yüzden artık dört durum var, ve bir maddenin durumu kanıta göre yazılır.

**Durumlar:**
- **Tamam:** Kod var, testi var ya da demo görüntüsünde görüldü.
- **Doğrula:** Kod var, ama gerçek veriyle ya da elle denenmedi.
- **Kısmi:** Bir kısmı var, eksiği yazılı.
- **Yapılamaz:** Sebebi yazılı. Kullanılan kütüphane ya da API izin vermiyor.

**Çalışma şekli**
- Ölçüleri tahminle değil, mcloud'un `user.css` ve `theme.js` dosyalarından al.
- Karar vermeden önce ölç. Hız sorunlarında sebebi tahmin etme.
- Ekran görüntüleri koyu modda alınır, konu light mode değilse.
- Kontroller tıklandığı anda durum değiştirir. İstek sonra gelir.
- "Tamam" yazmadan önce görüntüyle ya da testle doğrula.

## Hemen yapılacak

Yeni işlerin hiçbiri henüz gerçek hesapla denenmedi. Bu tur önce gelir:

- [ ] Gerçek hesapla gezinti: ana sayfa, arama, see-all, Daily Mix kapakları,
      What's New, klasörler, Now Playing, sanatçı sayfası.
- [ ] Web API kotası: dolu ise sayfalama durur, sanatçı mix'leri gradient'e düşer.
- [ ] Windows ve Linux'ta cam ve light mode.
- [ ] `EnableTransparency` okuması Windows'ta çalışıyor mu (kod derlenmedi).

## A. Hız ve akıcılık

| # | Madde | Durum |
|---|---|---|
| 1 | Sanatçı önbelleği ve hover ile ön yükleme | Doğrula |
| 2 | Başlık görselinin en küçük uygun kaynağı | Tamam |
| 3 | Geri/ileri geçişte titreme yok | Doğrula |
| 4 | Gereksiz yeniden çizim yok | Doğrula: raf snap'i düzeltildi, boşta CPU ölçülmedi |
| 5 | Lyrics'te Balanced cam maliyeti | Doğrula: GPU ölçülmedi |

## B. Sanatçı sayfası

| # | Madde | Durum |
|---|---|---|
| 6 | Genişliğe göre düzen | Tamam |
| 7 | Başlık görselinde siyah bant kırpma | Tamam |
| 8 | Başlıkta blur ve renge geçiş | Tamam |
| 9 | Sanatçı rengi, sidebar karışımı | Tamam |
| 10 | Hakkında kartında kaydırma | Doğrula |
| 11 | Takip yıldızı ve toast | Doğrula |
| 43 | Compilations rafı | Tamam |
| 44 | Artist Playlists rafı | Doğrula: gerçek yanıtla karşılaştırılmadı |
| 45 | Upcoming Concerts bölümü ve başlık etiketi | Doğrula: alanlar mcloud kodundan |
| 46 | Sayfa sonunda About bölümü | Doğrula |

## C. Albüm ve playlist sayfaları

| # | Madde | Durum |
|---|---|---|
| 12 | Başlık ölçüleri | Tamam |
| 13 | Parça satırları | Tamam |
| 14 | Yıldız butonu | Tamam |
| 15 | Numara, renk ve başlık ayarları | Tamam |
| 16 | Çalan parça göstergesi | Tamam |
| 17 | Dar alanda aksiyon satırı | Doğrula |
| 18 | Kaydırınca çıkan başlık çubuğu | Doğrula |
| 19 | Yazı görünümü | Doğrula: Music ile yan yana bakılmadı |
| 47 | Kaydırınca yapışan sütun başlığı | Doğrula |
| 48 | Tek ℗ satırı | Tamam |
| 49 | Hide için Apple'ın eksi ikonu | Tamam |
| 50 | "More releases" butonu (#121) | Yapılamaz: Spotify'ın kendi öğesi, bizde "More by" rafı var |

## D. Fotoğraflı başlıklar ve mix kapakları

| # | Madde | Durum |
|---|---|---|
| 20 | Fotoğraf rengi | Tamam |
| 39 | Şerit, istasyon, gradient kapaklar | Doğrula: gerçek Spotify adresleriyle denenmedi |
| 51 | Fotoğraflı playlist kapakla açılır | Tamam |
| 52 | `photoHeaders` kapalıyken üstte fotoğraf | Doğrula: sadece mix'lerde, editoryal listelerde foto verisi yok |
| 53 | "About recommendations" bağlantısı | Yapılamaz: Spotify'ın kendi öğesi |

## E. Sidebar

| # | Madde | Durum |
|---|---|---|
| 21 | Show All / Show Less, kaydırma, satır hareketi | Doğrula |
| 22 | Son çalınan listenin güncellenmesi | Doğrula |
| 23 | "+" ile yerinde playlist | Tamam |
| 23b | Yeni Klasör | Yapılamaz: librespot klasörleri sadece okur |
| 24 | Ölçüler ve yapı, SF Regular satırlar | Tamam |
| 25 | Hesap satırı | Tamam |
| 54 | Klasörlerin gösterimi | Doğrula: klasör sayfası yok, yerinde açılır |
| 55 | Pin ikonu | Kısmi: pinler yerel, Spotify ile paylaşılamaz |
| 56 | Kenara çift tıkla genişliği sıfırla | Doğrula |
| 57 | Son liste sayısı, gösterilen listeler | Tamam |

## F. Arama

| # | Madde | Durum |
|---|---|---|
| 26 | Öneri penceresi | Doğrula |
| 27 | Arama alanı | Tamam |
| 28 | Kütüphane filtresi ve sıralama | Tamam |
| 58 | Apple bölümleri ve see-all (#126) | Doğrula: sayfalama gerçek API'yi görmedi |
| 59 | Top Results sırası | Kısmi: Web API alaka sırası vermiyor, sanatçı ve türler sırayla |
| 60 | Eski sonuçların ekranda kalması | Tamam |
| 61 | Audiobooks | Doğrula: her ülkede yok, gelmezse bölüm çıkmaz |
| 62 | Profiles ve Genres | Yapılamaz: Web API arama türü olarak sunmuyor |

## G. Menüler, paneller, bildirimler

| # | Madde | Durum |
|---|---|---|
| 29 | Menülere cam | Doğrula |
| 30 | Sağ tık menüsü | Doğrula |
| 31 | Player menüleri, ses kapsülü | Doğrula |
| 32 | Sağ panel camı | Doğrula |
| 33 | Toast | Doğrula |
| 41 | Now Playing: kart, panel, yalnızca panel, arka plan | Doğrula: "yalnızca panel" sadece görüntüde bakıldı |
| 63 | Hareketli kapak (`npArt`) | Yapılamaz: egui'de video çözücü yok, Apple seçeneği üçüncü taraf dizine bağlanıyor |
| 64 | Spicy Lyrics kaynağı (`npLyricsSource`) | Yapılamaz: Spicetify eklentisi |
| 65 | Player'dan şarkı ve albüm sürükleme, kütüphane kartı | Doğrula: elle denenmedi |
| 66 | Player'dan sanatçı sürükleme | Yapılamaz: bizde sanatçı bırakılacak hedef yok |
| 67 | Dönen rakamlar | Doğrula |
| 68 | Şarkı önizlemeleri (`previewMaterial`) | Yapılamaz: Spotify'ın watch feed'i, video gerekir |

## H. Cam

| # | Madde | Durum |
|---|---|---|
| 34 | Kenar örnekleme | Doğrula |
| 35 | Toolbar hover, yay, parıltı | Doğrula |
| 36 | Saydamlığı azalt | Kısmi: macOS tamam, Windows kodu derlenmedi |
| 37 | Dithering | Tamam |

## I. Ana sayfa ve diğerleri

| # | Madde | Durum |
|---|---|---|
| 38 | Raf hizası, kırpma, snap, oklar | Doğrula: oka tıklama denenmedi |
| 38b | Rafların sidebar altından kayması | Yapılamaz: mcloud'da da yok |
| 40 | Light mode | Doğrula: demo sayfalarında bakıldı |
| 42 | Playlist filtreleri, menü veya buton | Tamam |
| 69 | Ana sayfa kısayolları ve kartlar (#125) | Tamam |
| 70 | Browse ölçüleri | Tamam |
| 71 | What's New kartları (#128) | Doğrula |
| 72 | What's New Music/Podcast seçimi | Kısmi: istek yalnız albüm alıyor, podcast değeri denenmeden eklenmedi |
| 73 | Kategori görselleri | Doğrula: `browseAll` ile duotone (tıklama hâlâ aramaya gidiyor, tür sayfası yok) |
| 73b | Liked tür çipleri | Yapılamaz: Web API vermiyor |

## J. Sözler

| # | Madde | Durum |
|---|---|---|
| 74 | Uzaklığa göre soluklaşma | Kısmi: gerçek blur değil, opaklık |
| 75 | TTML yan dosyası | Tamam: parser testli, gerçek dosyayla denenmedi |
| 76 | Harf dalgası | Yapılmadı: harf harf galley ister, karar bekliyor |
| 77 | Duet hizalaması | Yapılamaz: Spotify verisi taşımıyor |
| 78 | Romanizasyon | Yapılmadı: Japonca sözlük gerektirir |

## Gelen kutusu

mcloud'da yeni çıkanlar. `.github/workflows/mcloud-sync.yml` her gün bakar ve
yeni kayıtları buraya ekleyip `main`'e commit eder. Sadece bu dosyaya, sadece
aşağıdaki iki işaretin arasına yazar; işaretleri silme.
Eklenenler: mcloud `main`'e merge edilen PR'lar, tamamlanıp kapanan issue'lar
ve PR'sız `STATUS.md` commit'leri.

Her kaydı yukarıdaki tablolara işle, sonra buradan sil. "tema dosyası yok"
yazan kayıtlar (CI, kurulum, Pages) çoğunlukla mcloudfast'ı ilgilendirmez.
Spicetify'a özgü olanlar (`hashed class`, `Spicetify bindings`) da öyle.

<!-- mcloud-sync:start since=2026-12-24T11:36:28Z -->
- 2026-11-06 · [PR #164](https://github.com/mcloudHQ/mcloud/pull/164): Home: every card's text starts level under the artwork, one-line titles (#163) (STATUS.md değişti)
- 2026-11-06 · [Issue #163](https://github.com/mcloudHQ/mcloud/issues/163): Inconsistent spacing and text alignment on homepage cards
- 2026-11-06 · [PR #166](https://github.com/mcloudHQ/mcloud/pull/166): Artist and search shelves: the arrows show on hover, as circles of Home's glass (#165) (STATUS.md değişti)
- 2026-11-06 · [Issue #165](https://github.com/mcloudHQ/mcloud/issues/165): Carousel arrows are invisible in artists page
- 2026-11-06 · [PR #168](https://github.com/mcloudHQ/mcloud/pull/168): Search: the shortcut hint at the field's end in flat keys, Follow a capsule (#161) (STATUS.md değişti)
- 2026-11-06 · [Issue #161](https://github.com/mcloudHQ/mcloud/issues/161): Improve search suggestion buttons and keyboard shortcut styling
- 2026-11-06 · [PR #162](https://github.com/mcloudHQ/mcloud/pull/162): Song previews: everything fits the card, a smaller card, Apple's explicit mark (#151) (STATUS.md değişti)
- 2026-11-06 · [PR #169](https://github.com/mcloudHQ/mcloud/pull/169): Play pill: no fade from Spotify's red when a playlist opens
- 2026-11-06 · [PR #170](https://github.com/mcloudHQ/mcloud/pull/170): Mix covers: the band as Apple's Essentials, measured (#160) (STATUS.md değişti)
- 2026-11-06 · [Issue #160](https://github.com/mcloudHQ/mcloud/issues/160): Apple music mix cover titles are not centered
- 2026-11-06 · [PR #158](https://github.com/mcloudHQ/mcloud/pull/158): Now Playing sidebar: blended and compact artwork, the explicit mark (#153) (STATUS.md değişti)
- 2026-11-06 · [Issue #153](https://github.com/mcloudHQ/mcloud/issues/153): Redesign sidebar player with the latest ios 27 style
- 2026-11-06 · [PR #159](https://github.com/mcloudHQ/mcloud/pull/159): Scrolling: :has() rules name their last compound, a narrower restyle (#137) (STATUS.md değişti)
- 2026-11-07 · [PR #171](https://github.com/mcloudHQ/mcloud/pull/171): Now Playing: say where Spicy's Animated Background setting lives
- 2026-11-07 · [Issue #151](https://github.com/mcloudHQ/mcloud/issues/151): Inconsistent layout and spacing in song preview on smaller windows
- 2026-11-07 · [Issue #133](https://github.com/mcloudHQ/mcloud/issues/133): Recently played section in queue feels laggy
- 2026-11-07 · [Issue #137](https://github.com/mcloudHQ/mcloud/issues/137): Scrolling Performance Feels Laggy (Low FPS)
- 2026-11-07 · [PR #172](https://github.com/mcloudHQ/mcloud/pull/172): Browse all: find the genre grid by data-am-genres, not its class (#167) (STATUS.md değişti)
- 2026-11-07 · [Issue #167](https://github.com/mcloudHQ/mcloud/issues/167): Browse All Apple Music duotone covers flash briefly then disappear
- 2026-11-07 · [PR #173](https://github.com/mcloudHQ/mcloud/pull/173): Windows light mode: dark capsules under the caption buttons and the "…" (#150)
- 2026-11-07 · [Issue #150](https://github.com/mcloudHQ/mcloud/issues/150): Light mode on Windows: window controls and the three-dot menu are invisible
- 2026-11-07 · [PR #174](https://github.com/mcloudHQ/mcloud/pull/174): Glass: compute the pre-blur and thin lines once per frame (#137) (STATUS.md değişti)
- 2026-11-07 · [PR #177](https://github.com/mcloudHQ/mcloud/pull/177): Album colour: a vivid Full, plus Solid and Apple Music fills (#175)
- 2026-11-08 · [PR #185](https://github.com/mcloudHQ/mcloud/pull/185): Album pages: room above the player at the bottom
- 2026-11-08 · [Issue #184](https://github.com/mcloudHQ/mcloud/issues/184): Bottom Player Overlaps Content on Album Pages
- 2026-11-08 · [PR #180](https://github.com/mcloudHQ/mcloud/pull/180): Artist page: fallback icon for artists without a photo
- 2026-11-08 · [Issue #178](https://github.com/mcloudHQ/mcloud/issues/178): Missing artist fallback icon
- 2026-11-08 · [PR #191](https://github.com/mcloudHQ/mcloud/pull/191): Search results over the Now Playing pane (#181)
- 2026-11-08 · [PR #193](https://github.com/mcloudHQ/mcloud/pull/193): For #182: Now Playing docked, no strip above the artwork
- 2026-11-08 · [PR #189](https://github.com/mcloudHQ/mcloud/pull/189): For #183: no accent step before the album colour on Play and Shuffle
- 2026-11-08 · [PR #188](https://github.com/mcloudHQ/mcloud/pull/188): Keep class-substring selectors off the class-change path (#137) (STATUS.md değişti)
- 2026-11-08 · [PR #186](https://github.com/mcloudHQ/mcloud/pull/186): Home cards: fix corners and shadow (#176)
- 2026-11-08 · [Issue #176](https://github.com/mcloudHQ/mcloud/issues/176): Cover art double rounded corners and harsh drop shadows on homepage
- 2026-11-08 · [PR #196](https://github.com/mcloudHQ/mcloud/pull/196): Song preview over the Now Playing pane (#195)
- 2026-11-08 · [PR #192](https://github.com/mcloudHQ/mcloud/pull/192): Clean album list: featured artists shown, hidden or in the title (#187) (STATUS.md değişti)
- 2026-11-08 · [PR #197](https://github.com/mcloudHQ/mcloud/pull/197): Home: mix covers named on the big cards and shortcuts, Apple's star (#194)
- 2026-11-08 · [PR #198](https://github.com/mcloudHQ/mcloud/pull/198): Now Playing: controls at the bottom, Playing Next in the pane (#182)
- 2026-11-08 · [PR #201](https://github.com/mcloudHQ/mcloud/pull/201): Liked Songs: Music's Favourite Songs cover, a star for Recents' added mark
- 2026-11-08 · [Issue #181](https://github.com/mcloudHQ/mcloud/issues/181): Now Playing artwork draws over the search dropdown
- 2026-11-08 · [Issue #183](https://github.com/mcloudHQ/mcloud/issues/183): Album colour: the play button flashes red before the album's colour
- 2026-11-08 · [Issue #187](https://github.com/mcloudHQ/mcloud/issues/187): Clean album track list: option to hide featured artists
- 2026-11-08 · [Issue #194](https://github.com/mcloudHQ/mcloud/issues/194): Apple Music mix cover text missing in "Made for you" section
- 2026-11-08 · [Issue #195](https://github.com/mcloudHQ/mcloud/issues/195): Blended artwork background overlaps song preview modal
- 2026-11-08 · [PR #203](https://github.com/mcloudHQ/mcloud/pull/203): Toolbar glass: Liquid Glass off keeps it; Home centred in its circle
- 2026-11-08 · [PR #190](https://github.com/mcloudHQ/mcloud/pull/190): Settings: a System Settings window, and settings where they act (#179)
- 2026-11-08 · [Issue #179](https://github.com/mcloudHQ/mcloud/issues/179): Cramped options in settings modal
- 2026-11-08 · [PR #204](https://github.com/mcloudHQ/mcloud/pull/204): README: shorter and up to date, with the org logo (tema dosyası yok)
- 2026-11-09 · [PR #207](https://github.com/mcloudHQ/mcloud/pull/207): Glass for Encore's inline tooltips ("New release from" card, #199)
- 2026-11-09 · [PR #209](https://github.com/mcloudHQ/mcloud/pull/209): Now Playing: Spicy Lyrics instead of the player, and a width setting (#182) (STATUS.md değişti)
- 2026-11-09 · [PR #205](https://github.com/mcloudHQ/mcloud/pull/205): Menus: no "New playlist" inside a folder's submenu in Add to playlist (#202)
- 2026-11-09 · [PR #208](https://github.com/mcloudHQ/mcloud/pull/208): Home: "New release from" card as Music's Latest Release (#199)
- 2026-11-09 · [Issue #199](https://github.com/mcloudHQ/mcloud/issues/199): Redesign "New release from" card
- 2026-11-09 · [PR #206](https://github.com/mcloudHQ/mcloud/pull/206): Windows: macOS traffic lights in place of the caption buttons (#200) (STATUS.md değişti)
- 2026-11-09 · [PR #211](https://github.com/mcloudHQ/mcloud/pull/211): Playing Next: song menu on right-click, History above it, lighter rows (#210)
- 2026-11-09 · [Issue #210](https://github.com/mcloudHQ/mcloud/issues/210): \[Feature Request\] Context menu for songs and recently played list in embedded queue view
- 2026-11-09 · [PR #212](https://github.com/mcloudHQ/mcloud/pull/212): Now Playing: larger lyrics under the artwork (#182)
- 2026-11-15 · [PR #220](https://github.com/mcloudHQ/mcloud/pull/220): Windows: left traffic lights keep their clicks, lights under modals, Apple-like light glow
- 2026-11-15 · [Issue #214](https://github.com/mcloudHQ/mcloud/issues/214): macos traffic lights
- 2026-11-15 · [Issue #216](https://github.com/mcloudHQ/mcloud/issues/216): macOS traffic light controls overlap above the settings modal
- 2026-11-15 · [PR #222](https://github.com/mcloudHQ/mcloud/pull/222): Now Playing: drag to reorder Playing Next, layout on Spicy's page, Canvas in the cover (#182) (STATUS.md değişti)
- 2026-11-15 · [PR #223](https://github.com/mcloudHQ/mcloud/pull/223): Mix covers: whole descenders (#215), covers in search suggestions (#218) (STATUS.md değişti)
- 2026-11-15 · [Issue #215](https://github.com/mcloudHQ/mcloud/issues/215): Home: mix cover names lose their descenders (g, p, y) on gradient covers
- 2026-11-15 · [Issue #218](https://github.com/mcloudHQ/mcloud/issues/218): \[Bug Report\] Apple Music mix and radio covers revert to default Spotify covers in search suggestions
- 2026-11-15 · [PR #221](https://github.com/mcloudHQ/mcloud/pull/221): Windows verification: docked toolbar, Ctrl+Alt+, on Turkish Q, carousel glass with Spicy (STATUS.md değişti)
- 2026-11-15 · [PR #224](https://github.com/mcloudHQ/mcloud/pull/224): Window buttons: Windows 11's buttons drawn by mcloud, as an option (#200)
- 2026-11-15 · [PR #225](https://github.com/mcloudHQ/mcloud/pull/225): Artist stations as Apple's "& Similar Artists" covers (#219) (STATUS.md değişti)
- 2026-11-15 · [Issue #219](https://github.com/mcloudHQ/mcloud/issues/219): \[Feature Request\] Redesign "... Radio" covers to match Apple Music's "Similar Artists" station style
- 2026-11-15 · [PR #226](https://github.com/mcloudHQ/mcloud/pull/226): Settings: Light glass, Reduce motion and Optimized mode (#217) (STATUS.md değişti)
- 2026-11-15 · [Issue #217](https://github.com/mcloudHQ/mcloud/issues/217): \[Feature Request\] Add an "Optimized Mode" / Performance Settings to reduce CPU and RAM usage
- 2026-11-15 · [Issue #200](https://github.com/mcloudHQ/mcloud/issues/200): \[Feature Request\] macOS-style window controls (traffic lights) for Windows
- 2026-11-18 · [PR #227](https://github.com/mcloudHQ/mcloud/pull/227): Menus on Spotify 1.3.10's Encore menus; Spicy panel corner square (STATUS.md değişti)
- 2026-11-20 · [PR #234](https://github.com/mcloudHQ/mcloud/pull/234): Search suggestions, song stations, alerts and Edit details (#229, #231, #232, #233)
- 2026-11-20 · [Issue #231](https://github.com/mcloudHQ/mcloud/issues/231): \[Bug Report\] Search suggestions dropdown stays open after clicking a result immediately
- 2026-11-20 · [Issue #229](https://github.com/mcloudHQ/mcloud/issues/229): \[Bug Report\] Song and genre radios still use the older single-circle cover style
- 2026-11-20 · [Issue #233](https://github.com/mcloudHQ/mcloud/issues/233): \[Feature Request\] Restyle delete confirmation popups to match Apple Music's alert dialogs
- 2026-11-20 · [Issue #232](https://github.com/mcloudHQ/mcloud/issues/232): \[Feature Request\] Redesign the playlist "Edit details" popup to match Apple Music's "Edit Playlist" modal
- 2026-11-20 · [Issue #182](https://github.com/mcloudHQ/mcloud/issues/182): \[Feature Request\] Improved Now Playing sidebar layout, queue integration, and resizing
- 2026-11-20 · [PR #235](https://github.com/mcloudHQ/mcloud/pull/235): Compact album rows: Music's 48px on albums of up to 50 rows (#175)
- 2026-11-20 · [Issue #175](https://github.com/mcloudHQ/mcloud/issues/175): \[Feature Request\] Enhance Album Accent Colours
- 2026-11-20 · [PR #237](https://github.com/mcloudHQ/mcloud/pull/237): Account menu: Your Updates rows fixed, and an icon on every row (#236)
- 2026-11-20 · [Issue #236](https://github.com/mcloudHQ/mcloud/issues/236): \[Bug Report\] "Your Updates" rows overlap in the account menu on Spotify 1.3.10
- 2026-11-21 · [PR #243](https://github.com/mcloudHQ/mcloud/pull/243): Smoke: fix the flaky search results and menu glass checks (tema dosyası yok)
- 2026-11-21 · [PR #240](https://github.com/mcloudHQ/mcloud/pull/240): Local Files in the sidebar and All Playlists, and local tracks' links (#239)
- 2026-11-21 · [Issue #239](https://github.com/mcloudHQ/mcloud/issues/239): Local Files aren't appearing
- 2026-11-21 · [PR #241](https://github.com/mcloudHQ/mcloud/pull/241): This Is covers, explicit marks and the More by heading (#228, #238)
- 2026-11-21 · [PR #244](https://github.com/mcloudHQ/mcloud/pull/244): Explicit albums on cards and suggestions by glass mode (#238); "… Essentials" and the moving cover name (#228)
- 2026-11-21 · [PR #242](https://github.com/mcloudHQ/mcloud/pull/242): Discography list view as album pages (#230)
- 2026-11-21 · [PR #245](https://github.com/mcloudHQ/mcloud/pull/245): Settings window: macOS traffic lights instead of the round close button
- 2026-11-21 · [Issue #238](https://github.com/mcloudHQ/mcloud/issues/238): \[Feature Request\] Consistent Apple Music explicit badge styling and placement across albums and search
- 2026-11-23 · [PR #247](https://github.com/mcloudHQ/mcloud/pull/247): Encore submenus: drop Spotify's drop-shadow filter so the glass sees the page (#246)
- 2026-11-23 · [Issue #246](https://github.com/mcloudHQ/mcloud/issues/246): \[Bug Report\] Spotify's submenus are a flat grey box in light mode (Move to folder)
- 2026-11-23 · [PR #249](https://github.com/mcloudHQ/mcloud/pull/249): Long Encore submenus: count their height in the theme's rows (#248)
- 2026-11-23 · [Issue #248](https://github.com/mcloudHQ/mcloud/issues/248): \[Bug Report\] Long submenus (Add to playlist, Move to folder) leave empty space under their rows on Spotify 1.3.10
- 2026-11-29 · [PR #252](https://github.com/mcloudHQ/mcloud/pull/252): Smoke: make two checks pass on Windows (#217 marquee wait, #75 sub-pixel tops) (tema dosyası yok)
- 2026-11-29 · [PR #251](https://github.com/mcloudHQ/mcloud/pull/251): Song Suggestions card for Recommended and Find more (#250) (STATUS.md değişti)
- 2026-11-29 · [Issue #250](https://github.com/mcloudHQ/mcloud/issues/250): \[Feature Request\] Redesign playlist sections to match Apple Music's Song Suggestions
- 2026-12-06 · [Issue #253](https://github.com/mcloudHQ/mcloud/issues/253): double search icon
- 2026-12-11 · [PR #255](https://github.com/mcloudHQ/mcloud/pull/255): Artwork can open Spicy Lyrics' Cinema View instead of full screen (#254)
- 2026-12-11 · [Issue #254](https://github.com/mcloudHQ/mcloud/issues/254): Could you add another setting option so that Cinema View doesn’t enter fullscreen mode by default?
- 2026-12-11 · [PR #256](https://github.com/mcloudHQ/mcloud/pull/256): README: tour video and a GIF of the floating player (tema dosyası yok)
- 2026-12-12 · [Issue #257](https://github.com/mcloudHQ/mcloud/issues/257): A bug
- 2026-12-14 · [PR #258](https://github.com/mcloudHQ/mcloud/pull/258): Spotify menus: find them by role, not by where they mount
- 2026-12-14 · [PR #259](https://github.com/mcloudHQ/mcloud/pull/259): Photoless artist circles: no white dots on the edge
- 2026-12-14 · [PR #260](https://github.com/mcloudHQ/mcloud/pull/260): Podcasts: video in Now Playing, Apple Podcasts pages and controls, transcripts
- 2026-12-14 · [PR #261](https://github.com/mcloudHQ/mcloud/pull/261): Version 2.10
- 2026-12-16 · [PR #262](https://github.com/mcloudHQ/mcloud/pull/262): Windows: respect close-to-tray setting on custom close buttons (STATUS.md değişti)
- 2026-12-18 · [PR #265](https://github.com/mcloudHQ/mcloud/pull/265): Version 2.11: What's New, a Monochrome accent, podcast page fixes, Recents covers and repeat one (#263, #264)
- 2026-12-18 · [Issue #263](https://github.com/mcloudHQ/mcloud/issues/263): \[Bug Report\] Custom mix playlist covers stretch and break the layout on the Recents page
- 2026-12-18 · [Issue #264](https://github.com/mcloudHQ/mcloud/issues/264): Repeat button indistinguishable between single repeat and loop
- 2026-12-19 · [PR #267](https://github.com/mcloudHQ/mcloud/pull/267): Windows: mcloud's window buttons hide in full screen (#266)
- 2026-12-19 · [Issue #266](https://github.com/mcloudHQ/mcloud/issues/266): Visible Windows Controls in Fullscreen
- 2026-12-23 · [PR #268](https://github.com/mcloudHQ/mcloud/pull/268): Right-click menu: bring back the icons missing from Share and other rows (STATUS.md değişti)
- 2026-12-23 · [PR #269](https://github.com/mcloudHQ/mcloud/pull/269): Edit details keeps its layout when Spotify shows a message
<!-- mcloud-sync:end -->
