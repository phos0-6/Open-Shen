@AGENTS.md
@AGENTS.local.md

<!--
  Yukarıdaki iki satır upstream'den geliyor; silme. Projenin bağlayıcı kuralları AGENTS.md'de.
  Aşağısı bizim fork'umuza ait çalışma hafızası. Upstream ile birleştirirken (merge) bu bölümü koru.
-->

# Fork hafızası (Open Shen + bizim geliştirmelerimiz)

Bu bölüm, kullanıcıyla birlikte yürüttüğümüz çalışmanın kalıcı hafızasıdır. Yeni bir sohbet
açıldığında önce bunu oku, sonra "Özel geliştirmelerimiz" ve "Değişiklik günlüğü" bölümlerinden
kaldığımız yeri bul. Kullanıcıyla Türkçe konuş; depoya yazılan her şey (kod, yorum, commit,
`INDEX.md`, `docs/`) upstream kuralları gereği İngilizce kalır. Bu dosya istisnadır.

## Depolar ve akış

- Bizim fork'umuz: `https://github.com/phos0-6/Open-Shen` (kullanıcının hesabı `phos0-6`).
- Asıl proje (upstream): `https://github.com/KingRainbow44/Open-Shen`.
- Dallar:
  - `main`: upstream'in kopyası, özel değişiklik içermez.
  - `work/current-state`: **bütün özel geliştirmelerimiz burada.** Çalışmaya bu daldan devam et.
- Yeni sohbette:
  `git clone https://github.com/phos0-6/Open-Shen.git && cd Open-Shen && git checkout work/current-state`,
  sonra bu dosyayı oku ve `git log --oneline main..HEAD` ile bizim commit'lerimizi gör.
  Özel değişikliklerin tam farkı: `git diff main...work/current-state`.
- Upstream'i almak: `git remote add upstream https://github.com/KingRainbow44/Open-Shen.git`,
  `git fetch upstream`, önce `main`'i güncelle, sonra `work/current-state`'e merge et.
  Çakışma çoğunlukla bizim dokunduğumuz dosyalarda ve `INDEX.md`'lerde çıkar; aşağıdaki
  "Dokunduğumuz dosyalar" listesine bak.
- Commit/push yalnızca kullanıcı isteyince. Commit biçimi `.claude/rules/commits.md`
  (`<type>(<scope>): <açıklama>`, scope = crate adı, ör. `fix(player-core): ...`).
- Her değişiklikten sonra bu dosyanın "Değişiklik günlüğü"ne bir satır ekle.

## Genel mimari

- Rust, tek Cargo workspace, `edition = 2024`, toolchain `nightly-2026-09-18` (+ `wasm32-wasip2`).
  Lisans AGPL-3.0. Hedef istemci: **7.2**. Sürüm `0.1.5`.
- Her crate `open-shen-<ad>`:
  - `crates/`: iç kütüphaneler (oyun mantığı, protokol, kaynaklar, ECS).
  - `src/`: sunucu binary'leri ve facade crate `open-shen` (hepsi bir arada binary).
- Sunucular (`src/`): `sdk` (hesap/giriş), `dispatch` (bölge listesi), `gate` (UDP/KCP oturum,
  şifreleme), `game` (dünya ve oyuncu mantığı), `dbgate` (veritabanına tek kapı), `multi`
  (oyuncular arası: arkadaş, co-op, eşleşme), `node` (sunucu kaydı, komut tablosu, login hakemliği),
  `admin` (gRPC operatör API'si), `cli` (operatör CLI), `robot` (paket tekrar/yük testi),
  `client` (7.2 istemci yaması DLL'i).
- Sunucular arası iletişim: `open-shen-transport` (broker, hub veya süreç içi).
- Oyun mantığı **bevy_ecs** üzerinde (`open-shen-ecs`): her dünya bir görev, fazlar
  `World → Bridge → Player → Feature`, sinyaller `Event` / `Intent`, zamanlayıcılar, RNG, outbox,
  kalıcılık (save part'ları).
- Katmanlar:
  - `open-shen-player-*`: oyuncuya ait durum (core, quest, watcher).
  - `open-shen-world-*`: sahne/dünya durumu (scene, ability, combat, gadget, group, dungeon, home, play).
  - `open-shen-feature-*`: özellikler (gacha, mail, shop, tower, achievement, activity, craft, gcg...).
  - `open-shen-script-*`: Lua `ScriptLib` bağlamaları (`open-shen-lua` = mlua, Lua 5.4).
- Oyun verisi: `open-shen-resources` resource pack'i okur (`pack.toml`, Excel tabloları
  `src/excel/`, binout, server tabloları). Pack ayrı depoda (`Open-Shen/resources`),
  `OPEN_SHEN_PACK` ile verilir. Pack'te olmayan avatar vb. login'de gizlenir.
- Kayıt formatı: her crate'in `proto/save.proto`'su (+ `schema.lock`). Kayıt alanı eklemek
  `schema.lock` testini etkiler.
- Navigasyon: neredeyse her klasörde `INDEX.md` var. Bir klasörde çalışmadan önce onu ve üst
  klasörlerinkini oku; dosya ekle/sil/taşı yaparsan aynı değişiklikte güncelle.
- Kod içindeki "official `xyz`" ifadeleri resmi sunucudaki fonksiyon adına referanstır; davranışı
  oradan birebir taklit ediyoruz.

## Karakter, skill, weapon, artifact, item sistemleri

Hepsinin oyuncu tarafı `crates/open-shen-player-core/` içinde; dünya tarafı ability/combat'ta.

- **Avatar** `src/avatar/`: `mod.rs` (Roster, `by_id`, `by_guid`), `obtain.rs` (karakter verme,
  kopya → takımyıldız eşyası), `level.rs` (exp, yükseltme/promote, 95–100 extra level,
  `set_level_by_gm`), `info.rs` (`AvatarInfo` doldurma, notify'lar), `persist.rs` (kayıt),
  `fetter.rs`, `expedition.rs`, `mirror.rs`, `trial.rs`, `skin/`, `rename/`, `force/`.
- **Skill / takımyıldız** `src/avatar/skill/`: `mod.rs` (`DepotState`: skill seviyeleri,
  talent'lar, inherent proud skill; skill yükseltme ve talent açma), `depot.rs` (skill depot
  değişimi, ör. Gezgin elementi).
- **Statlar** `src/avatar/props/mod.rs`: `PropSources` (`Base`, `Equip`, `Talent`, `SkillDepot`,
  `EquipAffix`, `Extra`, `Ability`). `rebuild_talent` (talent → proud skill `addProps`,
  `AddAbility` → `GrantedAbilities`, `paramList` → `GrantedTalents`), `rebuild_depot`
  (`skillDepotAbilityGroup`), `equip_props` (silah, artifact ana/alt stat, set bonusları),
  `active_set_affixes`. Pasif/takımyıldız sorunlarında ilk bakılacak yer burası.
- **Equip** `src/equip/`: silah ve artifact giydirme.
- **Item** `src/item/`: `equipment.rs` (`Weapon`, `Reliquary` entity'leri; artifact ana/alt stat
  rolü burada), `grant.rs` (`grant`, `check_grant`, `grant_or_mail`), `destroy.rs`, `expire.rs`,
  `exchange.rs`, limitler `limits/`.
- **Ability (savaş)** `crates/open-shen-world-ability/`: ability instance'ları, modifier'lar,
  global/override değerler, invoke akışı, sunucunun çalıştırdığı action/mixin'ler (`src/exec/`).
  Karakter yeteneği "client'ta çalışıp sunucuda bozuk" sorunları genelde buradadır
  (`AvatarSkillStart`, `HealHP`/`LoseHP`, HP debt, server buff, global value...).
- **Savaş durumu** `crates/open-shen-world-combat/`: fight prop'lar, HP, enerji, stamina.
- **Tablolar** `crates/open-shen-resources/src/excel/avatar`, `item`, `ability` vb.
  (`AvatarSkillDepotRow`, `TalentMixin`, ...).

## Komut altyapısı

- `open-shen-commands`: saf komut ağacı (builder, parser, izinler, öneriler, yardım).
  Yapı: `command("ad", "command.ad").summary(..).target(TargetRule::..).then(literal(..)
  .then(player().then(arg("x", ArgType::..).runs(fn))))`.
- `open-shen-command-dispatch`: satırı hedef sunucuya yönlendirir, audit.
- İki tür komut:
  - Dünya komutu (`WorldCommand`, `fn(&mut World, Entity, &Args) -> Result<Reply, Failure>`):
    ilgili crate'in `src/commands/` modülünde tanımlanır, `commands()` listesine (ada göre sıralı)
    eklenir, `register(registrar)` ile kaydolur. Örnek: player-core `avatar`, `talent`.
  - Game sunucusu komutu (`CommandDef<Handler>`): `src/open-shen-game/src/commands/`
    (ör. `player/give.rs`: `give`/`g`, `mail`, `recharge`).
- İzin düğümü `command.<ad>`; başka oyuncuya `.others` gerekir.
- Komut ekleyince/değiştirince `docs/wiki/COMMANDS.md`'yi yeniden üret:
  `OPEN_SHEN_BLESS_COMMANDS=1 cargo test -p open-shen -p open-shen-game command_reference`.
- Metinler `locales/` altındaki Fluent dosyalarından (`open-shen-i18n`).

## Plugin altyapısı (iki farklı şey)

1. **İç ECS plugin'leri** (`open-shen-ecs/src/plugin.rs`): her mantık crate'i bir
   `PLUGIN: Plugin { name, api: PLUGIN_API, build: fn(&mut Registrar) }` dışa verir.
   `Registrar` ile sistemler, handler'lar, listener'lar, komutlar, save part'ları kaydedilir.
   Yeni bir oyun özelliği genelde böyle eklenir. Game builder: `src/open-shen-game/src/builder.rs`.
2. **WASM sunucu plugin'leri** (`open-shen-plugin-host`, SDK `src/open-shen-plugin-sdk/`):
   `plugins/<klasör>/plugin.toml` + `plugin.wasm`, API `0.1`, `requires` ile yetenek ister,
   kendi GM komutlarını kaydedebilir, `overlay/` ile resource overlay verebilir. Rust/C/C#/Python/
   TypeScript guest'leri var. Belgeler: `docs/wiki/PLUGINS*.md`. `plugins` Cargo özelliği gerekir.

## Derleme ve kontrol

- Kapı (sırayla, tüm workspace): `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
  Çalıştıramadığın kapıyı "çalıştırılmadı" diye bildir.
- Pack gerektiren testler `OPEN_SHEN_TEST_PACK` olmadan atlanır.
- Oyun içi kontroller `docs/CATALOGUE.md`'ye kaydedilir; açık işler `docs/CHECKLIST.md`.
- Geliştirme yığını: `src/docker-compose.yml` (`OPEN_SHEN_PACK` gerekli).

## Özel geliştirmelerimiz

Hepsi `work/current-state` dalında, tek commit içinde: `3ff83ecfa` ("checkpoint: preserve
current Open-Shen development", 2026-12-15). 8 dosya, +243/-3 satır. Bu commit commit
kurallarına uymuyor ve INDEX/test/dokümantasyon güncellemeleri yok (bkz. "Açık işler").

### 1. Odette ve Furina yetenek sorunu

İki parçalı düzeltme. Hangi parçanın hangi karakteri çözdüğü bu dosyada henüz kesinleşmedi;
kullanıcıyla doğrula ve buraya yaz.

- **a) Karakter değişince çağrılan objeler (gadget) kayboluyordu.**
  `crates/open-shen-world-gadget/src/lib.rs`, `init` içinde şu satır yorum satırına alındı:
  `info_hooks.avatar_hidden.push(client::on_avatar_hidden);`
  Bu hook, sahiplerinden biri sahadan çıkınca (switch-out) client'a
  `EvtLocalGadgetOwnerLeaveSceneNotify` gönderiyordu. Client da sahibin local gadget'larını
  (Furina'nın Salon üyeleri gibi summon'ları) siliyordu. Hook kapatılınca summon'lar karakter
  değiştirince yaşamaya devam ediyor. Avatar sahneden gerçekten ayrılınca bildirim hâlâ
  `owner_left_scene` (entity disappear hook) üzerinden gidiyor.
  - Dikkat: bu düzeltme **tüm** avatarları etkiler, yalnızca Furina/Odette'i değil.
    Resmi sunucuda switch-out'ta bu notify'ın gidip gitmediği doğrulanmalı. Daha doğrusu ya
    karaktere/gadget'a göre filtrelemek ya da satırı tamamen silmektir. Yorum satırı girintisi
    de bozuk (`  //info_hooks...`), `cargo fmt` bundan şikâyet edebilir.
- **b) "Special" proud skill'ler hiç açılmıyordu.**
  - `crates/open-shen-resources/src/excel/avatar/mod.rs`, `AvatarSkillDepotRow`:
    `#[serde(rename = "LHFOOPMJHBN")] pub special_proud_skill_opens: Vec<InherentProudSkillOpen>`.
    Alan adı 7.2 Excel'inde obfuscated (`LHFOOPMJHBN`). Pack/istemci sürümü değişirse bu isim de
    değişebilir.
  - `crates/open-shen-player-core/src/avatar/skill/mod.rs`, `open_depot`: inherent proud
    skill döngüsü artık `row.inherent_proud_skill_opens.iter().chain(&row.special_proud_skill_opens)`
    üzerinden dönüyor. Promote seviyesi yetince bu pasifler de açılıyor.

### 2. Custom artifact özelliği: `relic` komutu

- Kullanım: `relic <player> <item> <level> <main> [subs...]`
  - `<item>`: artifact item id'si (lookup, isimle de yazılabilir).
  - `<level>`: 0–20 (oyunda görünen +seviye; içeride +1 eklenip 1 tabanlı tutuluyor).
  - `<main>`: ana stat.
  - `[subs]`: en fazla 4 alt stat. Her biri `stat` ya da `stat:roll` biçiminde.
  - Stat kısaltmaları: `hp hp% atk atk% def def% em er cr cd heal phys pyro electro hydro
    dendro anemo geo cryo`, ya da herhangi bir `FightProp` adı.
  - Örnek: `relic @s 81521 20 cr cd:5 atk% er em`
- Davranış:
  - Artifact önce normal `grant` ile verilir (reason `GM`), sonra `gm_rewrite` ile statları
    yeniden yazılır.
  - Her alt stat o tipin **en yüksek** roll değerini alır.
  - Toplam roll sayısı `alt stat sayısı + (level - 1) / 4`. Sayı verilmeyen alt statlar en az
    1 roll alır, kalan roll'lar sırayla bunlara dağıtılır.
  - Kontroller: ana stat o parçada olabilir mi (`main_depot`), alt stat tekrar ediyor mu ya da
    ana statla çakışıyor mu, alt stat o artifact'te çıkabilir mi (`affix_depot`), roll sayısı
    tutuyor mu.
  - Statlar yazılamazsa artifact **rastgele statlarla çantada kalır** ve hata mesajı bunu söyler.
  - Senkronizasyon `store_upgraded` ile, normal yükseltme gibi.
- Dosyalar:
  - `crates/open-shen-player-core/src/commands/relic.rs` (yeni): komut ağacı, `stat`, `sub`, `run`.
  - `crates/open-shen-player-core/src/commands/mod.rs`: `mod relic;` ve `commands()` listesinde
    `relic::relic()` (`openstate` ile `relog` arasında, alfabetik).
  - `crates/open-shen-player-core/src/item/relic/upgrade.rs`: dosyanın sonuna (testlerden sonra)
    `pub fn gm_rewrite(world, player, guid, level, main, subs) -> Result<(), String>`.
  - `crates/open-shen-player-core/src/item/mod.rs`: `gm_rewrite` re-export.
- İzin düğümü: `command.relic` (`.others` başka oyuncu için).

### 3. Cadılık (Hexerei) pasifleri

- `crates/open-shen-world-ability/src/lib.rs`: `init_world`'de
  `hooks.team_updated.push(set_hexerei_level)` ve dosyanın sonunda `fn set_hexerei_level`.
- Her takım güncellemesinde her `TeamEntity` için oyuncunun `ActiveTeam`'indeki Hexerei
  karakterlerini sayar ve takım entity'sine `SGV_HexenzirkelLevel` server global value'sunu
  (`values::set_server_global_value`) bu sayı olarak yazar. Karakterlerin "takımda N Hexerei
  varsa" pasifleri bu değeri okuyor.
- Hexerei avatar id listesi kodda sabit (`HEXEREI` dizisi, 12 id):
  `10000020, 10000022, 10000029, 10000031, 10000038, 10000041, 10000043, 10000123, 10000128,
  10000129, 10000131, 10000132`. Yeni bir Hexerei karakteri gelirse buraya eklenmeli. Daha iyisi
  listeyi pack'ten (karakter tag'i / tablo) okumaktır.
- Notlar: dosya sonunda newline yok. Tipler (`PlayerIndex`, `ActiveTeam`, `Avatar`) mevcut
  import'lardan geliyor, `TeamEntity` tam yol ile yazılmış.

### 4. Hazır artifact build'leri: `build` komutu (LunaGC CharacterBuilder'ın yerine)

Commit'ler: `c79c460` (`feat(player-core)`: `gm_set_rolls`) ve `0a08753` (`feat(game)`: `build`
komutu). Kullanıcı Windows'ta derledi ve oyunda Varka ile denedi: liste geldi, build giyildi
(ACC-393'ün Varka kontrolü işaretli). Arlecchino/Gezgin/5 alt statlı Mizuki kontrolleri açık.

- Kullanım: `build <player> <avatar>` build adlarını listeler (ör. `build @s arlecchino` ->
  `Builds of Arlecchino: dps.`); `build <player> <avatar> <build>` buildi verir ve giydirir.
  `target` ile hedef hatırlanıyorsa `<player>` yazılmaz: `build arlecchino dps`.
- Veri: `src/open-shen-game/src/commands/player/build/builds.toml`. foxievi'nin 7.2 belgesinden
  (`GI_Artifacts_7_2.docx`) üretildi: 123 karakter, 176 build, her build 5 artifact. Silah satırları
  alınmadı. Satır biçimi `/give` ile aynı (`<item> lv<level> <main prop> <affix>[,<roll>]...`), yeni
  build eklemek için belgeden satırı yapıştırmak yeter. Karakterler avatar satırının ikon adıyla
  (`UI_AvatarIcon_` sonrası) eşleşir: `Qin`=Jean, `Shougun`=Raiden, `PlayerBoy`/`PlayerGirl`=Gezgin
  (build adı element: `anemo`, `geo`, ..., `cryo-swirl`, `cryo-conduct`).
  - Doğrulanmamış ikon adları (tahmin = İngilizce ad): Alyosha, Mitya, Odette, Sandrone, Valeriy,
    Vesna, Vodyanitsa. Liste boş dönerse `avatars` alanını pack'teki ikon adıyla düzelt.
- Davranış: kontroller önce (artifact satırı var mı, iki parça aynı slotta mı, çanta alır mı),
  sonra her parça `grant` + `gm_set_rolls` + `check_wear`/`wear`. Eski artifact'ler çantaya döner,
  buildin boş bıraktığı slot çıkarılır, 5 slot için `AvatarEquipChangeNotify` gider. Her çalıştırma
  5 yeni artifact üretir (eski build'ler çantada birikir).
- `gm_set_rolls` (`player-core/src/item/relic/upgrade.rs`): main prop ve affix id'lerini olduğu
  gibi yazar, sadece tabloda var mı diye bakar; depot kontrolü yok (belgedeki 5-6 alt statlı
  satırlar da geçer), seviye parçanın tavanında durur (belgedeki `lv23` -> +20).
- Dosyalar: `commands/player/build/{mod.rs,catalog.rs,builds.toml}` (yeni),
  `commands/player/mod.rs`, `commands/mod.rs` (`stock_commands`), `seam/avatar/equip.rs` ve
  `seam/mod.rs` (`send_equip_change` `pub(crate)`), game `Cargo.toml` (`toml` normal dependency),
  `item/relic/upgrade.rs`, `item/mod.rs`, ilgili `INDEX.md`'ler, `docs/wiki/COMMANDS.md`,
  `docs/CATALOGUE.md` (ACC-393), `docs/CHECKLIST.md`.

## Dokunduğumuz dosyalar (merge çakışma listesi)

- `CLAUDE.md`
- `crates/open-shen-player-core/src/avatar/skill/mod.rs` (`open_depot`)
- `crates/open-shen-player-core/src/commands/mod.rs`
- `crates/open-shen-player-core/src/commands/relic.rs` (yeni)
- `crates/open-shen-player-core/src/item/mod.rs`
- `crates/open-shen-player-core/src/item/relic/upgrade.rs` (sonuna eklendi; `gm_set_rolls`
  test modülünün önünde)
- `crates/open-shen-resources/src/excel/avatar/mod.rs` (`AvatarSkillDepotRow`)
- `crates/open-shen-world-ability/src/lib.rs` (`init_world` + yeni fonksiyon)
- `crates/open-shen-world-gadget/src/lib.rs` (`init`, yorum satırı)
- `src/open-shen-game/Cargo.toml`, `src/open-shen-game/src/commands/mod.rs`,
  `src/open-shen-game/src/commands/player/mod.rs`, `src/open-shen-game/src/commands/player/build/`
  (yeni), `src/open-shen-game/src/seam/mod.rs`, `src/open-shen-game/src/seam/avatar/equip.rs`
- `docs/wiki/COMMANDS.md`, `docs/CATALOGUE.md`, `docs/CHECKLIST.md`, ilgili `INDEX.md`'ler

## Açık işler / sıradaki adımlar

- Kapıyı çalıştır (`fmt`, `clippy -D warnings`, `test`). Şu an çalıştırıldığı bilinmiyor.
  Muhtemel sorunlar: gadget'taki yorum girintisi, world-ability'de dosya sonu newline.
- `relic` için `locales/` altına Fluent metinleri gerekebilir. Komut ağacı değiştiği için
  `docs/wiki/COMMANDS.md`'yi yeniden üret.
- İlgili `INDEX.md`'leri güncelle: `player-core` (`src/commands/`, `relic.rs`),
  `item/INDEX.md` (`gm_rewrite`), `world-ability` (`set_hexerei_level`),
  `world-gadget` (kapatılan hook).
- `gm_rewrite`, `stat`/`sub` parse'ı ve Hexerei sayımı için birim testleri.
- Odette/Furina: hangi parçanın neyi çözdüğünü doğrula. Gadget hook'unu global olarak
  kapatmak yerine hedefli bir çözüm bul.
- Hexerei id listesini pack'ten okumayı değerlendir.
- Kapı durumu (2026-12-15, kullanıcının Windows makinesi): `cargo build` geçti.
  - `cargo fmt --all --check` checkpoint kodunda fark buldu: `avatar/skill/mod.rs` (`open_depot`
    döngüsü), `commands/relic.rs`, `item/relic/upgrade.rs` (`gm_rewrite`), `world-ability/src/lib.rs`
    (`HEXEREI` dizisi, dosya sonu), `world-gadget/src/lib.rs` (yorum girintisi). `build` ve
    `gm_set_rolls` dosyaları temiz. Düzeltme: `cargo fmt --all`, ayrı `chore` commit'i.
  - `cargo clippy` `open-shen-client`'ta (Windows DLL, `win/reconnect.rs`, `static_detour!`)
    `too_many_arguments` ile duruyor; upstream kodu, bizim değil. Bizim crate'ler için
    `--exclude open-shen-client` ile çalıştırılmalı, henüz sonucu yok. `gm_rewrite` test
    modülünden sonra durduğu için `items_after_test_module` uyarısı bekleniyor.
  - `cargo test --workspace` henüz çalıştırılmadı.
- `build`: Arlecchino, Gezgin ve 5 alt statlı Mizuki oyun içi kontrolleri (ACC-393) açık.
  Doğrulanmamış ikon adlı 7 karakteri (Alyosha, Mitya, Odette, Sandrone, Valeriy, Vesna,
  Vodyanitsa) oyunda dene.
- Checkpoint commit'ini istenirse kurallara uygun commit'lere böl:
  `fix(world-gadget)`, `fix(player-core)`, `feat(player-core)` ve `feat(world-ability)`.

## Değişiklik günlüğü

Yeni satırı en alta ekle: `YYYY-MM-DD: ne yapıldı (commit)`.

- 2026-12-15: Odette/Furina yetenek düzeltmesi, `relic` (custom artifact) komutu, Hexerei
  `SGV_HexenzirkelLevel` desteği (`3ff83ecfa`, checkpoint).
- 2026-12-15: Bu hafıza bölümü oluşturuldu (mimari, sistemler, komut/plugin altyapısı,
  özel geliştirmeler).
- 2026-12-15: `build` komutu (hazır artifact build'leri, foxievi 7.2 belgesi) ve player-core
  `gm_set_rolls` (`c79c460`, `0a08753`). Windows'ta derlendi, Varka ile oyunda çalıştı.
