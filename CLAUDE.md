@AGENTS.md
@AGENTS.local.md

<!--
  Yukarıdaki iki satır upstream'den geliyor; silme. Projenin bağlayıcı kuralları AGENTS.md'de.
  Aşağısı bizim fork'umuza ait çalışma hafızası. Upstream ile birleştirirken (merge) bu bölümü koru.
-->

# Fork hafızası (Open Shen + bizim geliştirmelerimiz)

> **Hangi daldayız: `work/current-state`** (2026-12-29'dan beri tek çalışma dalı, sürüm v0.1.12).
> - **Oynanan dünya:** eski dünya, `sunucu73.bat`, kayıt `data73/`. Sıfırdan dünya bırakıldı.
> - `test/sifirdan-dunya` eski dal: içindeki her şey `work/current-state`'te var, oradan devam edilmez.
> - Kullanıcının PC'si 2026-12-29'daki yüklemeye kadar `test/sifirdan-dunya`'daydı. Patch vermeden önce
>   `git branch --show-current` çıktısı istenir; `work/current-state` yazmıyorsa önce o dala geçilir.
> - Dal ya da oynanan dünya değişince ilk bu kutu güncellenir.

Bu bölüm, kullanıcıyla birlikte yürüttüğümüz çalışmanın kalıcı hafızasıdır. Yeni bir sohbet
açıldığında önce bunu oku, sonra "Özel geliştirmelerimiz" ve "Değişiklik günlüğü" bölümlerinden
kaldığımız yeri bul. Kullanıcıyla Türkçe konuş; depoya yazılan her şey (kod, yorum, commit,
`INDEX.md`, `docs/`) upstream kuralları gereği İngilizce kalır. Bu dosya ve kökteki `TESTLER.md`
(bizim yapılacak testler listemiz, yalnız fork'ta) istisnadır.

## Depolar ve akış

- Bizim fork'umuz: `https://github.com/phos0-6/Open-Shen` (kullanıcının hesabı `phos0-6`).
- Asıl proje (upstream): `https://github.com/KingRainbow44/Open-Shen`.
- Dallar:
  - `main`: upstream'in kopyası, özel değişiklik içermez.
  - `work/current-state`: **bütün özel geliştirmelerimiz burada.** Çalışmaya bu daldan devam et.
  - `test/sifirdan-dunya`: madde 31'de `work/current-state`'e birleştirildi; yeni iş buraya konmaz.
  - `backup/7.2-final`: `b15db3d`, 7.3 denemesinden önceki son 7.2 hâli (madde 18'in son commit'i),
    kullanıcının isteğiyle 2026-12-18'de açıldı. `backup/7.2-before-upstream` gibi buna da
    kullanıcı açıkça söylemeden dokunulmaz.
- Yeni sohbette:
  `git clone https://github.com/phos0-6/Open-Shen.git && cd Open-Shen && git checkout work/current-state`,
  sonra bu dosyayı oku ve `git log --oneline main..HEAD` ile bizim commit'lerimizi gör (`main` v0.1.6'da kaldı, bu
  yüzden liste sonraki upstream commit'lerini de gösterir).
  Özel değişikliklerin tam farkı: `git diff main...work/current-state`.
- Upstream'i almak: `git remote add upstream https://github.com/KingRainbow44/Open-Shen.git`,
  `git fetch upstream`, önce `main`'i güncelle, sonra `work/current-state`'e merge et.
  Çakışma çoğunlukla bizim dokunduğumuz dosyalarda ve `INDEX.md`'lerde çıkar; aşağıdaki
  "Dokunduğumuz dosyalar" listesine bak.
- **KESİN KURAL: Claude, kullanıcı açıkça söylemeden hiçbir kodu GitHub'a yüklemez (commit/push
  yok) ve depoda hiçbir şeyi değiştirmez.** Akış her zaman şöyle:
  1. Claude değişikliği hazırlar ve kullanıcıya **patch dosyası** olarak verir (doğrudan push yok).
  2. Kullanıcı patch'i kendi Windows PC'sinde (`C:\Users\Boem\Desktop\Open-Shen`) uygular,
     derler ve oyunda test eder. Kullanıcının PC'si test cihazıdır; sandbox'ta derleme yapılamıyor.
  3. Ancak düzgün çalıştığı doğrulanır **ve** kullanıcı "yükle" derse Claude commit'ler ve push'lar.
  4. Push'tan sonra kullanıcı PC'sini eşitler: patch'li çalışma kopyasını atıp GitHub'dan çeker
     (`git restore .` + `git clean -n` ile kalan yeni dosyalara bakıp `git clean -f`, sonra
     `git pull`). Push'lanan sürüm, PC'deki patch'e ek olarak oyun içi işaretleri ve hafıza
     notlarını da taşır; bu yüzden PC'deki kopya üstüne commit atılmaz.
  Patch dosyaları ve yedekler (`*.patch`, `calisan-hal.patch`) commit'e girmez.
- Patch hazırlama (sandbox): `git diff <taban> --output=x.patch`, sonra tabanın temiz bir
  kopyasında `git apply --check x.patch`. Kullanıcı önce `git status` (temiz) ve
  `git rev-parse --short HEAD` (taban) ile doğrular. Aynı adla ikinci bir patch verilirse
  kullanıcıya hangisini kuracağı açıkça söylenir (2026-12-17'de soruldu).
- Push (sandbox): oturuma depo `add_repo` ile **push** yetkisiyle eklenir, sığ klon
  `/home/claude/open-shen`'e alınır, commit'ler `format-patch`/`am` ile oraya taşınıp
  `git -c push.negotiate=true push origin work/current-state` ile gönderilir. Merge içeren
  geçmişte `format-patch` merge'ü taşıyamaz; o zaman tam klondan doğrudan push edilir (madde 18).
  Commit yazarı önceki commit'lerdeki gibi `Claude <noreply@anthropic.com>`.
- Çok commit'li / submodule ilerleten işler (upstream merge) patch yerine **git bundle** ile verilir
  (madde 18 "Bu turdan öğrenilenler").
- **KESİN KURAL: `backup/7.2-before-upstream` dalına kullanıcı açıkça söylemeden ASLA dokunulmaz**
  (kullanıcının isteği, 2026-12-17). Push, force-push, silme, yeniden adlandırma, rebase, merge,
  başka bir commit'e taşıma yok; GitHub'da da PC'de de. "Yükle" demek bu dala izin değildir; izin
  yalnız bu dalın adını anan açık bir talimattır. Dal `70f6db1`'i gösterir (madde 17'nin son hâli,
  upstream v0.1.6 merge'ünden önceki 7.2 durumu) ve geri dönüş noktasıdır: dönmek gerekirse dal
  değiştirilmez, ondan **okunur** (ör. PC'de `git switch -c <yeni-dal> origin/backup/7.2-before-upstream`).
- Commit biçimi `.claude/rules/commits.md`
  (`<type>(<scope>): <açıklama>`, scope = crate adı, ör. `fix(player-core): ...`).
- Her değişiklikten sonra bu dosyanın "Değişiklik günlüğü"ne bir satır ekle.

## Genel mimari

- Rust, tek Cargo workspace, `edition = 2024`, toolchain `nightly-2026-09-18` (+ `wasm32-wasip2`).
  Lisans AGPL-3.0. Hedef istemci: **7.2** (madde 18'den beri kod 7.3'ü de tanıyor, örnek config
  `accept_versions = ["7.2", "7.3"]`). Sürüm `0.1.12` (madde 27, 31). **2026-12-18'den beri kullanıcının
  istemcisi 7.3** ve ayrı bir 7.3 kurulumuyla oynanıyor (madde 19).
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

Hepsi `work/current-state` dalında (`git log --oneline main..work/current-state`). Madde 1-3
ilk checkpoint commit'inde: `3ff83ecfa` ("checkpoint: preserve current Open-Shen development",
2026-12-15; commit kurallarına uymuyor, INDEX/test/doküman eksikleri "Açık işler"de). Madde 4'ten
itibaren her iş kurallara uygun `feat`/`fix`/`refactor` + `docs` commit'leriyle geldi.

Özet (ayrıntı aşağıdaki maddelerde):

| # | Konu | Durum |
|---|---|---|
| 1 | Odette/Furina: summon'lar ve special proud skill açılışı | çalışıyor, gadget hook'u kaba çözüm |
| 2 | `relic` komutu | çalışıyor (`COMMANDS.md`'de, madde 18) |
| 3 | Cadılık `SGV_HexenzirkelLevel` | çalışıyor (madde 17'de pack'e bağlandı) |
| 4, 8 | `build` komutu ve 465 build (8a: Anastasya, Danica) | çalışıyor (ACC-905), yüklendi |
| 5, 6 | `skill`, `give ... lv r` | çalışıyor, oyun içi kontroller işaretsiz (ACC-906, `give` için ACC-394) |
| 7, 7a | Cadılık pasifleri ve set kritiği | çalışıyor |
| 9 | Moonsign `SGV_MoonPhaseLevel` | çalışıyor (ACC-907) |
| 10 | Abyss "Ödülleri Al" takılması | açık, sezon sıfırlamasında log |
| 11 | Witch's Revelation pasifleri | çalışıyor |
| 12 | Disenchantment kritiği statlarda yok | hata değil |
| 13 | `give weapons all` | çalışıyor (ACC-901) |
| 14 | Perpetual Mechanical Array mekaları | çalışıyor (WLD-265), yeniden çağırma denenmedi |
| 15, 16 | `element`, `talent reset` | çalışıyor (ACC-902/903) |
| 17 | 7.3 hazırlığı: şifreli kolonlar, cadılık listesi pack'ten | çalışıyor (ACC-904) |
| 18 | Upstream v0.1.6 merge + temizlik | çalışıyor, yüklendi (2026-12-17) |
| 19 | 7.3 denemesi: pack, config, giriş, `defense_id`, Skirk'ün göstergesi | çalışıyor (giriş, hasar, A2, Skirk), testler `TESTLER.md`'de |
| 20 | 7.3 eşlemeleri: Abyss, harita noktaları, enerji küresi, `proto73.ps1` | çalışıyor (2026-12-19) |
| 21 | 7.3 Abyss sezon 126'nın 12. kat bossları, `abyss73.ps1` | çalışıyor (2026-12-19), 11. kat eski sezonda |
| 22 | Kasvetli Taarruz (Stygian Onslaught), hedef: resmî sunucudaki gibi | oynanıyor, yüklendi (2026-12-23); takım kutuları, sayfanın kapanması, üst can çubuğu ve sol panel eksik |
| 23 | Abyss'te yeniden başlatınca bekleme süreleri sıfırlanıyor | çalışıyor (DUN-66, 2026-12-23) |
| 24 | Upstream v0.1.8 merge, 7.3 protokolü `ed0171d` | çalışıyor, yüklendi (2026-12-24); Kasvetli Taarruz'un takım kutuları ve sayfanın kapanması düzelmedi |
| 25 | Upstream v0.1.10 merge, Kasvetli Taarruz upstream'in kodu | çalışıyor, yüklendi (2026-12-24); Taarruz'un sayfası kapanıyor, can çubuğu geldi, takım kutuları hâlâ boş |
| 26 | Sıfırdan dünya: `sunucu73-sifirdan.bat`, artırılmış ödüller (`[game.boost]`), `banner` komutu | `work/current-state`'e birleştirildi (madde 31); kullanıcı 2026-12-29'da bu dünyayı bıraktı, kod duruyor; Abyss, boss, günlük görev, banner denenmedi (ACC-908/909) |
| 27 | Upstream v0.1.12 merge (`test/sifirdan-dunya` üstüne), kopyada deneme: `sunucu73-deneme.bat` | çalışıyor, asıl hesap geçti (2026-12-26); ayrıntılı kontroller `TESTLER.md` A11'de |
| 28 | Evre değişince canavarlar siliniyordu (`GoToGroupSuite`), Dragonspine'ın Ruin Grader dövüşleri | çalışıyor, yüklendi (`test/sifirdan-dunya`, 2026-12-26); buz ve altındaki dövüş dahil |
| 29 | Battle pass premium açık ve ödülleri 10 kat, Welkin 1 Mora ve günde 50.000 primogem (`[game.boost]`) | çalışıyor (2026-12-26); Welkin'in ertesi günkü ödülü henüz görülmedi |
| 30 | `stamina` komutu: sınırsız stamina | çalışıyor, iki dala da yüklendi (2026-12-27); dalış denenmedi (ACC-911) |
| 31 | `work/current-state` v0.1.12'ye geçti: `test/sifirdan-dunya` birleştirildi | çalışıyor, yüklendi (2026-12-29); eski dünya (`data73`) bu sürümde açıldı |
| 32 | 12. katta Haziran 2024 (4.7, sezon 96) canavarları, yüksek seviye: `abyss12-2024.ps1` | çalışıyor (2027-01-01); sezon 126 ile 16 Ocak 2027'de biter |

### 1. Odette ve Furina yetenek sorunu

İki parçalı düzeltme. Hangi parçanın hangi karakteri çözdüğü bu dosyada henüz kesinleşmedi;
kullanıcıyla doğrula ve buraya yaz.

- **a) Karakter değişince çağrılan objeler (gadget) kayboluyordu.**
  `crates/open-shen-world-gadget/src/lib.rs`, `init` içinde şu satır yorum satırına alındı:
  `info_hooks.avatar_hidden.push(client::on_avatar_hidden);` **(Madde 18'de satır ve
  `on_avatar_hidden` tamamen silindi; davranış kalıcı. Kullanıcı 2026-12-17'de oyunda hiçbir
  karakterde anormallik görmediğini söyledi.)**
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
    `pub special_proud_skill_opens: Vec<InherentProudSkillOpen>`. Alan adı 7.2 Excel'inde
    obfuscated (`LHFOOPMJHBN`); madde 17'den beri düz ad `specialProudSkillOpens` + `alias`.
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
- (Madde 17'de değişti: liste artık pack'teki topic tablosundan, fonksiyonun adı
  `set_team_counter_values`.) Eski sabit liste (`HEXEREI` dizisi, 12 id):
  `10000020, 10000022, 10000029, 10000031, 10000038, 10000041, 10000043, 10000123, 10000128,
  10000129, 10000131, 10000132`. Yeni bir Hexerei karakteri gelirse buraya eklenmeli. Daha iyisi
  listeyi pack'ten (karakter tag'i / tablo) okumaktır.
- Notlar: dosya sonunda newline yok. Tipler (`PlayerIndex`, `ActiveTeam`, `Avatar`) mevcut
  import'lardan geliyor, `TeamEntity` tam yol ile yazılmış.

### 4. Hazır artifact build'leri: `build` komutu (LunaGC CharacterBuilder'ın yerine)

Commit'ler: `c79c460` (`feat(player-core)`: `gm_set_rolls`) ve `0a08753` (`feat(game)`: `build`
komutu). Kullanıcı Windows'ta derledi ve oyunda Varka ile denedi: liste geldi, build giyildi
(ACC-905'in Varka kontrolü işaretli). Arlecchino/Gezgin/5 alt statlı Mizuki kontrolleri açık.

- Kullanım: `build <player> <avatar>` build adlarını listeler (ör. `build @s arlecchino` ->
  `Builds of Arlecchino: dps.`); `build <player> <avatar> <build>` buildi verir ve giydirir.
  `target` ile hedef hatırlanıyorsa `<player>` yazılmaz: `build arlecchino dps`.
- Veri: `src/open-shen-game/src/commands/player/build/builds.toml`. İlk sürüm foxievi'nin 7.2
  belgesindendi (123 karakter, 176 build); 2026-12-16'da baştan araştırılıp yeniden üretildi:
  123 karakter, 456 build (bkz. madde 8). Satır biçimi `/give` ile aynı
  (`<item> lv<level> <main prop> <affix>[,<roll>]...`, `lv` ikinci kelime olmak zorunda).
  Karakterler avatar satırının ikon adıyla (`UI_AvatarIcon_` sonrası) eşleşir: `Qin`=Jean,
  `Shougun`=Raiden, `MarionetteNew`=Sandrone, `PlayerBoy`/`PlayerGirl`=Gezgin (build adı element:
  `anemo`, `geo`, ..., `cryo-swirl`, `cryo-conduct`, `cryo-tenacity`). Bütün ikon adları pack'in
  `AvatarExcelConfigData`'sıyla doğrulandı.
  - Ad araması tam ad ister: `build @s "Kamisato Ayaka" dps` ya da id (`10000002`); `ayaka` tutmaz.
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
  `docs/CATALOGUE.md` (ACC-905), `docs/CHECKLIST.md`.

### 5. Yetenek (talent) seviyeleri: `skill` komutu

- Kullanım: `skill <player> <active|team|all> <1|2|3|na|e|q|all> <level>`.
  `1`/`na` normal saldırı, `2`/`e` E yeteneği, `3`/`q` ulti, `all` üçü. `level` 1–10.
  Örnek: `skill @s team all 10`, `skill @s active q 9`.
- Davranış: seviye **düşürülebilir** (10 -> 9 çalışır); ascension şartı atlanır, bedava.
  Seviyenin proud skill satırı yoksa o yetenek atlanır ve cevapta sebebiyle yazılır, diğerleri
  yine ayarlanır; hiçbiri ayarlanamazsa hata döner. Hiçbir durumda panik yok.
  `AvatarSkillChangeNotify` (eski ve yeni seviye) gider, yükseltmede `SkillUpgraded` olayı da.
  Takımyıldız +3'leri bunun üstüne eklenir (taban seviye ayarlanıyor).
  `team` ve `all` yalnızca sahip olunan karakterleri alır (deneme karakterleri atlanır).
- Dosyalar: `player-core/src/avatar/skill/gm.rs` (yeni: `SkillSlot`, `set_skill_level_by_gm`,
  `GmSkillError`, testler), `avatar/skill/mod.rs` (`mod gm;`), `avatar/mod.rs` (re-export),
  `player-core/src/commands/skill.rs` (yeni, testler), `commands/mod.rs` (`relog` ile `talent`
  arası).
- Slot eşlemesi: `skills[0]` normal, `skills[1]` E, `energy_skill` Q (`AvatarSkillDepotRow`).
- İzin düğümü: `command.skill` (`.others`). Alt komut yok, `command_grants.rs`'ye gerek yok.

### 6. `give` ile silah seviyesi ve refinement

- Kullanım: `give <player> <weapon> [count] [lv=<level>] [r=<rank>]`; `lv90`, `lv=90`,
  `level=90`, `r5`, `r=5`, `rank=5` hepsi olur, sırası serbest. Örnek: `give @s 11509 lv90 r5`.
- Ascension, seviyeye ulaşan en düşük promote satırı (80 -> 80/80). Rank 1–5 (içeride
  refinement 0–4), üst sınır silahın affix'inden (`max_refinement`); 1-2 yıldızlılarda sadece r1.
- Silah olmayan eşya, tabloyu aşan seviye/rank, çanta kontrolünden **önce** reddedilir.
  Oyuncu offline ise reddedilir (offline grant bu alanları taşıyamıyor).
- Akış: `give.rs` param'ları `GrantItemsOp.weapon_level/weapon_rank`'e yazar (admin.proto alan 2
  ve 3, `schema.lock` elle güncellendi) -> oyunda `admin/exec.rs` `give`: `weapon_inits`
  (`gm_weapon_init`), `check_grant`, sonra her kopya `grant_equipment(EquipInit::Weapon{..})`.
  Router `queue_grant` bu alanlar doluysa `PlayerOffline` döner.
- Dosyalar: `player-core/src/item/weapon/gm.rs` (yeni, testler), `weapon/mod.rs` (`mod gm;`),
  `weapon/awaken.rs` (`max_refinement` artık `pub(super)`), `item/mod.rs` (re-export),
  `transport/proto/admin.proto`, `transport/proto/schema.lock`, `transport/src/admin/router.rs`,
  `game/src/admin/exec.rs` (+test), `game/src/commands/player/give.rs` (+test).

### 5–6 için doğrulama durumu (DİKKAT: tam test edilmedi)

- Kod Claude'un sandbox'ında **hiç derlenmeden** yazıldı (nightly toolchain ve `open-shen-proto`
  submodule'ü indirilemedi); yalnız stable `rustfmt` ile yeni dosyalar formatlandı.
- Kullanıcının Windows makinesinde (2026-12-15): patch `git apply` ile uygulandı, `cargo build`
  geçti (sunucu açıldı). Kullanıcı oyunda `skill` ve `give ... lv r`'yi denedi ve "çalışıyor"
  dedi; **hangi ACC-906/394 adımlarının denendiği yazılmadı**, CATALOGUE kutuları bu yüzden boş.
- Testler: yalnız `cargo test -p open-shen-player-core gm` çalıştı ve görünen son satır
  `0 passed; ... 12 filtered out` idi. Bu büyük ihtimalle doc-test grubunun satırı; birim
  testlerinin geçip geçmediği **bilinmiyor**. Hiç çalıştırılmayanlar:
  `cargo test -p open-shen-player-core skill`, `cargo test -p open-shen-game give`,
  `cargo test -p open-shen-transport schema` (`schema.lock` elle yazıldı),
  `command_reference` (`COMMANDS.md` elle yazıldı; `relic` girdisi zaten eksikti, büyük ihtimalle
  başarısız olur -> `OPEN_SHEN_BLESS_COMMANDS=1` ile yeniden üret), `clippy`, tüm workspace testi.
- Sıradaki oturumda ilk iş: bu testleri tek tek çalıştırıp çıktının **tamamına** bak
  (her test binary'si için ayrı `test result` satırı vardır), ACC-906/394 adımlarını tek tek dene.

### 5–6 için sorun giderme rehberi (bir hata çıkarsa buradan başla)

**`skill` komutu** (`player-core/src/commands/skill.rs` -> `avatar/skill/gm.rs`)

- Akış: `run` hedefleri seçer (`targets`: `ActiveTeam.current`, `ActiveTeam.avatars` ya da
  `avatars()`; `Roster`'da olmayanlar, yani deneme/ayna karakterleri, filtrelenir) -> her karakter
  ve slot için `set_skill_level_by_gm` -> hata veren slot cevapta "Skipped ..." satırı olur.
- `set_skill_level_by_gm` sırası: seviye `1..=CONST_VALUE_ACTIVE_SKILL_MAX_LEVEL` (7.2'de 10) mi
  -> `AvatarDepots.current` depot satırı -> slot'un skill'i (`skills[0]`, `skills[1]`,
  `energy_skill`) -> skill'in `proud_skill_group_id` != 0 mı -> o grup için istenen seviyede
  `ProudSkillRow` var mı -> `DepotState.skill_levels`'ı değiştir, `AvatarDepots`'u geri yaz ->
  `props::rebuild_talent` (statlar) -> `info::write_scene_info` -> sahibine
  `AvatarSkillChangeNotify { old_level, cur_level }` -> yalnız yükseltmede `SkillUpgraded` olayı.
- Bilerek yapılanlar: ascension şartı (`ProudSkillRow.break_level`) kontrol edilmiyor; maliyet
  yok; aynı seviye hiçbir şey göndermiyor.
- Olası hata noktaları:
  - **Düşürmede client arayüzü güncellenmezse** (ör. talent sayfası eski seviyeyi gösterir):
    7.2 client `cur_level < old_level` olan `AvatarSkillChangeNotify`'ı beklemiyor olabilir.
    Çözüm adayı: düşürmede ek olarak karakterin tam bilgisini yeniden göndermek
    (`avatar/info.rs`'deki `AvatarInfo` notify'ları) ya da relog. Önce relog sonrası doğru mu bak.
  - **Relog sonrası seviye geri dönerse**: `AvatarDepots` bileşenini `insert` ile yazmak
    kalıcılığı tetiklemiyor olabilir. `avatar/persist.rs`'de kaydın nasıl kirlendiğine (dirty)
    bak; `upgrade_skill` de aynı yolla yazıyor, o çalışıyorsa bu da çalışmalı.
  - **Yanlış yetenek değişirse**: bazı karakterlerin depot'unda `skills[]` sırası farklı olabilir
    (ör. alternatif sprint `skills[2]`'de; normalde etkilemez). Gezgin'de yalnız mevcut element
    depot'u (`AvatarDepots.current`) değişir, diğer elementler değişmez.
  - **"the skill has no level N"**: pack'te o grup için N. seviye `ProudSkillRow` yok demektir;
    pack'i kontrol et.
  - **Komut tanınmıyor**: sunucu eski build ile çalışıyor ya da `commands()` listesinde
    `skill::skill()` yok. İzin hatası: hesaba `command.skill` ver.
- Birim testleri: `avatar/skill/gm.rs` (3 test, fixture `OTHER_AVATAR`, skill 90031'in 1–3
  seviyeleri var, 3. seviye ascension 1 ister; 90032 ve ulti 90033'ün satırı yok) ve
  `commands/skill.rs` (3 test).

**`give ... lv r`** (`game/commands/player/give.rs` -> admin op -> `game/admin/exec.rs`)

- Akış: `give` param'ları (`param("lv","level")`, `param("r","rank")`) `GrantItemsOp`'un yeni
  alanlarına yazılır (`weapon_level` = 2, `weapon_rank` = 3; 0 = verilmedi) -> router
  (`transport/src/admin/router.rs`) oyuncu online ise oyuna yollar; offline ise `queue_grant`
  bu alanlar doluysa `AdminError::PlayerOffline` döner (offline `GrantItems`'ta alan yok) ->
  oyunda `exec.rs` `give`: `weapon_inits` (her satır için `gm_weapon_init`, **çanta kontrolünden
  önce**, hata `ExecError::Custom` + `weapon_refusal` mesajı) -> `check_grant` (çanta yeri) ->
  `grant_weapons`: her kopya için `grant_equipment(.., EquipInit::Weapon { level,
  promote_level, refinement })`.
- `gm_weapon_init` (`player-core/src/item/weapon/gm.rs`): satır `weapons`'ta yoksa `NotWeapon`;
  `promote_level` = `unlock_max_level >= level` olan en küçük promote satırı (80 -> 80/80
  ascension'sız); seviye en yüksek `unlock_max_level`'ı aşarsa `LevelOutOfRange`; rank üst sınırı
  `awaken.rs`'deki `max_refinement` + 1 (affix'siz silahta 1).
- Bilerek yapılanlar / yan etkiler: `grant_equipment` bag limitlerini atlar (önce `check_grant`
  çalıştığı için sorun değil), **eşya alındı popup'ı (hint) göstermez ve `ItemsObtained` gibi
  olayları tetiklemeyebilir** (normal `grant` yolundan farklı). Silah exp'i 0. `lv`/`r` yoksa eski
  `grant` yolu aynen çalışır.
- Olası hata noktaları:
  - **Silah statı/pasifi yanlışsa**: refinement `Weapon.refinement` (0–4) ve `equipment.rs`
    `summary()` (affix map) üzerinden gider; `grant_equipment` -> `spawn_equipment`'a bak.
  - **Seviye/ascension yanlışsa**: pack'teki `WeaponPromoteExcelConfigData` satırlarına ve
    `gm_weapon_init`'e bak.
  - **`lv`/`r` yok sayılıyorsa**: sunucu parçalarından biri eski build (proto alanını bilmiyor);
    hepsini yeni build ile başlat.
  - **`schema_matches_the_lock_file` testi başarısızsa**: `schema.lock` elle yazıldı;
    `OPEN_SHEN_BLESS_LOCK=1 cargo test -p open-shen-transport schema` ile yeniden üret.
  - Achievement/görev "silah edin" tetiklenmiyorsa: yukarıdaki `grant_equipment` farkı.
- Birim testleri: `item/weapon/gm.rs` (2 test, fixture Aquila 11501: promote 0 -> 20,
  promote 1 -> 40, affix 0–4), `admin/exec.rs`
  `a_weapon_level_on_an_item_that_is_no_weapon_is_refused_before_the_grant`, `give.rs`
  `give_carries_a_weapon_level_and_rank_in_any_order_and_refuses_them_out_of_range`.

### 7. Cadılık pasifleri ve cadılık artifact setlerinin görev şartlı etkisi (ÇALIŞIYOR)

Kullanıcı Windows'ta derledi, oyunda denedi: 12 cadılık karakterinin pasifi açık, Küçük Cadının
Sözlüğü'nde hepsi tamamlandı, Varka'da `A Day Carved From Rising Winds` 4'lü %20 kritiği geliyor,
yetenek sayfası normal.

- **Sunucu tarafı koşul:** 7.2 talent config'lerinde cadılık kısmı `ModifyAbility` satırında
  `LFHPNLONGMK = "Hexenzirkel"` koşuluyla geliyor; upstream `world-ability/src/grant/mod.rs`
  `talent_effects` bu satırları hep atlıyordu. Düzeltme: koşul, sahibi (top owner) pack'teki
  `HexenzirkelTopicExcelConfigData`'da olan karakter için sağlanmış sayılıyor
  (`hexenzirkel_member`, `condition_holds`). Görev durumu bakılmıyor: üye = görevi bitmiş.
  `debug!` log'u: `<open_config>: Hexenzirkel <ability>.<special> applied`.
- **İstemci tarafı (asıl set sorunu):** Set `Relic_6.3_MajoKai`, krit buff'ı
  `UNIQUE_Relic_MajoKaiBuff2` şifreli predicate `LILEOFHCOJG` ile istemcide ekleniyor. İstemci
  cadılık pasifini (topic `skillId`: Varka `1285101`, Venti `225101`...) **yalnız
  `special_proud_skill_list`'ten** okuyor; sunucu bu alanı hiç doldurmuyordu.
  - `player-core/src/avatar/info.rs` `hexenzirkel_passives`: açık topic pasifini
    `AvatarInfo.special_proud_skill_list`'e koyar ve `inherent_proud_skill_list`'ten çıkarır.
    **İkisinde birden olursa 7.2 yetenek sayfası çizilmiyor** ("Skill name" + Çince yer tutucu).
  - Aynı alan `SceneAvatarInfo` (`write_scene_info`) ve `AvatarSkillDepotChangeNotify`
    (`skill/depot.rs`) ile de gidiyor; yoksa karakter sahaya çıkınca/geçişte istemci listeyi
    boşaltıyor ve görev "tamamlanmadı"ya dönüyor. `ProudSkillChangeNotify` (`level.rs`) de pasifi
    inherent listeden çıkarır.
  - Sunucunun kendi depot kaydında pasif `inherent_proud`'da kalıyor (sadece giden mesajlar ayrılıyor).
  - `avatar/mod.rs` `open_hexenzirkel`: girişte (`on_spawned`) üyenin topic pasifini mevcut
    depot'a ekler (emniyet; testte hepsi zaten açıktı). `HexenzirkelTopicRow.skill_id`
    (`resources/src/excel/scene.rs`).
- **Global değişken notu:** Her Cadının Ödevi'nin son adımı `QUEST_EXEC_SET_QUEST_GLOBAL_VAR`
  ile topic `questId`'sini 1 yapıyor (Venti `1000701`, Varka `7007401`, Nicole `7615901`).
  Pasif listesi düzelince buna gerek kalmadı; ileride sözlükte tik eksik görünürse bakılacak yer.
- **Bilinen başka hata (çözülmedi):** Nicole görevi 76159, `7615905` "Odaya gir" adımında oda
  (sahne 20354) kapısı çıkmıyor; `quest finish-parent` de burada duruyor çünkü sonraki adımlar
  `LEAVE_SCENE 20354` ile başa sarıyor. Kullanıcı için önemli değil.
- Testler: `cargo test -p open-shen-world-ability modify_ability`,
  `cargo test -p open-shen-player-core hexenzirkel`.
- Windows notu: PowerShell'de `git diff > dosya` UTF-16 yazar, git okuyamaz;
  `git diff --output=dosya` kullan.

### 7a. Cadılık set sorunu: adım adım deneme günlüğü (2026-12-15)

Gelecekte benzer bir "istemci bir şeyi göstermiyor / pasif çalışmıyor" sorununda yol göstersin diye
her deneme, sonucu ve kullanıcıdan istenen her dosya burada. Toplam 7 patch + 1 temizlik patch'i
yapıldı; hepsi kullanıcının PC'sinde sırayla uygulanıp test edildi, sonra tek commit oldu.

**Başlangıç şikâyeti:** Cadılık karakterlerinin kendi pasifleri ve silah pasifleri çalışıyor, ama
cadılığa özel artifact setlerinin "Cadının Ödevi tamamlandıysa" kısmı çalışmıyor. Test seti:
`A Day Carved From Rising Winds` (iç ad `Relic_6.3_MajoKai`), 4'lü: vuruş sonrası ATK +%25
(çalışıyordu) + takan karakter Cadının Ödevi'ni bitirdiyse +%20 kritik oran (çalışmıyordu).
Test karakteri Varka (`10000128`).

**Adım 0: yerel kod GitHub ile aynı mı?** `git status`, `git rev-parse HEAD`, `git branch`.
Sonuç: dal `work/current-state`, HEAD `ae0f906`, temiz. Patch'ler bu tabana göre hazırlandı.

**Patch 1, `hexenzirkel-set-fix.patch` (sunucu tarafı koşul):** 7.2 talent/affix config'lerinde
cadılık satırları `ModifyAbility` + şifreli alan `LFHPNLONGMK = "Hexenzirkel"` ile geliyor;
`world-ability/src/grant/mod.rs` `talent_effects` koşullu bütün satırları atlıyordu. Topic
tablosundaki karakterler için koşul sağlanmış sayıldı (`hexenzirkel_member`, `condition_holds`),
`load.rs`'e `try_scene` eklendi, test eklendi. İlk test çalıştırması FAILED (`left None, right
Some(1.25)`): `GrantedTalents::set` aynı liste verilince `Changed` işaretlemiyor.
**Patch 2, `hexenzirkel-test-fix.patch`:** test boş talent ile başlayıp üyeyi ekledikten sonra
talent'ı veriyor. Sonuç: `cargo test -p open-shen-world-ability modify_ability` 3 geçti.
Oyunda log: Albedo, Durin, Mona, Venti, Fischl'in `Hexenzirkel ... applied` satırları geldi
(karakter pasiflerinin koşullu değerleri artık uygulanıyor). **Ama set için hiç satır yok ve
kritik gelmedi** → set bu koşulu kullanmıyor.

**Log ayarı dersi:** `RUST_LOG=open_shen_world_ability=debug` tek başına yazılınca diğer bütün
loglar kayboldu. Doğrusu: `set RUST_LOG=info,open_shen_world_ability=debug,open_shen_player_core=debug`
(kullanıcının .bat'ında `cargo run -p open-shen --bin open-shen -- --config resources/open-shen.example.toml`
satırından önce).

**Kullanıcıdan istenen dosyalar (pack araması, PowerShell `Select-String` ile):**
- `hex.txt`: pack'te "Hexenzirkel" geçen bütün dosyalar. Bulunan: `ConfigAbility_Quest_V6_2_Hexenzirkel`,
  `Quest/70070.json`, Varka ability'lerinde `_ABILITY_Avatar_Varka_Hexenzirkel_Count`,
  `ConfigAbility_Relic2.json`'da Nicole setinin `UNIQUE_Relic_Nicole_*_Hexenzirkel` modifier'ları,
  `ConfigTalent_Varka.json` `Varka_Hexenzirkel_1`.
- `hex2.txt`: `ConfigAffix_Relic.json`'da Nicole setinin `Hexenzirkel_Ratio`'su, topic listesindeki 12
  avatar id, Varka id, `Varka_Hexenzirkel_1` (`Avatar_Varka_ElementalArt.cdDelta`).
- `hex3.txt`: `ConfigAbility_Relic2.json`'da `Relic_6.3_MajoKai`. Bulunan: `UNIQUE_Relic_MajoKaiBuff1`
  (`Actor_AttackRatio`, koşulsuz) ve `UNIQUE_Relic_MajoKaiBuff2` (`Actor_CriticalDelta`), ikincisi
  `AttachModifierToParent` ile yalnız `"$type": "LILEOFHCOJG"` predicate'i doğruysa ekleniyor.
  **Bu predicate şifreli ve istemcide değerlendiriliyor; sunucu bilinmeyen predicate'i "doğru" geçer.**
  Yani kritik kararını istemci veriyor.
- `hex4.txt`: proto'larda Hexenzirkel geçen mesajlar: `TeamHexenzirkelInfo { hexenzirkel_level = 1 }`,
  `TeamHexenzirkelChangeNotify`, sign-in'deki `hexenzirkel_reward_index`. Görev/pasif durumu taşıyan
  ayrı bir Hexenzirkel mesajı yok.
- `hex5.txt`: `HexenzirkelTopicExcelConfigData.json` tamamı. Alanlar: `avatarId`, `questId`
  (Cadının Ödevi'nin ilk adımı), `skillId` (cadılık pasifi), `MHMCFAEMJKE` (proud skill grupları),
  `OMOMNLLOPOA` (Varka 1, Nicole 2, Prune 3, Lohen 4, diğerleri 0), `HNLLMGLNAKE`, `ILADHBPPBNA`.
  Satırlar (avatar, questId, skillId): Venti `10000022` 1000701 225101; Klee `10000029` 1001001
  295101; Albedo `10000038` 1000501 385101; Mona `10000041` 1000401 415101; Durin `10000123`
  1000601 1235101; Varka `10000128` 7007401 1285101; Nicole `10000131` 7615901 1315101; Lohen
  `10000129` 7009601 1295101; Razor `10000020` 1000801 205101; Fischl `10000031` 1000301 315101;
  Sucrose `10000043` 1000901 435101; Prune `10000132` 7009201 1325101.
- `hex6.txt`: v72 `all.proto`'da `AvatarInfo`. Bulunan: `repeated uint32 special_proud_skill_list = 35`
  (ve şifreli `ENIPHHGAFEG = 38`). **Sunucu bu alanı hiç doldurmuyordu** → asıl ipucu.
- `konsol.txt` / `aa.txt` / `ab.txt`: oyun içi debug logları (aşağıda).

**Patch 3, `hexenzirkel-passive-fix.patch`:** Yetenek sayfasında Varka'nın "Cadının Gece Ayini:
Şafağın Dönüşü" pasifi kilitli görünüyordu ("Kilidi açmak için ilgili Cadının Ödevi görevini
tamamla"). Varsayım: sunucu topic `skillId` pasifini açmıyor. `HexenzirkelTopicRow`'a `skill_id`
eklendi, `avatar/mod.rs` `open_hexenzirkel` girişte pasifi `inherent_proud`'a ekliyor.
Testler geçti (`cargo test -p open-shen-player-core hexenzirkel` 2). **Oyunda değişiklik yok.**
Ayrıca görev 70074 için `quest clear/accept force/finish/finish-parent` denendi; görev yeniden
bitti (+30000 Mora) ama pasif yine kilitli.
**Patch 4, `hexenzirkel-log.patch` (teşhis):** `open_hexenzirkel`'e debug log. Sonuç (`konsol.txt`):
12 karakterin hepsi `Hexenzirkel passive <id> already open` → pasif sunucuda zaten açıktı (muhtemelen
madde 1'deki özel açılışlar düzeltmesinden). Yani sorun sunucunun bilmemesi değil, istemciye
**hangi listede** gittiği. Loglar sonradan temizlikte kaldırıldı; `open_hexenzirkel` emniyet olarak kaldı.

**Patch 5, `hexenzirkel-special-list.patch` (ilk gerçek ilerleme):** `avatar_info` artık açık
pasifi `AvatarInfo.special_proud_skill_list`'e koyuyor (`hexenzirkel_passives`). Sonuç: 9
karakterin Cadının Ödevi "yapıldı" göründü ve pasifleri açıldı; **Venti, Nicole, Varka kilitli
kaldı**, Varka'da kritik yine yok.

**Yan yol: üç karakter neden farklı? (sonradan gereksiz çıktı ama bilgi değerli)**
- Topic satırlarında bu üçünü ayıran bir alan bulunamadı (OMOMNLLOPOA Lohen/Prune'da da dolu).
- `quest state @100000000 <step> finished` ile 1000701, 7007401, 7615901 bitirildi: değişiklik yok;
  Nicole'ün sonraki adımı ("Cadının Ödevi: Rehberin Rolü (?)", "Nicole ile konuş") başladı.
- Kullanıcının teorisi "görevler birbirine bağlı mı?" → `zincir.txt` (bu üç görevi anan bütün
  görev dosyaları) ve `Quest/10007.json`, `70074.json`, `76159.json` istendi. Bulunan: görevler
  birbirine bağlı değil. **Ama her birinin son adımı (`finishParent: true`; Venti 1000707, Varka
  7007409, Nicole 7615907) `QUEST_EXEC_SET_QUEST_GLOBAL_VAR` ile topic `questId`'sini 1 yapıyor.**
  İstemcinin "ödev bitti" kontrolü büyük ihtimalle bu global var.
- `quest finish-parent @100000000 76159`: "Ana görev 76159 bitmedi, çünkü bir adım kabulü veya
  bitirmeyi reddetti." Görev `7615905` "Odaya gir"de kaldı: adım sahne 20354'e girmeyi bekliyor,
  kapı dünyada çıkmıyor; sonraki adımlar `QUEST_CONTENT_LEAVE_SCENE 20354` ile başarısız olup
  `7615905`'e geri sarıyor. Önerilen geçici yol: `tp @100000000 35.4 3.5 -6.7 20354` (denenmedi).
  Bir ara Nicole'ün yetenek ekranı boş göründü; karaktere geçince düzeldi (patch 7'deki sorunun
  ilk belirtisiydi).

**Kırılma noktası (kullanıcının gözlemi):** "Karakterleri alana alıp geçince ödevler tamamlandıdan
tamamlanmadıya dönüyor." → istemciye giden başka mesajlar listeyi boş gönderip eziyor.
- `sahne.txt`: v72 ve base proto'da `SceneAvatarInfo`, `AvatarSkillDepotChangeNotify`,
  `SceneTeamAvatar`, `AvatarInfo`. Bulunan: `SceneAvatarInfo.special_proud_skill_list = 29`,
  `AvatarSkillDepotChangeNotify.special_proud_skill_list = 15` (base'de 5000), base `AvatarInfo` 35.
  Base proto'da alanlar zaten vardı, sadece doldurulmuyordu.

**Patch 6, `hexenzirkel-scene-info.patch`:** `write_scene_info` ve `skill/depot.rs`
`change_element` bu alanı dolduruyor. Sonuç: **bütün oyun etkileri çalıştı** (cadılık pasifleri,
silah pasifleri, Varka'da set kritiği) ve 12 karakterin hepsi sözlükte tamamlandı (Venti, Varka,
Nicole dahil; global var'a gerek kalmadı). **Ama bütün cadılık karakterlerinin yetenek ekranı
bozuldu**: "skill type / Skill name / Lv.12" ve Çince yer tutucu metin (ekran çizilemeyince
çıkan şablon).

**Patch 7, `hexenzirkel-no-duplicate.patch` (son parça):** Sebep, aynı pasifin hem
`inherent_proud_skill_list`'te hem `special_proud_skill_list`'te gitmesi; 7.2 yetenek sayfası
ikisinde birden olan pasifi çizemiyor. Giden mesajlarda pasif inherent listeden çıkarıldı
(`avatar_info` ve `level.rs` `ProudSkillChangeNotify`); sunucunun kendi depot kaydında kaldı.
Sonuç: **her şey düzeldi**, kullanıcı doğruladı.

**Temizlik patch'i (`hexenzirkel-cleanup.patch`):** teşhis logları çıktı, test
`a_hexenzirkel_passive_is_sent_as_special_and_left_out_of_the_inherent_list` eklendi, INDEX.md ve
bu dosya güncellendi. Kullanıcı derleyip oyunda tekrar doğruladı.

**Test durumu (DİKKAT):**
- Çalıştırıldı ve geçti: `cargo test -p open-shen-world-ability modify_ability` (3),
  `cargo test -p open-shen-player-core hexenzirkel` (patch 3 sonrası 2 test).
- **Çalıştırılmadı:** temizlikteki yeni `info.rs` testi, `cargo fmt --all -- --check` (sandbox'ta
  sadece stable rustfmt ile değişen dosyalar kontrol edildi, temiz), paket bazlı clippy, tam
  `cargo test --workspace`.
- `cargo clippy --workspace --exclude open-shen-client --all-targets -- -D warnings` Windows'ta
  bizden bağımsız hatalarla duruyor: `open-shen-transport` testleri `std::os::unix` kullanıyor,
  `open-shen-bootstrap/src/metrics.rs` `counter`/`gauge` importu yalnız `cfg(unix)`'te kullanılıyor
  (ikisi de Linux'a özgü, upstream), ve `item/relic/upgrade.rs` `gm_rewrite` test modülünden sonra
  (`items_after_test_module`, madde 2'den). Bizim paketler için:
  `cargo clippy -p open-shen-player-core -p open-shen-world-ability -p open-shen-resources --all-targets -- -D warnings -A clippy::items_after_test_module`.

**Öğrenilenler (gelecek için):**
- İstemci bir şeyi "kilitli/yapılmadı" gösteriyorsa önce sunucu logunda durumu doğrula, sonra
  v72 `all.proto`'da ilgili mesajın **doldurulmayan** alanlarını ara.
- Bir alanı bir mesaja ekleyince aynı bilgiyi taşıyan **bütün** mesajlara ekle
  (`AvatarInfo`, `SceneAvatarInfo`, `AvatarSkillDepotChangeNotify`, `ProudSkillChangeNotify`);
  yoksa sahaya çıkınca/geçişte istemci eski hâle döner.
- Aynı id'yi iki listede göndermek istemci UI'sını bozabilir.
- Şifreli predicate'ler (`LILEOFHCOJG` gibi) istemcide çalışır; sunucu tarafı düzeltme yetmez.
- GM `quest finish-parent`, sahne veya Lua bekleyen adımlarda geri sarılabilir.
- Windows/PowerShell: `git diff > x.patch` UTF-16 yazar ve git okuyamaz ("No valid patches in
  input"). Doğrusu `git diff --output=x.patch`; doğrulama `git apply --reverse --check x.patch`.
  Kullanıcıya geri dönüş komutlarını verirken "sadece bozulursa çalıştır" diye açıkça yaz.
- Patch'ler artımlı hazırlandı: geçici `GIT_INDEX_FILE` ile HEAD + önceki patch'ler
  `git apply --cached`, sonra `git diff`; her patch `git apply --check` ile doğrulandı.

### 8. Artifact build veritabanı baştan yazıldı (`builds.toml`, 2026-12-16)

Kod değişmedi; yalnız veri, `INDEX.md` satırı, CATALOGUE ACC-905 ve bu dosya.

- Sonuç: 123 karakter, 456 build (orijinal 176). Orijinal adların 172'si korundu ve yenilendi;
  4'ü kaldırıldı: Candace `bloom`/`dps`, Ifa `dps`, Lan Yan `driver` (hiçbir kaynakta karşılığı yok).
  284 build eklendi. Karakter başına 2-9 build.
- Her parça oyunda düşebilecek gibi: 4 alt stat, hiçbiri ana statla aynı değil, +20'de 9 roll
  (4★ Instructor/The Exile +16'da 8), tek alt statta en fazla 6 roll, alt statlar en yüksek kademe
  (`5010G4`). Eski dosyada 512 böyle hata vardı (ana statı tekrarlayan alt stat, 10-13 roll, 5-6 alt stat).
- Kaynaklar: Icy Veins'in 7.2 karakter sayfaları (birincil), açılmayanlar için KQM; 7.x setleri
  (Heart of the Furnace, Scarlet Proof, Disenchantment, Night of the Sky's Unveiling, Silken,
  Aubade, A Day Carved, Celestial Gift) ve Stellar/Lunar mekanikleri araştırıldı.
- ID kuralı (kullanıcı onayladı): önce pack'te var mı (ve +20 5★ mı); pack'te olanlar çakışırsa
  JSON (`builds(1).json`, Grasscutter topluluğu) kazanır, foxievi'nin "Artifact Set Commands"
  belgesi sonra; Open-Shen'de oyunda doğrulanmış ID'ye dokunulmaz (A Day Carved `445x4`, Varka).
  Bir set ve slot için iki geçerli aile var: normal satır (`71544`, alt stat deposu 501) ve özel
  `23xxx`/`24xxx` satırı (`23454`); ikisi de aynı set. 129 çakışma kaydedildi (122 JSON, 5 doğrulanmış,
  2 toml). Elenenler: `57354` (3★, eski Sucrose build'i), `23737`/`23740` (Reverie'nin 4★ satırları),
  `23514` (gizli 5★ Instructor satırı; JSON onu yanlışlıkla Deepwood yerine yazmış).
- Ana stat ID'leri: çiçek 10001, tüy 10003; diğerleri JSON ailesi (10002/10004/15006/10007/10008,
  30960 CR, 30950 CD, 30940 iyileştirme, 15008-15015 element). Hepsi pack'te.
- Oyunda doğrulandı (2026-12-16, ara patch): `2345x` Blizzard parçaları 4'lü bonusla, `2382x`
  Celestial Gift, 4★ Instructor +16'da duruyor, Sandrone listeleniyor. Tam patch de oyunda denendi
  ve çalıştı: Arlecchino'nun 6 build'i listeleniyor, `dps` giyiliyor; Eula `pale-bloodstained` iki
  2'li bonusu gösteriyor; Gezgin `anemo` giyiliyor; her parça +20 ve 4 alt statlı. ACC-905'in bütün
  kontrolleri işaretli, CHECKLIST satırı silindi. `cargo test -p open-shen-game build` çıktısı
  bildirilmedi.
- Araçlar ve notlar depoda değil, kullanıcıya zip olarak verildi (`buildwork`): `scripts/pack.py`
  (pack tabloları), `ids.py` (set/slot başına ID seçimi, `out/conflicts.tsv`), `gen.py` (spec ->
  TOML, roll dağıtımı), `validate.py` (parser + pack kontrolleri), `summary.py`; `specs/*.py`
  (build tanımları), `research/batch01-08.md` (her build'in gerekçesi). Yeni build eklemek:
  spec'e `Build(...)` satırı ekle, `gen.py` ile üret, `validate.py` ile kontrol et. Pack tabloları
  `pack/7.2/ExcelBinOutput`'tan alınır (Reliquary*, AvatarExcelConfigData).

### 8a. 7.3 karakterleri `build`'e: Anastasya ve Danica (ÇALIŞIYOR, YÜKLENDİ, 2026-12-18)

Yalnız veri (`builds.toml`, iki karakter, 9 build; toplam 125 karakter, 465 build), `INDEX.md`
satırı, CATALOGUE ACC-905'e işaretsiz bir kontrol, `TESTLER.md` A5.

- Kaynak: kullanıcının verdiği Game8 sayfaları (`archives/606902` Anastasya, `606910` Danica; game8
  WebFetch'i reddediyor, bulut tarayıcıyla okundu, insan doğrulamasını kullanıcı geçti).
- İkon adları (7.3 pack `AvatarExcelConfigData`): Danica `10000147` `UI_AvatarIcon_Danica`, Anastasya
  `10000149` `UI_AvatarIcon_Anastasya`.
- 7.3'ün yeni setleri: **15049 Epochal Advent** (Icy Veins `artifacts/15049`; çiçek "Blossom of Grace")
  ve **15050 Empyrean Sojourn** (çiçek "Blossom of the Ephemeral Dawn"). Kimlikler `<set kodu>5<slot><aile>`
  (slot: 4 çiçek, 2 tüy, 5 kum, 1 kadeh, 3 taç): `4954x3/4` ve `5054x3/4`, ikisi de 5★, `maxLevel 21`,
  ana stat deposu 4000, alt stat deposu 501; `...3` 3, `...4` 4 alt statla başlar. `238xx` özel aile alt
  stat deposu 962 (kullanılmadı). Yeni setlerde `...4` ailesi kullanıldı; Heart of the Furnace dosyadaki
  diğer buildler gibi `4854x3`.
- Buildler (madde 8'in kuralları: +20, 4 alt stat, 9 roll, ana statla çakışma yok, en yüksek kademe):
  - Anastasya: `epochal` (4'lü Epochal, ATK%/ATK%/Kritik Hasar; set ~%40 kritik verdiği için taç KH),
    `disenchantment`, `furnace` (saha dışı, ER alt statı ağır), `furnace-er` (tek Cryo, ER kum), `f2p`
    (2'li Gladiator + 2'li Shimenawa). Game8'e uyularak kadeh hep ATK% (Cryo değil).
  - Danica: `furnace` ve `disenchantment` (sahada DPS, ATK%/ATK%/Kritik Oran), `furnace-support` ve
    `tenacity` (saha dışı destek, ER/ATK%/ATK%). Destek tacı ATK%: Game8'in tablosu "KO/KH" yazıyor ama
    metni destek rolünün tamamen ATK'ya gitmesini söylüyor; kullanıcıya soruldu, cevap vermedi, ATK% kaldı.
- Kontrol (sandbox): Python betiğiyle yeni satırlar kurala karşı ve `catalog.rs` testinin koşulları
  (5 parça, benzersiz build/ikon adı) tüm dosyada denendi.
- PC (2026-12-18): `cargo test -p open-shen-game build` build testlerini geçirdi ama madde 13'ten kalan
  iki kırmızı `handler` testini gösterdi; `give` dal sırası düzeltmesinden sonra build ve give komutları
  oyunda doğrulandı (ACC-905'in 7.3 kontrolü işaretli). `command_reference` sonucu ayrıca bildirilmedi.

### 9. Moonsign seviyesi: `SGV_MoonPhaseLevel` (ÇALIŞIYOR, 2026-12-16)

- **Şikâyet:** Night of the Sky's Unveiling 4'lüsünün krit oranı statlara yansımıyordu.
  Blizzard Strayer de soruldu: onun kriti vuruş anında hesaplanıyor (sadece dinleyici
  `Relic_CriticUpAgainstIceAndFrozen_Handler` var, karaktere modifier eklenmiyor), statlarda
  görünmemesi resmî oyunda da normal. Değişiklik gerekmedi.
- **Set iç adları (dikkat, kolay karışıyor):** Night of the Sky's Unveiling = `Relic_6.0_Carry`
  (paramList 4 sn, 0.15, 0.30, 0.10 Lunar hasarı), Silken Moon's Serenade = `Relic_6.0_Support`
  (8 sn, 60/120 EM, 0.10). `Relic_NyxTime_4` Night değil, **Scroll of the Hero of Cinder City**
  (0.12/15/0.28/20, `NyxState` = Gece Ruhu). İlk teşhiste bu karıştırıldı.
- **Sebep:** İstemci Moonsign seviyesini takım entity'sindeki sunucu global değeri
  `SGV_MoonPhaseLevel`'dan okuyor (pack'te `ConfigAbility_Team.json` `TeamAbility_MoonPhase` ve
  `ConfigAbility_LevelBuff_V2.json` de bunu kullanıyor). Sunucu yalnız
  `TeamMoonPhaseChangeNotify` gönderiyor, bu değeri hiç yazmıyordu. Lunar tepkide setin %10 Lunar
  hasar takım buff'ı (`UNIQUE_Relic_6.0_Carry_CommonTeamBuff`) geliyordu, krit kısmı gelmiyordu.
  Cadılıktaki `SGV_HexenzirkelLevel` ile aynı tür sorun (madde 3).
- **Düzeltme:** `world-ability/src/lib.rs` `set_hexerei_level` (her `team_updated`'te) artık
  `SGV_MoonPhaseLevel`'ı da yazıyor. `moon_phase_level` -> `moonsign_level`: aktif takımda pack'te
  feature tag 2001 (`MOON_PHASE_CONST_VALUE_FEATURE_TAG_ID`) olan karakter sayısı, en fazla 2
  (1 = Nascent Gleam, 2 = Ascendant Gleam). Liste kodda sabit değil. Upstream'in
  `player-core/team/counters.rs` notify'ı sayıyı kırpmadan gönderiyor; dokunulmadı.
- **Oyunda doğrulandı (CATALOGUE ACC-907):** Zibai + Columbina: Lunar tepkide krit +%30; Zibai tek
  Moonsign (Xingqiu, Chongyun, Heizou): +%15; relog'suz Columbina geri gelince +%30; Aino'da
  Silken Moon 60/120 EM. Test takımı: Zibai (Night 4'lü), Linnea, Columbina, Xilonen.
- **Teşhis yöntemi (tekrar kullanılabilir):** `invoke/meta.rs` `modifier_change`'e geçici log:
  config adında `Relic` geçen ya da `Critical` özelliği olan her modifier için config ifadesi,
  sunucunun hesapladığı değer (`evaluated`) ve istemcinin gönderdiği değer (`sent`). Bir buff hiç
  loglanmıyorsa istemci koşulu sağlanmıyor demektir (çoğunlukla eksik bir SGV); loglanıp
  `evaluated` boş/0 ise sunucu değeri okuyamıyor demektir.
- **Yan bulgular (çözülmedi):** Sunucu `Actor_ElemReactMoon*Delta` (Lunar tepki hasarı) gibi
  özellikleri `modifier/props.rs`'te tanımıyor, atlıyor; hasarı istemci hesapladığı için şimdilik
  etkisiz. `SetMaxMoonOvergrowPoint`, `ChangeResourceGlobalValue`,
  `RecordElementReactionInfoMixin` sunucuda uygulanmamış (relayed only).
- Testler (kullanıcının Windows makinesi, 2026-12-16): `cargo test -p open-shen-world-ability`
  512 + 2 geçti (yeni `the_moonsign_level_counts_moonsign_avatars_up_to_ascendant_gleam` dahil),
  `cargo clippy -p open-shen-world-ability --all-targets -- -D warnings` temiz. Tam workspace kapısı
  çalıştırılmadı.

### 10. Abyss kat atlama ekranında "Ödülleri Al" tepki vermiyor (AÇIK, 2026-12-16)

- **Belirti:** Yeni sezonda Abyss'e ilk girişte "Hiçlik Ayı Kulesi - Özet" ekranı geldi
  (geçen sezon: 12. kat 3. oda, 36 yıldız; "Bu sezon 9. ve 10. Katı atlayıp ödüllerini
  alabilirsin"). "Ödülleri Al"a basınca hiçbir şey olmadı, istemci bu ekranda takıldı.
  Relog sonrası ekran bir daha gelmedi, Abyss doğrudan açıldı.
- **Muhtemel sebep (doğrulanmadı):** `feature-tower/src/record/skip.rs`
  (`try_skip_floor_and_grant_reward`) ilk `TowerAllDataReq` (`is_interact`) cevabında 9. ve 10.
  katı 3 yıldızla dolduruyor, ödülleri **hemen** veriyor ve `skip_floor_state = HAS_REWARD`
  gönderiyor. 7.2 istemcisi `HAS_REWARD`'u "alınacak ödül var" diye okuyup bu ekranı açıyor,
  düğme de ayrı bir istek gönderiyor (base adı `TakeTowerSkipRewardReq`, base cmd 2323/2324).
  Sunucuda handler yok; `docs/agents/062_FEATURE_ACTIVITY.md` bu mesajın 7.2 cmd id'si
  bilinmediği için bırakıldığını yazıyor. İstek gate'te "unknown cmd" ya da oyunda
  "no handler for" olarak düşüyor (ikisi de `debug!`), cevap gelmeyince istemci bekliyor.
  Destekleyen not: `docs/agents/009_PROTO_V72.md` "Spiral Abyss floor skip": resmî 7.2 cevapları
  atlayan cevapta bile `skip_floor_granted_reward_item_map`'i boş gönderiyor, yani resmî akışta
  ödül muhtemelen bu ayrı istekle veriliyor.
- **Relog neden düzeltti:** ilk ziyaret kaydedildi (`summary.interacted`, `first_interact_done`),
  sonraki cevaplar `TAKEN_REWARD` gönderiyor, istemci ekranı açmıyor. Ekran ayda bir, yeni
  sezonun ilk girişinde çıkar.
- **Karar (kullanıcı):** şimdilik beklenecek; bir sonraki Abyss sıfırlamasında log açıkken
  düğmenin cmd id'si yakalanacak.
- **Log yakalama:** config `[gate]` bölümüne `log_packets = true`; `.bat`'ta
  `set RUST_LOG=info,open_shen_gate=debug,open_shen_game=debug,open_shen_feature_tower=debug`.
  Düğmeye basınca `undecodable client packet` (cmd_id + hex), `dropped ... UnknownCmdId` ya da
  `no handler for` satırını ara. İş bitince `log_packets`'i kapat (çok kalabalık).
- **Çözüm seçenekleri:** (a) önerilen: 7.2 cmd id'sini bulup `TakeTowerSkipRewardReq` handler'ı
  yazmak (ödüller orada verilir ve cevapta listelenir; ilk ziyaret yalnız yıldızları doldurur);
  (b) hızlı: ilk ziyarette de `TAKEN_REWARD` göndermek (ekran hiç açılmaz, özet görünmez).
  Beklemeden yeniden üretmek gerekirse: kayıttaki özeti "okunmadı" yapan, ilk ziyaret bayrağını
  ve 9-10. kat kayıtlarını silen geçici bir test GM komutu (ödüller ikinci kez gelir).
- Kontrol edilecek: 9. ve 10. katlar 3 yıldızlı mı, ödüller (Primogem) geldi mi / postada mı.

### 11. Witch's Revelation pasifleri ve güçlenmiş takımyıldızlar (ÇALIŞIYOR, 2026-12-16)

- **Şikâyet:** Yae Miko'nun 6.7 (Luna VIII) "Witch's Revelation" ekleri sunucuda yok (Prydwen:
  Stellar-Conduct'lı C1/C2/C4/C6, yeni ek pasif). Sistem 7 karakteri kapsıyor: Diona, Cyno,
  Beidou, Wriothesley, Qiqi, Mizuki, Yae.
- **Pack bulguları:** Yae depot `5801`'in `LHFOOPMJHBN` (özel açılış) satırı:
  `SPECIAL_PROUD_SKILL_OPEN_CONDITION_TYPE_QUEST_FINISH`, görev `7469804`, grup `5851` ->
  proud skill `585101` (`Yae_PermanentSkill_3`, `proudSkillType` 5, `breakLevel` 1). Diğerleri:
  Diona 3901/3951 (7469204), Cyno 7101/7124 (7469304), Beidou 2401/2424 (7469404), Wriothesley
  8601/8651 (7469504), Qiqi 3501/3551 (7469604), Mizuki 10901/10951 (7469704).
  `ConfigTalent_Yae.json`'da hiç koşul yok; takımyıldız ekleri koşulsuz `ModifyAbility`. Ama
  ability'ler `ByUnlockTalentParam "Yae_PermanentSkill_3"` ile kapılı ve bunu istemci değerlendiriyor.
  Pack'teki koşul adları yalnız `Aquarium` ve `Hexenzirkel` (`kosullar.txt`).
- **Sebep:** Sunucu pasifi açıyordu (madde 1b), ama istemciye `inherent_proud_skill_list`'te
  gidiyordu. Cadılıktaki gibi istemci tip 5 pasifleri yalnız `special_proud_skill_list`'ten okuyor.
- **Düzeltme:** `player-core/src/avatar/info.rs` `hexenzirkel_passives` -> `special_passives`:
  depot'un bütün özel açılışlarının (grup -> 1. seviye proud skill) açık olanları + cadılık topic
  pasifi special listeye gider ve inherent listeden çıkar. `level.rs` `ProudSkillChangeNotify`
  da aynı fonksiyonu kullanıyor; `SceneAvatarInfo` ve `AvatarSkillDepotChangeNotify` zaten
  `avatar_info`'dan alıyor. Görev ve 70. seviye şartı bakılmıyor (cadılıktaki gibi: açık sayılır).
  Yan etki: Gezgin depot'larının özel açılışları (görev 603101/603201, gruplar 551...1151) da
  special listeye geçer.
- Testler (kullanıcının Windows makinesi): `cargo test -p open-shen-player-core special_passive`
  1 geçti (yeni), `cargo test -p open-shen-player-core hexenzirkel` 3 geçti. clippy ve tam
  workspace kapısı çalıştırılmadı.
- **Oyunda doğrulandı:** Yae'nin yetenek sayfası normal, yeni pasif açık; takımyıldız metinleri
  yeni; ulti Sesshou Sakura'ları artık yok etmiyor; karakter değiştirince pasif açık kalıyor;
  Varka (sayfa + set kritiği) ve Gezgin sayfası bozulmadı; Wriothesley de çalışıyor.

### 12. Disenchantment in Deep Shadow kritiği statlarda görünmüyor (HATA DEĞİL, 2026-12-16)

Kod değişmedi; yalnız bu not.

- **Şikâyet:** 4'lünün "Superconduct etkisindeki düşmana saldırıda o saldırının kritik oranı
  +%16" kısmı stat ekranına yansımıyor. Kullanıcı bunu stat ekranından anladı.
- **Sonuç:** Kritik vuruş anında istemcide hesaplanıyor, karaktere kalıcı modifier eklenmiyor;
  resmî oyunda da stat ekranında görünmez (Blizzard Strayer ile aynı, madde 9). Superconduct
  hasarı +%80 de görünmez.
- **Set iç adı:** `Relic_6.6_Superconductor`, tek modifier'ı `UNIQUE_Relic_Superconductor_Handler`
  (özellikleri `Actor_ElemReactSConductDelta`, `Actor_ElemReactStarSConductElectricDelta`,
  `Actor_ElemReactStarSConductIceDelta`; sunucu bunları tanımıyor, hasarı istemci hesaplıyor).
  Heart of the Furnace = `Relic_7.0_StarSupport_4`.
- **Teşhis (madde 9'daki geçici log, `disenchantment-diag.patch`, sonra geri alındı):**
  `modifier_change`'de config/modifier adında `relic`, `superconduct`, `stellar`, `polestar`,
  `critical` geçen her modifier loglandı. Set modifier'ı girişte ve sahaya dönüşte ekleniyor,
  hiç `failed:` satırı yok (sunucu reddetmiyor), setten kritik modifier'ı hiç gelmiyor.
- **Stellar-Conduct notu:** Takımda Stellar tetikleyici varsa düşmana normal Superconduct yerine
  `TeamAbility_StarSuperconductor.StarSuperconductor_Debuff` (`Actor_PhysicalSubHurtDelta` -0.4)
  ve `StarSuperconductor_Flag_Handler` ekleniyor. Setin bunu "Superconduct etkisinde" sayıp
  saymadığı config'le doğrulanmadı (`ConfigAbility_Relic*.json` içindeki set bloğu ve
  `TeamAbility_StarSuperconductor` bloğu bakılacak yer). Buildler seti Stellar-Conduct
  karakterlerine önerdiği için sayıyor olmalı.
- **Doğrulama testi (yapılmadı):** alt statında kritik olmayan, düşük kritikli bir buildle
  Stellar-Conduct/Superconduct etkisindeki düşmana 20-30 vuruş; kritik sıklığı stat ekranındaki
  orandan ~%16 fazlaysa çalışıyor. Artmıyorsa yukarıdaki config bloklarına bak.
- **Ders:** Bir set "statlarda görünmüyor" diye gelirse önce efektin kalıcı buff mı yoksa vuruş anı
  koşulu mu olduğuna bak; vuruş anı efektleri hiçbir zaman stat ekranında çıkmaz.

### 13. Bütün silahlar: `give <player> weapons all <level> <rank>` (ÇALIŞIYOR, 2026-12-16)

- Kullanım: `give @s weapons all 90 5`. İkisi de zorunlu; seviye 1-100 (silahın satırları
  ayrıca bakılır), rank 1-5. Oyuncu online olmalı.
- Seçim (`admin/exec.rs` `every_weapon`): pack'teki silah satırlarından 3-5 yıldızlı ve İngilizce
  adı (`NameKind::Item`) olanlar; aynı adı taşıyanlardan en küçük id'li tek biri (ör. Prized
  Isshin Blade varyantları). 1-2 yıldız ve adsız test silahları girmez.
- Akış: `give.rs` yeni dal (`weapons` ve `all` literal'leri, literal'ler aramadan önce gelir) ->
  `GrantItemsOp.all_weapons = true` (admin.proto alan 4, `schema.lock` elle) + `weapon_level`/
  `weapon_rank` -> router offline ise `PlayerOffline` -> oyunda `give_every_weapon`: her silah için
  `gm_weapon_init`; seviye/rank'i almayan silah atlanır ve cevapta adıyla yazılır -> tek
  `check_grant` (çanta hepsini almazsa hiçbiri verilmez) -> `grant_weapons`. Cevap tek satır:
  "Gave N weapons at level L and rank R to player U." + atlananlar.
- Yan etki: madde 6'daki gibi `grant_equipment` yolu; eşya alındı popup'ı çıkmayabilir.
- Testler (çalıştırılmadı): game `every_weapon_keeps_named_three_to_five_stars_once_by_their_lowest_id`,
  `give_weapons_all_asks_for_every_weapon_at_a_level_and_rank`; `cargo test -p open-shen-transport
  schema` (`schema.lock`), `command_reference` (`COMMANDS.md` elle yazıldı, satır sırası tutmazsa
  `OPEN_SHEN_BLESS_COMMANDS=1` ile yeniden üret). CATALOGUE ACC-901.
- Testler kullanıcının Windows makinesinde geçti (2026-12-16; hangi komutların çalıştırıldığı
  ayrıca yazılmadı).
- **Oyunda sonuç:** `give phoss weapons all 90 5` -> 244 silah; `... 90 1` -> 248 silah. Cevapta
  atlananlar (hata değil, satırların sınırı):
  - En fazla seviye 70: `11507`, `12505`, `12506`, `13506`, `14503`, `15504`, `15505`, `15506`
    (5★ id aralığı; promote satırları 70'te bitiyor, muhtemelen oynanamayan/eski satırlar).
  - Refinement yalnız 1: `11412`, `11416`, `11419`, `15415` (affix'siz 4★'lar; `r1` ile verildiler,
    bu yüzden 248 - 244 = 4).
  - İstenirse filtre daraltılabilir: en yüksek `unlock_max_level` < 90 olanları baştan atlamak ya
    da bu id'leri listeden çıkarmak. Kullanıcı şimdilik sorun görmedi.
- Kullanıcı çantayı da kontrol etti (2026-12-16): sorun yok. ACC-901 işaretlendi, CHECKLIST'ten çıktı.
- **Kırmızı test (2026-12-18'de bulundu):** `weapons all` dalı `player()`'ın ilk çocuğu olarak eklendiği
  için game `commands::line::handler` testleri `a_typed_op_command_builds_its_op_from_the_args` ve
  `a_builders_failure_is_the_reply` (ağacın ilk `runs` düğümünü `give_op` sanıyorlar) madde 13'ten beri
  kırmızıydı; testler hep filtreli çalıştığı için görülmedi. Düzeltme: dal sırası değişti (eşya dalı önce,
  `weapons all` sonra); ayrıştırıcı literal'i sıradan bağımsız önce denediği için davranış aynı
  (`parse/mod.rs` `walk`). `COMMANDS.md`'de iki kullanım satırının sırası da değişti.

### 14. Perpetual Mechanical Array'in mekaları kayboluyordu (ÇALIŞIYOR, 2026-12-17)

- **Şikâyet:** Abyss 12-3 ikinci yarıdaki Perpetual Mechanical Array belli bir canın altında
  bağışık olup 4 meka (drone) çağırıyor; işaretli olan kesilince bağışıklık bozuluyor ve defansı
  düşüyor. Sunucumuzda mekalar birkaç saniye görünüp yok oluyordu ve vurulamıyordu.
- **Teşhis (geçici log patch'leri `summon-diag.patch`, `summon-diag2.patch`, sonra geri
  alındı):** `Summon` action'ı, çağrılan/çağıran monster ölümleri (sebebiyle), sahne dışı
  monster'lar ve monster `SceneEntityDisappearNotify`'ları `SUMMON-DIAG` önekiyle loglandı.
  Sonuç: boss (`ConfigMonster_Apparatus_Perpetual.json`) 4 tag'i (`24020102`, `24020203`,
  `24020302`, `24020402`) çağırmaya çalışıyor, sunucu dördünü de reddediyordu (`summon refused`).
  Mekaları yalnız istemci bir an gösteriyordu; sunucuda var olmadıkları için vurulamıyorlardı.
  Aynı logda Gecko (`26302103`, `"maxNum": 3`) 3 çağırma yaptı, onlar ~10 sn sonra kendi
  `KillSelf`'leriyle öldü; bu normal, ilgisiz.
- **Sebep:** Perpetual'ın 8 `summonTags` satırının (Drone/Flora/Insecta/Nettler, Normal ve
  Enhanced) hiçbirinde `maxNum` yok. `SummonTag.max_num` 0 okunuyordu ve `has_room` bunu
  "en fazla 0" sayıyordu.
- **Düzeltme:** `world-gadget/src/monster/summon.rs` `has_room`: `max == 0` sınırsız (aynı
  crate'teki balık havuzlarının "0 = sınırsız" kuralı gibi). Listede olmayan tag yine reddedilir.
  Bu yorum çıkarım; resmî sunucunun kodu görülmedi. Test
  `a_tag_without_a_max_num_summons_without_a_cap`; `resources` `SummonTag` açıklaması, INDEX ve
  CATALOGUE WLD-265.
- **Oyunda doğrulandı (WLD-265):** mekalar kalıyor ve hasar alıyor; işaretli olanı kesince
  bağışıklık bozuluyor ve defans düşüyor.
- **Denenmedi:** ölen mekaların bir sonraki bağışık fazda yeniden çağrılması (WLD-265'te
  işaretsiz kontrol). Kullanıcı çalışacağını varsayıyor: sınır yok ve ölen meka slotunu
  `on_summon_died` ile boşaltıyor. Sorun çıkarsa ilk bakılacak yer bu.
- **Testler (kullanıcının Windows makinesi, 2026-12-17):** `cargo build`,
  `cargo test -p open-shen-world-gadget summon` ve `cargo test -p open-shen-resources summon_tags`
  sorunsuz geçti (yeni test dahil; test sayıları bildirilmedi). clippy ve tam kapı çalıştırılmadı.
- **Ders:** "Çağrılan şey görünüp kayboluyor, vurulamıyor" = sunucu muhtemelen hiç doğurmadı;
  istemci tahmini kopyayı bırakıyor. Önce `Summon`'ın sunucuda reddedilip reddedilmediğine bak.
  7.2 config'lerinde eksik alanlar (`maxNum` gibi) 0 okunur; 0'ın anlamını kontrol et.

### 15. Gezgin'in elementi: `element <player> <element>` (ÇALIŞIYOR, 2026-12-17)

- Kullanım: `element @s electro`. Seçenekler `anemo geo electro dendro hydro pyro cryo`
  (`ElementType`: Wind, Rock, Electric, Grass, Water, Fire, Ice). İzin `command.element`
  (`.others`).
- Davranış: heykeldeki değişimin aynısı, sahne/bölge kontrolü olmadan. Oyuncunun sahip olduğu
  `AVATAR_IDENTITY_MASTER` avatarı (Gezgin) bulunur, takımda olması gerekmez. Önce eski elementin
  enerjisi sıfırlanır (`world-combat` `zero_energy`), sonra `change_element`
  (`AvatarSkillDepotChangeNotify`, yetenekler, pasifler). Aynı element ya da pack'te depot'u olmayan
  element reddedilir.
- Dosyalar: `src/open-shen-game/src/commands/player/element.rs` (yeni, game komutu,
  `Handler::World`; `zero_energy` world-combat'ta olduğu için player-core'a değil buraya),
  `commands/player/mod.rs`, `commands/mod.rs` (`stock_commands`, `build` ile `give` arası),
  game `commands/INDEX.md`; player-core `avatar/skill/depot.rs`: `traveler` ve
  `check_avatar_element` (`check_change_element_to` artık bunu çağırıyor), `avatar/mod.rs`
  re-export, `avatar/INDEX.md`. CATALOGUE ACC-902, `COMMANDS.md`.
- Testler: game `every_listed_name_reads_as_its_element`, player-core
  `the_traveler_is_the_owned_master_avatar_and_takes_an_element_off_the_field`.

### 16. Takımyıldız sıfırlama: `talent reset <player> <active|team|all>` (ÇALIŞIYOR, 2026-12-17)

- Kullanım: `talent reset @s team`. `active` = alandaki karakter, `team` = takım, `all` = sahip
  olunan bütün karakterler (deneme karakterleri hariç; `skill` komutunun `targets`'ı). Kullanıcı
  `<komut_adi> <kullanıcı> <alan>` biçimini istemişti; mevcut `talent unlock`'un yanına alt komut
  olarak kondu. İzin `command.talent.reset` (`command_grants.rs` `split("command.talent",
  &["reset", "unlock"])`).
- Davranış: her depot'un (Gezgin'de her elementin) bütün takımyıldızları kilitlenir
  (`reset_constellations`, `avatar/skill/mod.rs`: `DepotState.talents` boşaltılır,
  `rebuild_talent`, `write_scene_info`, hiç notify yok). Eşyalar geri verilmez. En az biri
  kilitlendiyse istemciye `ClientReconnectNotify` gider (`moderation.rs` `reconnect`, `relog` de
  bunu kullanıyor); istemci tekrar giriş yapınca durumu doğru gösterir. Hiçbir şey açık değilse
  reddedilir ve relog gönderilmez. Cevap: "Locked N constellations of M avatars ...".
- Dosyalar: player-core `commands/avatar.rs` (`reset`, test), `commands/moderation.rs`
  (`reconnect`), `commands/skill.rs` (`AVATARS`, `targets` artık `pub(super)`),
  `avatar/skill/mod.rs` (`reset_constellations`, test), `avatar/mod.rs` re-export, `INDEX.md`'ler,
  `open-shen-types/src/command_grants.rs`. CATALOGUE ACC-903, `COMMANDS.md`.
- Testler: `talent_reset_locks_every_constellation_there_and_reconnects_the_client`,
  `resetting_locks_the_constellations_of_every_depot_and_their_extra_levels`.

### 15–16 için doğrulama

- Kullanıcının Windows makinesinde (2026-12-17): patch uygulandı, derlendi, test komutları
  (`traveler`, `reset`, `element`, `command_reference`) sorunsuz geçti (sayılar bildirilmedi).
  clippy ve tam kapı çalıştırılmadı.
- Oyunda doğrulandı (ACC-902, ACC-903, dört kontrol de işaretli): Gezgin alandayken `electro`
  hemen geçiyor, enerji boş, tekrar yazınca reddediliyor; takım dışındayken `hydro` çalışıyor;
  C6 karakterde `talent reset @s active` sonrası relog, takımyıldız yok, C3/C5 +3 düştü, diğerleri
  etkilenmedi; `all` sonrası eşyayla açılan takımyıldız C1.

### 17. 7.3'e hazırlık: şifreli kolonlar ve pack'ten cadılık listesi (ÇALIŞIYOR, 2026-12-17)

**Neden yapıldı.** Kullanıcı 7.3'e geçmeyi düşünüyor; upstream geçişi yarıladı (aşağıda "7.3
geçiş planı"). İstemci her sürümde Excel/BinOutput'taki şifreli (obfuscated) alan adlarını yeniden
üretiyor. Pack aracı (`Open-Shen/resources`, `src/names/`) yalnız bildiği anahtarları düz ada
çeviriyor; bilinmeyenler şifreli kalıyor ve sunucu onları o sürümün şifreli adıyla okuyordu. Serde
`default` ile okunan bu iki kolon 7.3 pack'inde **hata vermeden boş** gelirdi:

| Kolon | Rust alanı | Kimin | Boş kalırsa |
|---|---|---|---|
| `LHFOOPMJHBN` | `AvatarSkillDepotRow.special_proud_skill_opens` | bizim (madde 1b) | Odette/Furina, cadılık ve Witch's Revelation pasifleri (madde 1b, 7, 11) uyarısız kaybolur |
| `LFHPNLONGMK` | `TalentMixin::ModifyAbility.condition` | upstream'in | `None` olur, `Hexenzirkel` koşullu satırlar **herkese** uygulanır (ters yönde hata) |

Ayrıca `world-ability`'deki cadılık listesi (`HEXEREI`, 12 id) kodda sabitti; yeni bir cadılık
karakteri gelince elle eklenmesi gerekiyordu.

**Yapılan:**
- **Düz ad + `alias` (upstream'in yöntemi; örnek upstream commit `4c2a4172b`,
  `ReunionPrivilegeRow.daily_num`: `rename = "FCCFLHEPDOE"` -> `alias`).** Alanlar artık
  `specialProudSkillOpens` ve `condition` adıyla okunuyor, 7.2'nin şifreli adı `alias`. Pack aracı
  bir gün bu kolonları düz ada çevirirse kod değişmeden çalışır; 7.3'te yeni şifreli ad bulununca
  ikinci bir `alias` eklemek yeter.
  - `resources/src/excel/avatar/mod.rs` (`AvatarSkillDepotRow`), `resources/src/binout/talent.rs`
    (`TalentMixin::ModifyAbility`, yeni `OpenConfigTable::has_conditions`).
- **Açılışta uyarı:** `resources/src/load.rs` `load_from` -> `check_unnamed_columns` ->
  `empty_unnamed_columns`. Avatar alanı yüklüyken:
  - depot tablosu doluyken hiçbir depot'ta özel açılış yoksa: `SPECIAL_PASSIVES_COLUMN`;
  - cadılık topic tablosu doluyken hiçbir `ModifyAbility`'de koşul yoksa: `HEXENZIRKEL_CONDITION_COLUMN`.
  - Log: `WARN open_shen_resources::load: resources: no row fills <kolon>; the client version may
    have renamed it`. Sunucu yine açılır (hata değil, uyarı).
- **Gerçek pack tuzak testi:** `resources/tests/load.rs`
  `the_real_pack_fills_the_special_passives_and_the_hexenzirkel_condition`: Yae depot `5801`'in
  özel açılışlarında grup `5851` var mı ve en az bir `ModifyAbility` koşullu mu.
- **Cadılık sayısı pack'ten:** `world-ability/src/lib.rs` `set_hexerei_level` ->
  `set_team_counter_values` (her `team_updated`'te hem `SGV_HexenzirkelLevel` hem
  `SGV_MoonPhaseLevel`); `hexenzirkel_level` (GameData/scene yoksa 0) ->
  `hexenzirkel_members(topics, avatar_ids)`: aktif takımda `HexenzirkelTopicExcelConfigData`'da
  satırı olan avatar sayısı. 7.2'de topic tablosunun 12 avatarı eski `HEXEREI` dizisiyle birebir
  aynı (madde 7a `hex5.txt`), davranış değişmedi.

**Tasarım kararları (neden başka yol değil):**
- Upstream'in hazır listesi `TeamCounterAvatars` (player-core `team/counters.rs`, ACC-191) kullanılmadı:
  world-ability player-core'a bağımlı değil ve iki crate kardeş (ikisi de `ecs` seam'ine dayanıyor).
  Bağımlılık eklemek yerine aynı kaynak (topic tablosu) okundu; `grant/mod.rs` `hexenzirkel_member`
  da aynı kaynağı okuyor.
- Yapıya göre otomatik bulma (bilinmeyen anahtarlar arasında `proudSkillGroupId` taşıyan diziyi ya da
  değeri `Hexenzirkel` olan alanı aramak) yapılmadı: `#[serde(flatten)]`/özel deserializer gerekirdi,
  sandbox'ta derlenemeyen kodda risk; upstream da `alias` yolunu kullanıyor.
- Uyarı hata değil: 7.3 pack'i bir kolonu gerçekten kaldırırsa sunucu yine açılmalı.

**Bilinen sınırlar (7.3'te akılda tut):**
- Uyarı yalnız kolon **tamamen** boşsa çıkar. 7.3 iç anahtarları da değiştirirse (ör.
  `proudSkillGroupId`), açılışlar dolu ama grupları 0 gelir: uyarı çıkmaz, pasifler yine kaybolur.
  Bunu gerçek pack testi yakalar (grup 5851'i arıyor); 7.3 pack'inde mutlaka çalıştır.
- Koşulun **değeri** değişirse (`Hexenzirkel` yerine başka bir dize), `has_conditions` doğru kalır,
  uyarı çıkmaz; `grant/mod.rs` `condition_holds` bilinmeyen koşulu "sağlanmadı" sayar ve cadılık
  satırları kimseye uygulanmaz. Gerçek pack testi bunu **yakalamaz**; 7.3'te bir cadılık
  karakterinin (ör. Albedo, Varka) cadılık logunu (`Hexenzirkel ... applied`, debug) kontrol et.

**Testler ve kapı (kullanıcının Windows makinesi, 2026-12-17):**
- `cargo build` geçti (uyarılar eskiden beri: bootstrap `counter`/`gauge`, gadget `on_avatar_hidden`).
- Geçti: resources `a_skill_depot_reads_its_special_passives_under_the_plain_and_the_7_2_name`,
  `a_modify_ability_reads_its_condition_under_its_plain_name`,
  `a_column_no_row_fills_reads_as_unnamed_until_a_row_fills_it`, gerçek pack testi (2.13 sn);
  world-ability `the_hexenzirkel_level_counts_the_party_members_with_a_topic_row` (ve eski
  `a_modify_ability_with_the_hexenzirkel_condition_applies_to_a_member`).
- `cargo clippy -p open-shen-resources -p open-shen-world-ability --all-targets -- -D warnings` temiz.
- Çalıştırılmadı: `cargo fmt --all --check` (sandbox'ta stable rustfmt ile değişen dosyalar temiz),
  tam workspace kapısı.
- **Gerçek pack testleri nasıl çalışır:** PowerShell'de
  `$env:OPEN_SHEN_TEST_PACK = "C:\Users\Boem\Desktop\Open-Shen\pack\7.2"` (sunucunun yolu
  `resources/open-shen.example.toml` satır 27 `path = "pack/7.2"`; `.bat`'ta pack yolu yok; içteki
  `pack/7.2/7.2.0` kullanılmıyor). Değişken yalnız o pencerede geçerli. **Verilmezse gerçek pack
  testleri atlanır ama `ok` görünür** (ilk denemede böyle oldu); yanlış yolda
  `LoadError([Io { path: "pack.toml", ... NotFound }])` ile düşer.

**Oyunda doğrulandı (CATALOGUE ACC-904, iki kontrol de işaretli, 2026-12-17):**
- Açılış logunda `no row fills` yok (pack açılışta dört kez yükleniyor: multi, game, sdk ve quest
  alanları; hiçbirinde yok).
- Yae'nin Witch's Revelation pasifi açık; Varka'da 4'lü A Day Carved From Rising Winds kritiği (+%20).
- Takım Bonusu > Cadılık sekmesi patch öncesiyle aynı. Patch öncesi ekranlar (kullanıcı):
  yalnız Varka -> "Grupta 1 Cadılık karakteri var", 2'li etki "Cadılık: Saklı Ayin" kapalı;
  Varka + Nicole + Durin + Venti -> 4, "Etkinleştirildi". Panel muhtemelen ACC-191'in
  `TeamHexenzirkelChangeNotify`'ını okuyor, SGV'yi değil; bu yüzden ikinci kontrol savaşta:
  Saklı Ayin etkisi tek cadılık karakteriyle gelmiyor, ikincisi girince geliyor.

**Dosyalar:** resources `src/{load.rs,excel/avatar/mod.rs,binout/talent.rs,INDEX.md}`,
`tests/load.rs`; world-ability `src/lib.rs`, `INDEX.md`; `docs/CATALOGUE.md` ACC-904 (bölüm 1.34,
ACC-907'nin altında); bu dosya. CHECKLIST'e satır eklenip doğrulanınca geri çıkarıldı (net değişiklik yok).

### 18. Upstream v0.1.6 merge ve küçük temizlik (ÇALIŞIYOR, YÜKLENDİ, 2026-12-17)

**Güvenlik önlemleri (kullanıcı istedi, "kafam rahat olsun"):**
- GitHub'da yedek dal **`backup/7.2-before-upstream`** -> `70f6db1` (madde 17'nin son hâli, merge
  öncesi). Bir şey ters giderse: `git switch work/current-state && git reset --hard
  origin/backup/7.2-before-upstream` (yalnız PC'de; GitHub'daki dalı geri almak için Claude'a söyle).
- Kullanıcı `data` klasörünü (`data/accounts.db`, `data/region-dev.db`; yollar
  `resources/open-shen.example.toml` satır 45 ve 99) merge'den önce kendi `backup` klasörüne kopyaladı.
  Upstream'de veritabanı migration'ı değişmedi; yine de yeni sunucu bir kez çalışınca eski kodla
  kayıt uyumu garanti değil.

**Merge (sandbox):** `work/current-state` (`70f6db1`) + `upstream/main` (`9fdc74e6d`, v0.1.6, 60
commit). Tek çakışma `crates/open-shen-resources/src/INDEX.md`'deki `load.rs` satırıydı; iki tarafın
açıklaması birleştirildi ("the client codec checked at load" + bizim `empty_unnamed_columns`).
Merge commit'i `Merge upstream v0.1.6 into work/current-state`.
- Upstream'den gelenler (bizi ilgilendiren): sürüm `0.1.6`; `resources/open-shen.example.toml`
  `accept_versions = ["7.2", "7.3"]`; gate ve dispatch `v73` özelliğiyle derleniyor (submodule
  `crates/open-shen-proto` `043fb2c`, `src/open-shen-client` `3bc40b6`; **`git submodule update
  --init --recursive` şart**); `ResourcePack` artık pack'in istemci codec'ini yüklerken kontrol
  ediyor (`ClientCodec`, `for_tests("7.2.0")` geçerli); gacha banner'ları, etkinlik takvimi, hide
  and seek/gcg tavern 7.2 öncesi ayrımı, gerçek pack testlerinin satır sayıları sürüme göre.
- Upstream kodu bizim kod yollarımıza dokunmuyor (tek ortak dosya `load.rs`, çakışmasız).

**Merge'ün üstündeki temizlik commit'leri:**
- `refactor(player-core)`: `gm_rewrite` `item/relic/upgrade.rs`'te test modülünün üstüne
  (`items_after_test_module` gitti).
- `refactor(world-gadget)`: yorum satırındaki hook ve `client::on_avatar_hidden` silindi
  (derlemedeki `on_avatar_hidden is never used` uyarısı gitti); `owner_left_scene`'deki yorum yeni
  davranışa göre yazıldı (gizli avatar sahneden çıkınca da bildirim yok).
- `chore(player-core)`: checkpoint'ten kalan `rustfmt` farkları (`avatar/skill/mod.rs`,
  `commands/relic.rs`, `item/relic/upgrade.rs`). Sandbox'ta stable rustfmt ile bizim bütün `.rs`
  dosyalarımız artık temiz.
- `fix(world-gadget)`: upstream testi `a_switched_out_avatar_owner_tells_the_scene_each_time_it_leaves_view`
  madde 1a'dan beri (2026-12-15) **kırmızıydı** (tam test kapısı hiç çalışmadığı için görülmedi);
  bilinçli davranışa göre `a_switched_out_avatar_owner_keeps_its_gadgets_each_time_it_leaves_view`
  oldu (gizlenen avatar bildirim göndermez).
- `docs`: player-core `INDEX.md`'ye `relic` (`relic.rs`); world-gadget `INDEX.md` switch-out
  satırı; CATALOGUE CMB-88 (Hexenzirkel satırları artık üyeye uygulanıyor, ACC-904) ve **WLD-263**:
  metin "switch-out'ta by-owner gadget'lar kalır" oldu, eski işaretli kontrol (switch-out'ta
  `EvtLocalGadgetOwnerLeaveSceneNotify`) silindi, yerine işaretsiz yeni kontrol (Furina'nın Salon
  üyeleri değişimden sonra saldırmaya devam eder; co-op'ta misafir de görür, notify yok). CHECKLIST
  Batch 1 sayısı 188 -> 189.
- Bu dosya.

**Teslim yöntemi: git bundle (patch değil).** Merge 60 upstream commit'i ve iki submodule ilerlemesi
taşıdığı için patch uygun değil. `upstream-0.1.6.bundle` dosyası kullanıcıya verildi; içinde
upstream commit'leri + bizim merge ve temizlik commit'leri var, hash'ler sandbox'takiyle aynı.
PC'de:
```powershell
git bundle verify upstream-0.1.6.bundle
git fetch upstream-0.1.6.bundle test/upstream-0.1.6:test/upstream-0.1.6
git switch test/upstream-0.1.6
git submodule update --init --recursive
```
Geri dönüş: `git switch work/current-state` (o dal hiç değişmedi). "Yükle" denince Claude aynı
commit'leri `work/current-state`'e, upstream'in `main`'ini `main`'e push'lar; PC
`git switch work/current-state && git pull` ile hizalanır (hash'ler aynı olduğu için ileri sarar).

**PC sonuçları (2026-12-17, bundle `test/upstream-0.1.6` üzerinde, 7.2 istemci):**
- `cargo build` geçti (5 dk 31 sn; `on_avatar_hidden` uyarısı gitti, yalnız upstream'in bootstrap
  uyarısı kaldı). `cargo test`: world-gadget `switched_out` 3/3; resources 1299 + gerçek pack 151
  (`OPEN_SHEN_TEST_PACK`, ~8 dk); world-ability 513 + 2; player-core 1164 geçti, 1 kırmızı:
  `proto::tests::schema_matches_the_lock_file`. **Sebep Windows satır sonu:** depoda `* text=auto`,
  `git ls-files --eol` -> `i/lf w/crlf`; test diskteki CRLF dosyayı üretilen LF metinle harfiyen
  karşılaştırıyor. Dosyaya ne biz ne upstream dokundu. **Windows'ta bütün `schema.lock` testleri
  böyle kırmızı çıkar; beklenen, `OPEN_SHEN_BLESS_LOCK` çalıştırılmaz.**
- `cargo clippy -p open-shen-resources -p open-shen-world-ability -p open-shen-world-gadget -p
  open-shen-player-core --all-targets -- -D warnings` tamamen temiz (`items_after_test_module` gitti).
- `OPEN_SHEN_BLESS_COMMANDS=1 cargo test -p open-shen -p open-shen-game command_reference` geçti,
  `COMMANDS.md` yeniden üretildi (`relic` girdi; ayrı `docs` commit'i). Upstream'in
  `open-shen` `tests/deploy_files.rs`'inde Windows'ta 3 "never used" uyarısı (bizimle ilgisiz).
- Oyunda doğrulandı: giriş normal; madde 7/9/11/13-17 kontrolleri (cadılık pasif ve set kritiği,
  Moonsign, Yae, `build`, `give weapons all`, `element`, `talent reset`, Takım Bonusu > Cadılık)
  çalışıyor; WLD-263 yeni kontrolünün tek oyunculu kısmı (Furina'nın Salon üyeleri değişimden sonra
  saldırıyor) işaretlendi, co-op kısmı ayrı ve işaretsiz.

**Yükleme (kullanıcı "yükle" dedi, 2026-12-17 22:37):**
- GitHub `main`: `cfa932429` (upstream v0.1.5) -> `9fdc74e6d` (upstream v0.1.6), ileri sarma; bizim
  hiçbir değişikliğimiz yok, `main` hâlâ upstream'in kopyası.
- GitHub `work/current-state`: `70f6db1` -> test dalının son hâli, ileri sarma. İlk ebeveyn zinciri:
  `d3976ba91` merge (`Merge upstream v0.1.6 into work/current-state`), `7981d519e`
  refactor(player-core) `gm_rewrite`, `29ee356ea` refactor(world-gadget) ölü hook, `c50d09578`
  chore(player-core) rustfmt, `c073636a3` fix(world-gadget) WLD-263 testi, `cf6c4b3a2` docs
  (INDEX'ler, CMB-88, WLD-263), `a98a40a07` docs (madde 18), `8e5dd4c0e` docs (PC sonuçları),
  `66d20f17c` docs (`COMMANDS.md` `relic`), ardından bu notun commit'i.
- GitHub `backup/7.2-before-upstream` -> `70f6db1` olduğu gibi duruyor (silinmedi).
- Push bundle'daki commit'lerle aynı hash'lerle yapıldı; bu yüzden PC'deki `test/upstream-0.1.6`
  dalı GitHub'daki `work/current-state`'in atası, `git pull` ileri sarar.

**PC eşitleme (push'tan sonra, kullanıcıya verildi):**
```powershell
cd C:\Users\Boem\Desktop\Open-Shen
git restore docs/wiki/COMMANDS.md          # bless'in yerel kopyası; aynısı GitHub'da
Remove-Item commands.patch, upstream-0.1.6.bundle
git switch work/current-state
git pull                                   # 70f6db1'den ileri sarar
git submodule update --init --recursive
git branch -d test/upstream-0.1.6
git log --oneline -1                       # GitHub'daki son commit
```
Derleme gerekmez: kod test dalıyla aynı (yalnız `CLAUDE.md` farklı).

**Bu turdan öğrenilenler:**
- Upstream merge'ü gibi çok commit'li ve submodule ilerleten işler **patch ile değil git bundle
  ile** verilir; kullanıcı ayrı bir test dalında dener, `work/current-state` değişmez, hash'ler aynı
  kaldığı için push sonrası `git pull` ileri sarar. Bundle hazırlama:
  `git bundle create x.bundle <dal> ^<kullanıcının HEAD'i> ^<origin/main>`, kontrol için temiz bir
  klonda `git bundle verify` + `git fetch x.bundle <dal>:<dal>`.
- Merge commit adı sandbox'taki geçici dal adını taşımasın: `git commit-tree <tree> -p <bizim> -p
  upstream/main -m "Merge upstream vX into work/current-state"`, üstündeki commit'ler cherry-pick.
- Riskli işten önce GitHub'da yedek dal (`backup/...`) ve kullanıcının `data` kopyası.
- Tam paket testleri (filtresiz) kırmızı upstream testleri yakalar (WLD-263 testi 2 gün kırmızıydı);
  büyük işlerden sonra bizim paketlerin hepsini filtresiz çalıştır. Windows'ta `schema.lock`
  testleri satır sonu yüzünden hep kırmızı.

**Ön test listesi (yapıldı):**
- `cargo build`; `cargo test -p open-shen-world-gadget switched_out`;
  `cargo test -p open-shen-resources`, `-p open-shen-world-ability`, `-p open-shen-player-core`
  (`OPEN_SHEN_TEST_PACK` verilerek); `OPEN_SHEN_BLESS_COMMANDS=1 cargo test -p open-shen -p
  open-shen-game command_reference` (`relic` sayfaya girer; çıkan `COMMANDS.md` farkı Claude'a
  gönderilip ayrı `docs` commit'i olur); clippy bizim paketler için.
- Oyunda (7.2): giriş; madde 7/9/11/13-17 kontrolleri (cadılık pasif/set, Moonsign kritiği, Yae,
  `build`, `give weapons all`, Perpetual mekaları, `element`, `talent reset`, Takım Bonusu >
  Cadılık); yeni WLD-263 kontrolü (Furina'nın Salon üyeleri).

### 19. 7.3 denemesi: kendi 7.3 kurulumumuz (ÇALIŞIYOR, DEVAM EDİYOR, 2026-12-18)

**Madde 24'ten sonra:** bu maddenin ve madde 20'nin protokol düzeltmeleri upstream'de; `proto73.ps1` tek alana indi.

Kullanıcı upstream'in 7.3 desteğini beklemeden 7.3'te karakter mekaniklerini ve Abyss'i denemek
istedi; eksikleri birlikte düzeltip upstream'in asıl desteği gelince ona geçeceğiz. Yapılacak bütün
testler kökteki **`TESTLER.md`**'de (Türkçe, işaretli liste).

**Yedek:** GitHub'da `backup/7.2-final` -> `b15db3d` (7.3 öncesi son hâl). Kullanıcı 7.2 oyun
klasörünü de yedekledi. 7.2 kayıtları `data/`'da duruyor; 7.3 `data73/` kullanıyor.

**İstemci güncellemesi (ders):** Launcher 66 GB ses paketi indirmek istedi; sebep oyun klasöründeki
`<..._Data>\Persistent\audio_lang_14` dosyasında dört dilin yazması. Dosyayı elle düzenlemek
launcher'ın dosya silip yeniden indirmeye başlamasına yol açtı; kullanıcı sonunda kendisi çözdü.
Kullanıcının interneti kısıtlı: büyük indirmeden önce boyutu sor, launcher dosyalarına elle dokunma
önerme. 7.3 oyun klasörü: `C:\Users\Boem\Desktop\7.3` (exe'den açılır, launcher'dan değil).

**7.3 pack'i:** kullanıcının `Open-Shen/resources` (gizli depo; Claude'un erişimi yok, kullanıcının
var) erişimi var. `git clone --depth 1 https://github.com/Open-Shen/resources.git
Open-Shen-Resources` (Masaüstü). HEAD `206a381a3`, etiket `v7.3.0+202612152045`; `src/versions/7.3.0`,
`sources.toml` animegamedata2 `ea9e3093` (7.3), Lua 7.1 dönemi (`lua_era = "7.1"`). `resources/` zaten
7.3 ile senkronlu, ek indirme yok. Derleme:
```powershell
cd C:\Users\Boem\Desktop\Open-Shen-Resources\tools; cargo build --release --locked; cd ..
tools\target\release\open-shen-pack.exe build --version 7.3.0 --out packs\7.3.0
Copy-Item -Recurse packs\7.3.0 C:\Users\Boem\Desktop\Open-Shen\pack\7.3
```
`pack.toml`: `format = 2`, `format_minor = 26`, `client_version = "7.3.0"` (sunucu daha yeni
`format_minor`'ı kabul ediyor, `pack/manifest.rs` testi). Araç sessiz çalışıyor; başarı
`packs\7.3.0` klasörünün oluşmasıyla anlaşılır (önce `.partial`'a yazar).
- Gerçek pack tuzak testi 7.3'te geçti (`the_real_pack_fills_...`, 1 passed): madde 17'nin iki
  kolonu 7.3 pack'inde de okunuyor (pack aracının isim haritaları onları çeviriyor), `alias`
  gerekmedi. Açılışta `no row fills` yok.
- Açılış uyarıları 7.2'dekilerle aynı türde: `1224 listed block scripts of 1141 scenes are not in
  the pack` (7.2 pack'inde 1.467; Lua 7.1 dönemi, bilinen), quest share config, `optional table is
  absent`, `QuestCoopPoint`.

**Sunucu config'i:** `resources/open-shen-7.3.toml` (depoda): örnekten farkı `pack/7.3`,
`sqlite://data73/...`, `accept_versions = ["7.3"]`, `[gate] log_packets = true`, `[game.console]
chat = true`. `data73/` `.gitignore`'da. Kullanıcı `data`'yı `data73`'e kopyaladı (mevcut karakterle
giriş; yeni hesap açma yolundaki `SetPlayerBornDataRsp` 7.3'te eşlenmemiş). Çalıştırma (kırmızısız,
log dosyaya). **2026-12-19'dan beri kullanıcı PowerShell 7 (`pwsh` 7.7.1) kullanıyor ve sunucuyu
kökteki `sunucu73.bat` ile açıyor** (çift tık; `%~dp0` ile depo kökü, `pwsh` yoksa uyarıp durur,
`RUST_LOG=info,open_shen_gate=debug,open_shen_game=debug`, yani loglarda paket satırları hep var).
Bat'ın çalıştırdığı komut:
```powershell
cargo run -p open-shen --bin open-shen -- --config resources/open-shen-7.3.toml 2>&1 | Tee-Object -FilePath sunucu73.log
```
`pwsh`'te `Tee-Object` UTF-8 yazar (5.1'de UTF-16 yazıyordu, log iki kat büyüktü ve sandbox'ta
`iconv -f UTF-16` gerekiyordu), stderr kırmızı görünmez, `Set-Content -Encoding utf8` BOM eklemez.
Betikler `.\proto73.ps1` ile çalışır. Windows PowerShell 5.1'de aynı komut
`cmd /c "cargo run ... 2>&1" | Tee-Object -FilePath sunucu73.log` (yoksa stderr satırları zararsız
ama kırmızı `NativeCommandError`), betik `powershell -ExecutionPolicy Bypass -File .\proto73.ps1`,
dosya yazmak için `[IO.File]::WriteAllText` (`Set-Content -Encoding utf8` BOM ekler).

**İstemci yaması:** `cargo build --release -p open-shen-client` -> `openshen.dll`, CLIENT.md'deki gibi
kuruldu (`console = "shown"`: örnek dosyadaki `console = "hidden"` satırı değiştirilir, ikinci satır
eklenmez; tekrar eden anahtar bütün config'i geçersiz kılar). `open-shen-patch.log`: bütün imzalar
7.3'te bulundu (`ServerKeyLoad`, `SignCheck` candidate 0; `PtrToStringAnsi`, `SdkRsaEncrypt`,
`MakeInitialUrl`, `BrowserLoadUrl`, `ErrorDialog`, `GoHome`, `ClearOnBackHome`, `Reconnect`
candidate 1), `patched: 13 hooks`, `keys: Fetched`, `server key swapped`, `SignCheck: reported valid`.
**Giriş çalıştı** (upstream'in henüz oyunda denemediği V1): oturum `version=V73 uid=100000000`,
dünya yüklendi, hareket, ping, RTT.

**GM modu (ÇALIŞIYOR, 2026-12-23):** `mods/open-shen-gm.dll` (open-shen-tools'un overlay'i, `config.toml`
`chainload = ["mods/open-shen-gm.dll"]`). 2026-12-18'de kurulu olan panel 0.1.2'ydi (sha256 `204B018C...`) ve
7.3'te `game hooks failed, the GM button and transport are off: no match for NetworkManager.Tick` veriyordu;
0.1.0-0.1.2 7.3'te yüklenmiyor. 0.1.3 (2026-12-15) Global 7.2 ve 7.3'te çalışıyor; kullanıcı kurdu ve oyunda
çalıştığını söyledi (hangi komutların denendiği yazılmadı).
- Sürüm listesi ve sha256'lar `https://autopatch.openshen.net/manifest/gm`, dosya
  `https://autopatch.openshen.net/gm/<sürüm>`. İnen dosyanın hash'i listeyle karşılaştırılır, sonra oyun kapalıyken
  `C:\Users\Boem\Desktop\7.3\mods\open-shen-gm.dll` olarak konur; `config.toml` değişmez. Hangi panelin hangi
  istemcide yüklendiği herkese açık `Open-Shen/ys-compass` deposunda, `crates/compass-core/src/openshen/gm.rs`
  (`LEGACY`, `fits`). Oyun güncellenip panel yine kaybolursa ilk iş burada yeni sürüm aramak.
- **Sohbet konsolu da çalışıyor:** `[game.console] chat = true`, arkadaş listesinde "Server"a sohbetten komut
  (sunucu penceresine `stdin` ile de yazılabilir; orada `@s` yok, uid ya da `target`).

**Yerel protokol düzeltmeleri (submodule `crates/open-shen-proto`, yalnız kullanıcının PC'sinde):**
Protokol deposu `Open-Shen/protocol` gizli; Claude push edemez ve okuyamaz. Kullanıcı gereken
klasörleri zip'leyip gönderir (`v72`, `v73`, `base`, `scripts`, `protocol.toml`, `names.toml`;
~3.5 MB). Taban `043fb2c`. Düzeltmeler submodule'de commit'lenmez; `git submodule update` onları
siler. **2026-12-19'dan beri hepsi kökteki `proto73.ps1` ile uygulanır** (madde 20): betik submodule'ü
temizleyip bütün düzeltmeleri baştan yazar; aşağıdaki tek tek komutlar geçmiş için duruyor, artık
kullanılmaz. Upstream kendi eşlemesini çıkarınca atılırlar (`git -C crates\open-shen-proto checkout -- .`).
1. **`AttackResult.defense_id` (2026-12-18, oyunda doğrulandı: canavarlar hasar alıyor).**
   Belirti: düşmanlar hasar almıyordu. `EVT_BEING_HIT`'te `damage`, `attacker_id` vardı ama
   `defense_id` yoktu; `_unknown` field 9 varint `268435629` = kategori 2 (Monster) sıra 173.
   Sunucu `defense_id` 0 okuyunca `DefenderMissing` (`world-combat/src/hit/mod.rs`
   `locate_parties`), vuruşu `critical_rand = u32::MAX` ile geri yolluyor (test
   `a_missing_defender_forwards_with_max_critical_rand`). 7.3 dump'ında alan `uint32 LHLDIDGNGBF = 9;`
   (bellek 0xAC, `attacker_id` 0xB0; 7.2'de `defense_id` 0xA4, `attacker_id` 0xAC). Derleme uyarısı
   `v73: 1214 base fields` -> `1213`. `recompute_damage = false` olduğu için sunucu istemcinin
   `damage`'ını kullanıyor; temel hasar için başka alan gerekmedi.
   ```powershell
   cd C:\Users\Boem\Desktop\Open-Shen\crates\open-shen-proto
   $ok = 'uint32 LHLDIDGNGBF = 9;'; $yeni = 'uint32 defense_id = 9;'
   foreach ($f in 'v73\proto\cmd_fight.proto', 'v73\autogenerated\all.proto') {
     $t = [IO.File]::ReadAllText("$PWD\$f"); [IO.File]::WriteAllText("$PWD\$f", $t.Replace($ok, $yeni))
   }
   $a = [char]0x21E8; $f = 'v73\raw\nameTranslation.txt'
   $t = [IO.File]::ReadAllText("$PWD\$f")
   [IO.File]::WriteAllText("$PWD\$f", $t.Replace("LHMGOBPNLPD${a}SnowRaceCombatEnterInfo", "LHLDIDGNGBF${a}defense_id`r`nLHMGOBPNLPD${a}SnowRaceCombatEnterInfo"))
   git diff --stat   # 3 files changed, 3 insertions(+), 2 deletions(-)
   ```
   Aynı mesajın diğer eşlenmemiş alanları (ileride gerekirse): field 7 `FAGEBDNABJB` (istemci hep
   0xFFFFFFFF yolluyor), 8 `LKPIJFLFBAP` (1), 1053 `HFDLKINCBDO` (1-12 arası sayaç; `attack_count`
   adayı), 1687 `LIHHEPGOGGN` float (değeri `damage`'a eşit), 1136 `MJHKDAGDGAB` float (12.5, 17.5),
   838 `CKBJCGJPCJP`, 314 `KGJGFLGNEON` (1), 1799 `LEEOBMGJEPE`. `recompute_damage` açılırsa
   `amplify_reaction_type`, `attack_count`, `attack_timestamp_ms`, `critical_rand` da gerekir.
2. **`AbilityMetaAddSpecialEnergyValue` (2026-12-18, oyunda doğrulandı: Skirk'ün Serpent's
   Subtlety göstergesi E ile doluyor, ulti açılıyor).** Belirti: E'den sonra gösterge 0'da kalıyor,
   ulti açılmıyordu; `energy @s` ile doldurunca ulti çalışıyordu (sunucu -> istemci yönü sağlam).
   Sebep: 7.3'te mesaj hiç eşlenmemişti. Argüman 25 (`ABILITY_META_ADD_SPECIAL_ENERGY_VALUE`) `v73`
   enum'unda var ama payload mesajı şifreli adıyla (`AKPADLIMLAL`) kalmış; isimsiz ve referanssız
   olduğu için `sort.ts` onu `v73/proto/`'ya almıyor, sunucu payload'ı çözemiyor (`invoke/meta.rs`
   `add_special_energy_delta` hiç çalışmıyor). Gate logunda `"argument":"ABILITY_META_ADD_SPECIAL_ENERGY_VALUE",
   "raw":"VTMzs78="` = `0x55` (alan 10, wire 5) + float `-1.4` (Seven-Phase Flash akışı, 0,2 sn'de bir;
   bitişte `-100`). 7.2'de alan 5'ti (`ANFDDDHPLLD`/`OPIEHOEDKIM`, 7.2'de de dökümde yoktu, çalışma
   zamanı izinden elle eklenmişti: `docs/agents/009_PROTO_V72.md`). 7.3 `all.proto`'da tek alanı
   `float ... = 10` olan tek mesaj `AKPADLIMLAL { float PEOIFGBFCJG = 10; // 0x18 }`, ofset 7.2'yle
   aynı. Mavuika'nın Fighting Spirit'i de aynı yoldan gider (denenmedi, aynı düzeltmeyle çalışmalı).
   ```powershell
   cd C:\Users\Boem\Desktop\Open-Shen\crates\open-shen-proto
   $n = "`r`n"; $a = [char]0x21E8
   function Duzelt($f, $eski, $yeni) {
     $p = "$PWD\$f"; $t = [IO.File]::ReadAllText($p)
     $adet = ($t.Length - $t.Replace($eski, '').Length) / $eski.Length
     if ($adet -ne 1) { Write-Host "ATLANDI ($adet eslesme): $f" -ForegroundColor Red; return }
     [IO.File]::WriteAllText($p, $t.Replace($eski, $yeni)); Write-Host "tamam: $f"
   }
   Duzelt 'v73\autogenerated\all.proto' 'message AKPADLIMLAL {' 'message AbilityMetaAddSpecialEnergyValue {'
   Duzelt 'v73\autogenerated\all.proto' 'float PEOIFGBFCJG = 10;' 'float special_energy_delta = 10;'
   Duzelt 'v73\proto\cmd_ability.proto' "${n}message AbilityMetaReInitOverrideMap {" "${n}message AbilityMetaAddSpecialEnergyValue {${n}  float special_energy_delta = 10;${n}}${n}${n}message AbilityMetaReInitOverrideMap {"
   Duzelt 'v73\raw\nameTranslation.txt' "AKPBPMCLJBF${a}monster_config_id" "AKPADLIMLAL${a}AbilityMetaAddSpecialEnergyValue${n}AKPBPMCLJBF${a}monster_config_id"
   Duzelt 'v73\raw\nameTranslation.txt' "PEPFFOEHLGG${a}width" "PEOIFGBFCJG${a}special_energy_delta${n}PEPFFOEHLGG${a}width"
   git diff --stat   # 1 ve 2 birlikte: 4 files changed, 11 insertions(+), 4 deletions(-)
   ```
   Komut her değişikliği tek eşleşmeyle kontrol eder; ikinci kez çalışırsa yalnız `ATLANDI` der.

**Aday (ileride):** `AbilityMetaModifierDurabilityChange` (argüman 16) 7.3'te alan adları şifreli:
`bool LJLFOLJGHMP = 9; float OIPIDMNJOFH = 3; float EICBBELDAGF = 7;` (`v73/proto/cmd_ability.proto`).
7.2'de `reduce_durability` 5 ve `remain_durability` 9 idi ve sunucu ikisini de okuyor (`invoke/meta.rs`
`durability_change`); 7.3'te ikisi de 0 gelir ve sunucu modifier'ın dayanıklılığını tutar. Bir kalkan
ya da element aurası "hiç bitmiyor / hemen bitiyor" gibi bir belirti çıkarsa ilk bakılacak yer burası;
hangi float'ın hangisi olduğu logda değerlerden (sabit oran mı, azalan kalan mı) çözülür.

**Yöntem (sonraki 7.3 sorunları için):** `log_packets` açıkken gate her paketi JSON yazar; 7.3'te
eşlenmemiş alan `_unknown` (`field`, `wire`, `data` base64) olarak görünür. Değeri çöz (varint ya da
little-endian float; entity id'de kategori `id >> 27`), `v73/proto/*.proto`'da mesajın şifreli
alanıyla numarasından eşleştir, `v72/autogenerated/all.proto`'daki bellek ofsetleriyle (`// 0xAC`)
karşılaştır. Eksik komutların listesi PC'de derleme raporunda:
`target\debug\build\open-shen-proto-v73-<hash>\out\v73.report.txt` (674 komut eksik; çoğu
sunucunun kullanmadığı paketler).
- Ability invoke payload'ları için ikinci belirti: alan değil **mesajın tamamı** eşlenmemişse log
  `_unknown` değil `"argument":"<ARGÜMAN>", "raw":"<base64>"` gösterir. Base64'ün ilk baytı tag'dir
  (`alan = bayt >> 3`, `wire = bayt & 7`; wire 5 = 4 baytlık float). Sonra `v73/autogenerated/all.proto`'da
  aynı numara ve tipte tek alanlı mesajı ara (madde 19 düzeltme 2'deki gibi), 7.2 ofsetiyle doğrula.
  Logdan satır çekme: `Select-String -Path sunucu73.log -Pattern '<ARGÜMAN>' | Select-Object -Last 10 |
  Out-File x.txt -Encoding utf8` (sunucu `.bat` ile açıkken log dosyası kilitli; önce kapat).

**Durum ve sıradaki:** giriş, dünya, sohbet konsolu, hasar, bizim 7.2 düzeltmelerimiz (A2: cadılık
pasifleri ve setleri, Varka, Night of the Sky's Unveiling kritiği, Yae/Wriothesley ekleri) ve
Skirk'ün göstergesi çalışıyor. Kalan testler `TESTLER.md` A1, A3-A6.

### 20. 7.3 protokol eşlemeleri: Abyss, harita noktaları, enerji küresi (ÇALIŞIYOR, 2026-12-19)

**Şikâyetler (7.3, hepsi aynı kökten):** (1) haritada bütün heykeller, waypoint'ler ve zindan girişleri
kilitli (zindan paneli "Macera Rütbesi 10'da açılır" diyor, oyuncu 60), Abyss portalı her girişte
yeniden açılmak zorunda, `unlockmap` "0 nokta açıldı" diyor; (2) Abyss'te "0. Kat – 0. Oda", soldaki
yıldız şartları "Stage conditions to be met"; (3) yetenek vuruşları enerji küresi düşürmüyor (Wavebinder'da
fark edildi, aslında her yerde); (4) Abyss her odadan sonra "Mücadele Sona Erdi" ile bitiyor;
(5) Epochal Advent'in 4'lü kritiği stat ekranında yok.

**Sebep:** sunucu her şeyi doğru gönderiyordu; alanların 7.3 numarası eşlenmemişti, gate bu alanları
kodlarken atıyordu (ör. `GetScenePointRsp` 76 bayt gidiyordu, açık 857 nokta yoktu). Sunucunun kaydı
sağlamdı (`unlockmap` bu yüzden 0 diyor). (5) hata değil: set yalnız Cryo hasarının kritiğini artırıyor,
vuruş anı efekti (madde 9, 12).

**Düzeltmeler (`proto73.ps1`, depo kökü, yalnız fork):** submodule'ü `git checkout -- .` ile temizler,
madde 19'un iki düzeltmesini ve aşağıdakileri uygular, her değişikliğin tam bir kez eşleştiğini
denetler. Sonuç `6 files changed, 53 insertions(+), 21 deletions(-)`, yeşil "tamam".
- Eşlenmemiş ability payload'ları, `v73/proto/cmd_ability.proto`'ya eklenir: `AbilityActionGenerateElemBall`
  (`BCLHGKBFEAC`: pos 6, rot 7, room_id 1; logdaki `raw` ve 7.2 ofsetleriyle doğrulandı; log belirtisi
  `element balls without their payload`), `AbilityActionSummon` (`BNEPKKALDFA`: rot 2, pos 7),
  `AbilityMetaSetModifierApplyEntityId` (`IMNIKOEENOM`: apply_entity_id 7). Son ikisi logdaki `raw`
  satırlarından; oyunda ayrıca denenmedi.
- `GetScenePointRsp.unlocked_point_list` = `NPGLBLKMNEE` (alan 15). Dokuz listeden üçü
  (`CJOOCAOBGIG`, `CLLOHJIKAIM`, `KGMHKJFACPI`) `ScenePointUnlockNotify`'la ortak anahtar, yani gizli/
  kilitli listeler (aynı ad = aynı anahtar). Kalan beşten açık liste oyunda tek tek denendi:
  `HJCDGEJBNDM`, `PDGKDOAPCOD`, `KHJODLFJBAC`, `OBEDMNKKLJE` değil. Diğer listeler (gizli, kilitli,
  grup sınırsız, zindan girişi keşif listeleri) eşlenmedi; belirti çıkarsa kalan anahtarlar bunlar.
- Abyss (`cmd_tower.proto`), aynı tipte ikişer alan, oyunda doğrulandı: `TowerCurLevelRecord`
  `cur_floor_id` = `JILNBLPGEBH`, `cur_level_index` = `NMBKIBILIDC`; `TowerLevelEndNotify`
  `next_floor_id` = `BHCIOONLPMH`, `continue_state` = `OLALNBJJMBE` (ilk tahminin tersi);
  `TowerLevelStarCondData` `star_cond_index` = `EKCBFEGPFEB`, `cond_value` = `ICPNPGAHDLM`.
  Betikteki `-KatTers`, `-BitisTers`, `-YildizTers`, `-AcikAnahtar` yalnız geri dönmek/denemek için.

**Yöntem notları (sonraki 7.3 eşlemeleri için):**
- Eksik alanları sistematik bulmak: `v72/autogenerated/all.proto` ile `v73`'ü mesaj mesaj karşılaştır;
  7.2'de adı olup 7.3'te olmayan alan + 7.3'te adsız (`[A-P]{11}`) alanlar adaylardır.
- 7.2 -> 7.3 adlı alanların %37'si numarasını korur (12975'ten 4749); ipucu olur ama kanıt değil
  (`HJCDGEJBNDM` = 1 tutmadı). Bellek ofseti sırası hiçbir şey söylemez (aynı tipte çiftlerde %49/%51).
- Aynı alan adı bir sürümde her mesajda aynı anahtarı alır: bir anahtar iki mesajda geçiyorsa aday
  kümesi daralır (`ScenePointUnlockNotify` ile `GetScenePointRsp`'nin ortak üç listesi gibi).
- Belirsiz çiftlerde betiğe anahtar koyup oyunda dene; derleme ~1,5 dk.
- Log notu: `log_packets` satırları debug seviyesinde; `$env:RUST_LOG` yalnız ayarlandığı pencerede
  geçerli, yoksa log tamdır ama paket satırı içermez.
- Logda başka eşlenmemiş ability payload'ları da var (belirti yok, dokunulmadı):
  `ABILITY_META_SET_KILLED_STATE`, `ABILITY_MIXIN_AVATAR_COMBAT`, `ABILITY_MIXIN_FIELD_ENTITY_COUNT_CHANGE`,
  `ABILITY_MIXIN_AVATAR_STEER_BY_CAMERA`, `ABILITY_MIXIN_ATTACK_RESULT_CREATE_COUNT`,
  `ABILITY_ACTION_SET_RANDOM_OVERRIDE_MAP_VALUE`. Abyss'te eşlenmemiş ama belirtisi görülmemiş alanlar:
  `TowerMonthlyBrief` (en iyi kat/oda, toplam yıldız), `TowerAllDataRsp` (kat atlama, kayıt sayısı),
  `TowerBriefDataNotify`, `DungeonEntryInfo` (haftalık boss sandıkları).

**Doğrulandı (2026-12-19, kullanıcının PC'si):** enerji küreleri düşüyor; Abyss'te kat/oda başlığı,
süre ve yıldız şartları doğru, 1. odadan 2. odaya geçiliyor; harita: heykeller, waypoint'ler ve zindan
girişleri açık. Kod değişmedi (yalnız submodule'de yerel düzeltme + bu belgeler); `cargo test` gerekmedi.

### 21. 7.3 Abyss: sezon 126'nın 12. kat bossları (ÇALIŞIYOR, 2026-12-19)

**Şikâyet:** Abyss'in seçim ekranı yeni sezonun canavarlarını gösteriyor (12-1: Chimeric Winged Lion /
Watcher: Fallen Vigil), ama odada bir önceki sezonun canavarları doğuyordu (element emen slime, Perpetual
Mechanical Array).

**Sebep:** Sunucu sezonu doğru seçiyor (sezon 126, 2026-12-16 – 2027-01-16, katlar `1144`/`1145`,
level grupları 144/145, zindanlar 3695–3700, sahneler 33911–33916). Canavarları ise o sahnelerin Lua grup
dosyaları doğuruyor. 7.3 Lua'sı hiçbir yerde yok (`lua_era = "7.1"`); pack'i hazırlayanlar 33911–33916'nın
gruplarını bir önceki sezonun (125, katlar `1142`/`1143`, sahneler 33905–33910) **birebir kopyası** olarak
koymuş (`079_SERVER_DATA.md` 12-04: "floors 1144 and 1145 share floors 1142 and 1143's layout").
İstemcinin gösterdiği liste 7.3'te `TowerLevelExcelConfigData`'da değil: satırlarda yalnız `CAGBLIJBIAF =
"PT20"` ve yarı başına sıra (`INNIJKODNAM`, `LIHNCDADHFP`) var, listenin kendisi pack aracının almadığı bir
istemci dosyasında (pack'te `"PT20"` geçen başka dosya yok). Kadro bu yüzden güncel bir Abyss rehberinden
(Insider Gaming, 7.3 Aralık) alındı; kat bonusları ve 12-1 oyundaki ekranla tuttu.

**Grup dosyası düzeni (her oda sahnesi):** `group2<sahne>005` kapı gadget'ı, `006` worktop (başlat/yarı
seçimi, `stage`, `TPL_TIME`), `007` ilk yarı, `008` ikinci yarı, `009` yarılar arası kapılar. 007/008'de
canavarlar dalga dalga suite'lerde (`monster_wave` değişkeni, `ANY_MONSTER_DIE` sonraki suite'i ekler),
`ANY_MONSTER_LIVE` mücadeleyi başlatır (`ActiveChallenge(.., 197, 600, grup, canavar sayısı, 0)`),
`CHALLENGE_SUCCESS` `TowerMirrorTeamSetUp(2)` ile ikinci yarıya geçirir. 12. katın altı yarısı da tek
boss, yani yalnız canavar satırı değişti; dalga ve tetikleyiciler aynı.

**Düzeltme (`abyss73.ps1`, depo kökü, yalnız fork):** `pack\7.3` içindeki 33914–33916'nın 007/008
dosyalarında boss satırını değiştirir; her satırın tam bir kez eşleştiğini denetler, ikinci çalıştırmada
"zaten yapilmis" der, `-Geri` eski sezona döner. Pack yeniden derlenirse tekrar çalıştırılır. Konum ve
seviye eski satırdan; `title_id` = `MonsterDescribe.titleID`, `special_name_id` = `2<specialNameLabID>01`
(`MonsterSpecialNameExcelConfigData`'da var); affix = eski Abyss satırlarındaki `9009`
(`MonsterAffix_DieOptimize_LevelPlay`) + monster satırının affix'leri. `pose_id` bilinmiyor, yazılmadı
(Glacial Wolf hariç).

| Oda | Yarı | Eski (125) | Yeni (126) | Kimlik ve gerekçe |
|---|---|---|---|---|
| 12-1 | 1 | `20012302` Slime_Moon_01 | Chimeric Winged Lion | `26310506`: Abyss affix'i `63102` (`Monster_Chimera_Manticore_IsAbyss`) taşıyan varyant |
| 12-1 | 2 | `25134602` Volkodlak_Whale | Watcher: Fallen Vigil | `24111101`: `24111103`–`05` ley line challenge affix'i (`5599`) taşıyor, Kasvetli Taarruz'un |
| 12-2 | 1 | `20081002` Frostnight Scion | Immortal Construct | `25140101` (tek varyant) |
| 12-2 | 2 | `25135203` | Battle-Hardened Glacial Wolf | `26300402`: sezon 125'in 12-2'sindeki satırın aynısı (pose 100, elite) |
| 12-3 | 1 | `26302102` | Battle-Hardened Chimeric Volkodlak Archer | `25133802`: `25133801` 4 kat canlı, açık dünya sürümü |
| 12-3 | 2 | `24021101` Perpetual | Primo Geovishap (Cryo) | `26050301`, affix `60503`; element kullanıcı oyunda baktı |

**Doğrulandı (2026-12-19, kullanıcının PC'si):** betik sandbox'ta pack kopyasında denendi (uygula,
tekrar, `-Geri` bayt bayt aynı); kullanıcı uyguladı, "12 şu anda sorunsuz çalışıyor". 11. kat (33911–33913)
eski sezonda bırakıldı: kullanıcı için önemli değil; yapılacaksa kalabalık dalgalar (Voywolf Hunter +
Fanged Zealot, Oprichniki, Tainted Water Phantasm'lar) için sayı ve dalga kaynağı gerekir.

**Notlar:**
- İndirilen `.ps1` Windows'ta "internetten geldi" işareti taşır, `RemoteSigned` çalıştırmaz ("dijital
  imzalı değil"). Çözüm `Unblock-File .\abyss73.ps1`; `git pull` ile gelen dosyada bu sorun yok.
- Sezon 127 (2027-01-16, katlar `1146`/`1147`) için pack'te Lua yok; o tarihte Abyss yeni katlarda boş
  kalabilir. Aynı yöntem: `TowerFloorExcelConfigData` -> level grubu -> `DungeonExcelConfigData.sceneId`,
  eski bir oda sahnesinin gruplarını kopyalayıp canavarları değiştirmek.
- Kullanıcıdan alınan dosyalar (`abyss73.zip`, `abyss73b.zip`): `Tower*ExcelConfigData.json`,
  `DungeonExcelConfigData.json`, `Scene/338xx-339xx`, `Monster*ExcelConfigData.json`, `Index/Names/EN.json`
  (canavar adları; `kind = "MONSTER"`).

### 22. Kasvetli Taarruz (Stygian Onslaught) (OYNANIYOR, YÜKLENDİ, EKSİKLERİ VAR, 2026-12-23)

**Madde 25'ten sonra bu bölümün kodu ve iki `taarruz` betiği geçmiştir:** mod artık upstream'in kodu. Boss
tabloları, resmî akış ve denenip olmayanlar hâlâ yararlı.

**Hedef (kullanıcı, 2026-12-21):** Kasvetli Taarruz'u mümkünse **resmî sunucudaki gibi** yapmak: aynı akış
(hazırlık gadget'ı, takım ekranı, savaş alanı başına dövüş ve bitiş), aynı kurallar (zorluk kilitleri, takım
kısıtları), aynı ekranlar (bitiş ekranında boss adları ve süreleri, çıkış diyaloğunda geçen süre). Artifact
ödülü öncelikli değil.

**Durum (2026-12-23):** kod GitHub'da (taarruz1-17'nin toplamı). Kullanıcı "bence yeterli, yoruldum, proto kısmını
yazar güncelleyince devam ederiz" dedi: upstream 7.3 protokolünü yayımlayana kadar bu işe ara verildi. O zamana
kadar yeni deneme önerme.

**PC'de kurulum (sırayla, sunucu kapalıyken, PowerShell 7.5+):**
1. `.\taarruz73.ps1`: etkinlik takvimi (5269013 ve 5269014). Pack yeniden derlenmedikçe bir kez yeter.
2. `.\taarruz-boss73.ps1`: sezon 5269014'ün bossları (`Server\LeyLineFight.json`). Bu da bir kez.
3. `.\proto73.ps1`: madde 8-12 bu modun. Yeşil "tamam", kırmızı `ATLANDI` yok.
4. `.\sunucu73.bat`.

**Çalışan (kullanıcı oyunda gördü, 7.3):**
- Sayfa, sezon, altı zorluk, zorluk kilitleri; Facia (6) dahil giriş.
- Zindana girince ortada mor anahtar (`PREPARE_KEY`) ve yanında worktop. Boss, anahtarın sayfasındaki
  "Başla"dan ya da worktop'tan başlatınca doğuyor; her boss arasında hazırlığa dönülüyor, canlar doluyor.
- Tehlikeli ve üstünde her savaş alanında kendi takımı sahada.
- Üstte 10:00'dan geri sayım; süre bitince dövüş kaybediliyor (test var, oyunda denenmedi).
- Savaş içi menü: yeniden dene ve "Mücadeleyi Bırak"; açık dünyaya çıkınca her şey normal.
- Çıkış diyaloğu ve bitiş ekranı: boss adları, savaş alanı süreleri, "Kayıt Yok", toplam süre.
- Sezon 5269014'ün üç bossu doğuyor ve normal savaşıyor (taarruz17, 2026-12-23).

**Eksikler (bilinen sorunlar):**
1. **Anahtarın sayfasında takım kutuları boş.** taarruz14-15'te (başlatmaya cevap yok) doluydu; taarruz16'da (cevap
   A, B, C, D) ve 17'de (A, B) boş.
2. **"Başla"dan sonra sayfanın kapanması.** 16'da (A-D) kapanıyordu, 17'de (A, B) açık kaldı. 1 ve 2 birlikte:
   kutuları büyük ihtimalle A ya da B boşaltıyor, sayfayı C ya da D kapatıyor. Yüklenen kod bu yüzden yalnız
   **C ve D** gönderiyor (`ley_line_page.rs` `reply_start`); **bu hâli oyunda denenmedi**. Kutular yine boşsa C'yi ve
   D'yi tek tek dene; ikisi de `GIKDKFOKDOI` adlı bir liste taşıyor (sıra olabilir), boş gidiyor.
3. **Üstte adlı boss can çubuğu yok** (can, canavarın başının üstünde). Aşağıda "Can çubuğu".
4. **Solda "Savaşı X/600sn içinde tamamla / Rekor" paneli yok.** Aşağıda "Sol panel".
5. Eşlenmemiş 7.3 paketleri: 6227 (boş; sayfa açılınca ve başlatınca), 28484 (`{3: zorluk}`) ve 2967 (boş; zorluk
   sayfası), 27528 (dövüşte sürekli, canavar id'leri), onay cevabı, `SetReliquaryRsp`, `AvailableReliquaryNotify`.
6. Normal–Zor'da resmîdeki gibi zindanda takım dizme ve boss seçme yok; açık dünya takımıyla, sayfa sırasıyla.
7. Co-op, popüler karakter listesi, artifact ödül tablosu (heykel ödülü yedeği) yok.
8. 5269014'ün verisi yakalanmış değil, çıkarım (aşağıda). Sonraki sezon 2027-02-03'te: takvim ve boss betiğine satır
   ister, yoksa sunucu en yakın önceki sezonun bosslarını doğurur.

**Devam ederken (upstream 7.3 protokolünü yayımlayınca):** upstream'i al; `proto73.ps1`'in 8-12. maddelerini
upstream'in mesaj adlarıyla karşılaştır ve gereksizleşenleri çıkar; `LeyLineChallengeStageReqA-C` / `StageRspA-D`
yerine gerçek adları koyup her isteğe kendi cevabını ver (1, 2 ve belki 5 çözülür); sonra 3, 4 ve 6.

**Komutlar (7.3):** onay 27148, bağlam 3815, bitiş 28080, "Mücadeleyi Bırak" 27135 (boş), yeniden dene 6596 (oyunda
görüldü), "Başla" 24444 (`{round}`, takım değişmediyse takımsız), takım sırası 24017, anlamı bilinmeyen istekler 4806
ve 29302; olası cevaplar A 1923, B 25459, C 20958, D 27833.

**Can çubuğu (denendi, olmadı):**
- Upstream notu (049, WLD-300): çubuğu istemci kendi tablosundan açıyor; anahtar sahne + grup + config id, sunucunun
  gönderdiği hiçbir alanın etkisi görülmedi.
- Boss resmî kayıttaki kimlikle doğuyor (config 1003; 30002/`230002001` ve 30004/`230004001` denendi), unvan ve özel
  ad gidiyor; Abyss bossuyla alan alan aynı. Abyss'te çubuk çıkıyor, burada çıkmıyor.
- Affix 9009 (hızlı ölüm, Abyss bosslarında var) ve 1037 (savaşa girince can çubuğu düzenini yenile) etkisiz; ikisi de
  koddan çıktı. Sıradaki yol sunucu değil, istemci tarafında iz sürmek.

**Sol panel (denendi, olmadı):** panel `DungeonChallengeBeginNotify` ile geliyor. Satır 2018 paneli gösterdi ama başka
etkinliğin metniyle ("Dalgadelen"), süreyi yukarı saydı. Şimdiki 197 Abyss'in satırı (süreye karşı boss); Abyss'te panel
çıkıyor, burada `uid_list` ile de `uid_list`'siz de çıkmadı. Resmî satır bilinmiyor: yakalanan dövüşlerde `challenges` boş.

**Sezon 5269014'ün bossları (`taarruz-boss73.ps1`, 18 satır):** sayfa sırası Kimerik Kabukören
(`Chimera_Starlutra`), Sürüklenen Karların Muhafız Kılıcı (`Snegurochka_Contessa_02`), Savaş Uzmanı Buzul Kurdu
(`Magbeast_Steppenwolf_02`; doğan rüzgâr kaydı, buz ruhunu savaşta kendisi çağırıyor).

| Zorluk | Seviye | Zindan | Kabukören | Muhafız Kılıcı | Kurt |
|---|---|---|---|---|---|
| 1, 2, 3 | 40, 70, 90 | 20002, 20002, 20001 | `26311003` +%20 | `25135205` +%20 | `26300506` +%20 |
| 4 | 100 | 20001 | `26311004` +%300 | `25135206` +%300 | `26300508` +%300 |
| 5 | 105 | 20000 | `26311005` +%330 | `25135207` +%500 | `26300510` +%550 |
| 6 | 110 | 20002 | `26311005` +%1060 | `25135207` +%1060 | `26300510` +%1100 |

- Yüzdeler sunucunun eklediği can affix'leri (1522 = +%20, 1523 = 30, 1525 = 50, 1526 = 60, 1530 = 100, 1541 = 300,
  1543 = 500, 1548 = 1000). 5 ve 6'da üç boss, 4'te ilk ikisi yayımlanmış can değerleriyle tutuyor (stygian.moe,
  gamesandchill.com; 6'da 37,7 / 21,9 / 20,2 milyon). 4'te kurdun, 1-3'te hepsinin yüzdesi eski sezondan tahmin.
- Canavar kayıtları `MonsterExcelConfigData`'da bu mod için ayrılmış düşük/orta/yüksek varyantlar (affix 5599, 5566,
  5731); zindanlar eski sezonun aynı zorluğundan.

**Dövüş sırasındaki diğer düzeltmeler:** İmparator'un kalkan çekirdeği ve yavruları (`proto73.ps1` 11,
`AbilityActionCreateGadget`) sunucuda hiç oluşmuyordu, yavrular ölmüyor ve FPS düşüyordu.

**Tur özeti (taarruz6-17, 2026-12-21 – 23):**
- 6-8: savaş alanı başına takım; bitiş ekranı satırları (`round`, `proto73.ps1` 10).
- 9: ability gadget'ları (madde 11). 10: worktop ve hazırlık. Hazırlık galerisi (83301) denendi: takım yeteneği
  becerileri kilitliyor, 11'de çıkarıldı; mor anahtar ve `BATTLE` aşaması geldi (`PREPARE`'da beceri, süre, bar yok).
- 12-13: dövüş içi sayfalar (`proto73.ps1` 12). Base alanı `team_info_list` adıyla v72 katmanını bozuyordu
  (`FieldShapeMismatch`); adı `round_team_list`. Testler v72'yi derlemiyor, `cargo run` derliyor: yeni base alan adı
  verirken v72'dekilerle çakışmasın.
- 14: sayfanın takımları savaş alanı kayıtlarından. 15: önce bağlam, 2 sn hazırlık, galeri başlayınca boss.
- 16: dört cevap, challenge 197, `leave_battlefield` (bırakınca açık dünyada savaş ekranı kalıyordu).
- 17: yeni sezonun bossları, yalnız A ve B. Yüklenen sürüm: yalnız C ve D, ek affix yok.

**Kontrol (yüklemeden önce, sandbox):** yalnız v73 katmanıyla. Game 1548 test geçti, 3 kırmızı
(`give`'in eski kullanım metnini ve satırlarını bekleyen testler: `a_typed_command_is_reported_...`,
`each_stock_op_line_needs_...`, `the_command_list_names_...`; madde 6/13'ün `give` biçiminden, bu işten değil,
düzeltilmedi). Feature-activity 1278, world-play 372 geçti; birer kırmızı 7.2 kod tablosu istiyor, sandbox'ta v72
yok. World-scene testleri de v72 istediği için derlenmedi. Bu dört paketin clippy'si temiz. Bütün çalışma alanının
testi çalışmadı. Komut: `cargo test -p open-shen-game --lib --features feature-activity,world-play ley_line` (bayraklar
olmadan mod testleri atlanır)

**Resmî akış (kullanıcının anlattığı, 2026-12-21; ekran görüntüleri sohbette):**
- Zor ve altı: Kasvetli Taarruz sayfasında "Başla" -> zindana tek ana karakterle girilir; ortada mor çiçek
  "Savaş Hazırlığı" (F). Basınca takım ekranı: solda üç savaş alanının bossu ("Savaş Alanını Değiştir"), sağda
  "Grup Düzeni" (4 boş yuva), "Başla". Üç boss aynı takımla dövülebilir; boss tek tek seçilir. Dövüş bitince
  "Savaş Tamamlandı" (o bossun süresi, diğerleri "Kayıt Yok"), mor cisim yeniden belirir, sıradaki boss seçilir.
  Ekranda "Tüm savaşları tamamla 0/3" ve savaş alanı başına süre.
- Zor'un üstü (Tehlikeli, Korkusuz…): sayfadaki "Başla" doğrudan takım ekranını açar: üç savaş alanı, her
  birine ayrı takım, her karakter yalnız bir takımda ("Kudretliler" listesi, "Hazır Takımlar", "Takım Bonusu").
  Sonrası aynı: savaş alanları ayrı ayrı dövülür, her birinin bitişi, sonra "Mücadele Tamamlandı" (toplam süre,
  boss adları ve süreleri, "Yeni Rekor").

**Geçmiş: 1-5. turun ayrıntıları (2026-12-21).** Buradan aşağısı o günün hâlini anlatır; güncel durum yukarıda.

**Şikâyet:** sayfa "Bozukluk Bastırıldı" + "X天X小时后再次解锁" gösteriyor (7.2'de de aynıydı, madde
"Açık işler"deki eski not). Zindana girilse bile içi boş, dövüş bitmiyor.

**Sebep 1, takvim (teşhis kesin):** etkinlikleri bölge takvimi açıyor; multi takvimi pack'teki
`Server/ActivitySchedule.json`'dan kendiliğinden dolduruyor (`multi/src/activity/calendar.rs`
`pack_entries`; operatör girişleri `open-shen-cli activity calendar set activity ...` aynı anahtarı ezer).
7.3 pack'inde 5269'un tek satırı `5269013`, 2026-12-15 05:59:59Z'de bitiyor; oysa
`LeyLineChallengeExcelConfigData`'da 5269013 2026-12-23 09:59:59'a kadar, 5269014 2027-02-03'e kadar
sürüyor. Logda 5269 hiç geçmiyordu (`GetActivityInfoRsp` 3 kez gitti, içinde 5269 yok).
`TimeZone`: sezon saatleri sunucunun bölgesinde (`[region] timezone` yok -> makinenin dilimi, İstanbul).

**Düzeltme 1 (`taarruz73.ps1`, depo kökü, yalnız fork):** `pack\7.3\Server\ActivitySchedule.json`'daki
5269 satırlarını iki sezonla değiştirir (UTC, İstanbul'da sezon tablosunun saatleri):
`5269013` 2026-12-16T00:00:00Z – 2026-12-23T06:59:59Z, `5269014` 2026-12-23T07:00:00Z – 2027-02-03T06:59:59Z.
- **İkinci tur (aynı gün):** ilk sürüm 5269013'ü sezonun kendi başlangıcıyla (2026-11-11T07:00:00Z)
  yazıyordu; takvim açıldı (`ActivityScheduleInfoNotify` `is_open`), ama `GetActivityInfoRsp`'de 5269 yoktu.
  Hesapta eski takvimle 2026-12-15 05:59:59Z'de **kapanmış** (settled) 5269013 kaydı var;
  `calendar/lifecycle.rs` `open_or_move_records` aynı schedule'ın kapalı kaydını yalnız yeni giriş o
  bitişten **sonra** başlıyorsa yeniden açar, `on_get_activity_info` de yalnız açık kayıtları gönderir. Bu
  yüzden başlangıç 2026-12-16'ya alındı. Ders: eski bir takvimde kapanmış bir etkinliği aynı schedule id'yle
  yeniden açarken başlangıcı eski kaydın bitişinden sonraya koy.
İlk çalıştırmada `ActivitySchedule.json.taarruz-yedek` alır, `-Geri` onu geri koyar, ikinci çalıştırma
"zaten yapilmis". `ConvertFrom-Json -DateKind String` yüzünden PowerShell 7.5+ ister; dosyayı yeniden
yazar (biçim değişir, içerik aynı). Saat dilimi değişirse (ör. `[region] timezone`) saatler de değişmeli.

**Sebep 2, dövüş:** pack'te `Server/LeyLineFight.json` **var** (yalnız sezon 5269013, 18 satır: 6 zorluk ×
3 boss; `challenges` boş, `galleryIds` dolu). Upstream satırları okuyor ama canavarları **doğurmuyordu**
(CATALOGUE FUT-12: "loaded, not spawned"); dövüş sahnelerinin (30002–30004) Lua grupları boş
(`group23000x001`, yalnız iskelet). Zindanın `passCond` 173'ü; zafer `DungeonSettled` Success ile geliyor.

**Düzeltme 2 (kod):**
- feature-activity `activities/ley_line.rs`: `LeyLineBoss` ve `fight_bosses(tables, schedule_id,
  difficulty)`: `dungeon_for`'un seçtiği boss satırı (dungeon'u olan en düşük `levelConfigId`), dalga 1 ve
  grubu 0 olmayan canavarları birer kez (seviye ve affix'leriyle). Grupsuz dalga 2 satırları bossun kendi
  çağırdıkları (ör. Moongecko'nun `26302103`'ü), atlanır. Sezonda satır yoksa en yakın **önceki** sezonun
  satırları (5269014 için 5269013'ün bossları). İki birim testi.
- game `seam/activity/ley_line.rs`: `on_dungeon_started` (her `DungeonStarted`, yeniden başlatma dahil;
  olay kuyruklu olduğu için `ActivityDungeon::LeyLine` o sırada sahnede): eski bossları kaldırır,
  `fight_bosses`'ı sahnenin doğuş noktasının 12 m önüne (`SceneLayouts`, `BOSS_AHEAD_M`) doğuşa bakacak
  şekilde `spawn_monster` ile doğurur (Natlan bounty'deki gibi grupsuz), `FightBosses`'a yazar.
  `on_boss_died` (`MonsterDied`): sahnenin son bossu ölünce `settle(.., Success)`. `on_dungeon_settled`
  sahnenin kaydını siler.
- Bossların adları (`EN.json`): `26170103` `HermitCrab_Primo_01`, `26302104` Radiant Moongecko,
  `25134604` Wavebinder (üst zorluklarda `...04/05/06` varyantları). Normal'de giriş 20002, boss 1006043.

**Üçüncü tur (oyunda, 2026-12-21):** sayfa açıldı, Zor'da zindana girildi, boss doğup savaştı. Sorunlar:
(1) takım dizme ekranı gelmedi, açık dünya takımıyla girildi (upstream'in 7.2 FAIL'i de aynı: onay
takımsız geliyor); (2) yanlış boss: sayfa 1. savaş alanında Dalgabüken gösteriyor; savaş alanı sırası
seviye satırının `DIBOJPCFGLL`'si (`1013041` Dalgabüken, `1006043` Yengeç, `1008041` Moongecko), hedef "3
savaş alanındaki güçlü düşmanları yen"; (3) çıkış düğmesi ve harita çalışmıyor, çıkış relog.
- (2) düzeldi: `fight_bosses` -> `fight_battlefields` (sezonun seviye sırası, her satırın ilk dalga-1
  grup canavarı, yedek sezonda o sezonun sırası); seam `FightProgress` bir bossu doğurur, ölünce sıradakini,
  sonuncusu ölünce `settle(Success)`. Aynı sahnede, takım değişmeden (savaş alanı başına takım yok).
- (1) ve (3) için upstream notu (083 açık soru 14): çıkış düğmesi istemcide dövüş bağlamını (21710
  `KKMDHKONBFL`: stage `PREPARE`/`BATTLE`, galeri bilgisi, zorluk, sahip, oyuncu listesi) bekliyor;
  sunucu bunu hiç göndermiyor. Düğmenin diyaloğu 158/6042 istekleri gönderir, anlamları bilinmiyor.
  Takım ekranı da muhtemelen bağlama ya da başka bir isteğe bağlı. Sıradaki adım "Başla"ya basınca ve
  çıkış düğmesinde istemcinin gönderdiklerinin izi (gate logunda `client packet`/`undecodable`).
  Geçici çıkış: `tp @s 977 261 -196 3` (upstream'de dövüşü kayıp sayıp çıkarıyor).

**Dördüncü tur (2026-12-21): dövüş bağlamı.** Oyunda sıra doğru çıktı (Dalgabüken 00:09:59, Yengeç
00:10:11, Moongecko 00:10:21, bitiş 00:10:26; `DungeonSettleNotify` ve `LeyLineChallengeSettleNotify`
gitti). "Başla" izi: istemci takım ekranı açmadan, sunucuya hiçbir şey sormadan doğrudan
`LeyLineChallengeConfirmTeamReq {"difficulty":3}` (takımsız) gönderiyor; takım ekranı istemcinin kendi kararı.
Muhtemelen resmî davranış: Normal–Zor tek takımla girilir, savaş alanı başına takım Menacing'den (4) itibaren
(`exclusive_avatars`); 4 geçmiş bir sezonda 3 temizlenmeden kilitli, bu yüzden denenmedi. Çıkış düğmesi hiçbir
şey göndermiyor (iz bunu doğruladı).
- Protokol (kullanıcının zip'i: `v72`, `v73`, `base`, `protocol.toml`): 7.2 21710 `KKMDHKONBFL` = 7.3
  cmd 3815 `IAOHNGCOBBP` (yapıdan: `LeyLineChallengeTeamRecord` + `SceneGalleryInfo` taşıyan tek mesaj;
  `difficulty` 1, `owner_uid` 7, `stage` 10 enum `LJALAFKPOAF`, `player_list` 2 tip `JGFHFKKFLOP`,
  `cur_round` 3, `transaction` 13, `stage_begin_time` 4 fixed64). Base'de hiç yoktu.
- `proto73.ps1` madde 8: base'e `LeyLineChallengeContextNotify` (base komutu 2356, en büyük 2355'ti),
  `LeyLineChallengeStage` (NONE/PREPARE/BATTLE) ve `LeyLineChallengePlayer` (uid, nickname); `schema.lock`'a
  aynı satırlar; v73'te `JGFHFKKFLOP` -> `LeyLineChallengePlayer` (2 yer) ve mesaj + enum
  `cmd_activity.proto`'ya, `// CmdId: 3815`. Derleyici enum/mesaj tiplerini adla, skaleri birebir eşliyor
  (`fixed64` base'de de `fixed64`), cmd id'yi sürüm dosyasındaki `// CmdId:` yorumundan alıyor; all.proto'ya
  gerek yok. Betiğin yeni çıktısı `9 files changed, 119 insertions(+), 23 deletions(-)`.
- **Sandbox'ta derlendi (ilk kez bir protokol değişikliği):** bağımsız çalışma alanı `/home/claude/pbuild`
  (open-shen-protobuf + compiler + base + v73, `protocol.toml` yalnız v72/v73), `cargo +stable build -j1
  -p open-shen-proto-v73` ve `CARGO_PROFILE_DEV_DEBUG=0` (yoksa base crate'i bellekten öldürülüyor, ~2,5 dk).
  Rapor yeni mesajlar için uyarısız, eksik komut sayısı 674'te kaldı; üretilen `v73.rs`'de
  `LeyLineChallengeContextNotify <-> CmdId(3815)`; base'in ürettiği `schema.lock` bizim eklemelerle aynı
  (yalnız testin koruduğu `reserved command 1736/1737` farkı). Betik Python'la taklit edilip sonuç derlenen
  dosyalarla bayt bayt karşılaştırıldı. Oyun crate'i derlenmedi.
- Sunucu (`seam/activity/ley_line.rs`): `send_context` `SceneInitFinished`'te ve her yeni savaş alanında:
  `transaction` sahnenin `SceneStamp`'i, `stage` `CONTEXT_STAGE` = `PREPARE`, `difficulty`, `owner_uid`,
  `cur_round` (`FightProgress.round`, 1'den), `player_list` tek oyuncu (solo), `stage_begin_time` duvar saati.
  Neden `PREPARE`: 083 açık soru 14'e göre 7.2 istemcisinde sahip + `BATTLE`'da düğme cevaplayamadığımız bir
  diyalog açar (158/6042); başka aşamada etkinlik 5701 yoksa `DungeonDieOptionReq` (2504, `die_option` 2,
  hemen çık) gönderir, sunucu bunu zaten cevaplıyor. 7.3'te aynı olduğu varsayım. `PREPARE` hazırlık ekranı
  gibi bir şey açarsa `NONE` denenebilir (sabiti değiştir).

**Beşinci tur (2026-12-21): oyunda.** `proto73.ps1` `9 files changed, 119 insertions(+), 23 deletions(-)`.
Bağlam gidiyor (3815, battlefield 1-2-3); çıkış düğmesi "Mücadele rekorları kaydedilecek. Tekrar girdiğinde
kaldığın yerden devam edebilirsin" diyaloğunu açtı (Toplam Geçen Süre 0sn), "Çık" -> `PlayerQuitDungeonReq
{is_quit_immediately}` -> çıkış. Üçüncü bossta "Savaş Tamamlandı" ekranı geldi ama süre 0 sn ve savaş alanı
satırları yok; Tehlikeli "Zor'u tamamla" diye kilitli ("oyun bitirdiğimi saymıyor").
- Sebep 1: `unlock_value` upstream'de yalnız **geçmiş sezonların** temizlemesini sayıyordu (083'te varsayım).
  Kullanıcı: resmîde Zor bitince Tehlikeli hemen açılıyor. Düzeltme: her sezon, bu sezon dahil
  (`unlock_value(clears)`); dört upstream testi buna göre değişti ve yeniden adlandırıldı (CATALOGUE adları da).
- Sebep 2: 7.3 bitiş ekranı savaş alanı satırlarını ve toplamı `LeyLineChallengeSettleNotify.team_record_list`
  (7.3'te 13) ve `cur_round`'dan (12) okuyor; base'de bu iki alan yoktu, biz yalnız `team_record` gönderiyorduk.
  `proto73.ps1` madde 9 ekliyor (pbuild'de derlenip doğrulandı; betik çıktısı artık `..., 123 insertions(+),
  23 deletions(-)`). Seam her bossun süresini (doğuştan ölüme, sahne saati) tutuyor, toplamı kayıt süresi;
  `fight_won_by_round` (feature-activity) listeyi ve sayıyı koyuyor, `fight_won` boş listeyle onu çağırıyor.
- "Yeni rekor" çıkmaması: `record_clear` yalnız daha hızlıyı kaydediyor; muhtemelen ilk yamadaki tek bosslu kısa
  bir Zor temizlemesi kayıtlı. Önemli değil.
- **Resmî akış (kullanıcının anlattığı ve gönderdiği ekranlar):** zindana tek ana karakterle girilir; ortada
  "Savaş Hazırlığı" (F) gadget'ı var (mor çiçek). Ona basınca takım dizme ekranı: solda üç savaş alanının bossu
  ("Savaş Alanını Değiştir"), sağda grup düzeni, "Başla". Zor ve altı: aynı takım üç bossta kullanılabilir, her
  boss ayrı ayrı seçilip dövülür. Dövüş bitince "Savaş Tamamlandı" (o bossun süresi, diğerleri "Kayıt Yok"),
  sonra mor cisim yeniden belirir, sıradaki boss seçilir. Ekranda "Tüm savaşları tamamla 0/3" ve savaş alanı
  başına süre. Zor'un üstünde sayfadaki "Başla" doğrudan üç takımlı ekranı açar (her karakter tek takımda),
  sonrası aynı. Bizde: tek dövüşte üç boss arka arkaya, hazırlık gadget'ı ve takım ekranı yok. Bunu kurmak için
  hazırlık galerisi (83301) / savaş galerisi (83302), 7.3'te takım kurucu mesajları (resmî 29787/558/28561
  ailesi, eşlenmemiş), bossa göre ayrı bitişler gerekir; sıradaki büyük iş, iz ve protokol çalışması ister.

**7.3 protokol notu:** `v73.report.txt`'de `LeyLineChallengeConfirmTeamRsp`, `SetReliquaryRsp` ve
`AvailableReliquaryNotify` için cmd id yok (gate "does not exist in v73" deyip atar);
`LeyLineChallengeDetailInfo.best_record` alanı yok. İstemci onay cevabını beklerken takılırsa sıradaki iş
bu cevabın 7.3 cmd id'sini bulup `proto73.ps1`'e eklemek. `ConfirmTeamReq` ve detay (`ActivityInfo` 631)
eşli.

**O gün bilerek yapılmayanlar:** süre sınırı yok (yalnız takım ölünce kayıp); süre zindanın başından sayılıyor
(challenge yok, `clear_time`); üç bossun hangisiyle savaşılacağı seçilmiyor (upstream'in `dungeon_for`'u
gibi en düşük boss); co-op yok; popüler karakter ve artifact ödül tabloları yok (heykel ödülü yedeği).

**O günkü kontrol (sandbox):** derlenmedi (nightly ve gizli proto submodule'ü yok); iki dosya stable `rustfmt` ile
biçimlendi. Betik `pwsh` olmadığı için çalıştırılmadı; saatler Python ile sezon tablosuna karşı denendi.
CATALOGUE FUT-12'ye işaretsiz bir oyun içi kontrol, `TESTLER.md` A7.

**Kullanıcıdan alınan dosyalar** (`taarruz.zip`): `LeyLine*ExcelConfigData.json`, `LeyLineFight.json`,
`DungeonExcelConfigData.json`, `Monster*ExcelConfigData.json`, `NewActivityExcelConfigData.json`,
`EN.json`, `Scene/30001-30004`, `proto.txt` (v73'te `LeyLine` geçen satırlar), `v73.report.txt`.

### 23. Abyss'te yeniden başlatınca bekleme süreleri (ÇALIŞIYOR, 2026-12-23)

- **Şikâyet:** Abyss'te "mücadeleye en baştan başla" enerjiyi dolduruyor ama E ve Q'nun bekleme sürelerini
  sıfırlamıyordu (resmî oyunda ikisi de geri gelir).
- **Sebep:** `TowerEnterLevelReq` can ve enerjiyi `put_on` ile dolduruyor, `SkillCooldowns`'a dokunmuyordu; dolmamış
  süreler sahneye girişte `AvatarSkillInfoNotify` ile istemciye yeniden gönderiliyordu.
- **Düzeltme:** game `seam/dungeon/tower.rs`: yeni denemede (dışarıdan giriş, aynı ya da önceki oda) iki takımın süreleri
  silinir (player-core `avatar/info.rs` `clear_skill_cooldowns`). Odaya her varışta takımın bütün yetenekleri, hazır
  olanlar dahil listelenir (`notify_every_skill_info`), yoksa istemci eski süreyi tutabilir.
- **Varsayım:** geçilen odadan sonrakine devam edince süreler korunur (`moves_on`), can ve enerji gibi. Resmî oyunda
  doğrulanmadı; orada da sıfırlanıyorsa `moves_on` şartı kaldırılır.
- Silahların kendi pasif bekleme süreleri (`AffixCooldowns`) sıfırlanmıyor.
- **Kontrol (kullanıcının PC'si):** derlendi, iki yeni test geçti (`clearing_the_cooldowns_...`,
  `only_a_later_chamber_...`), oyunda çalışıyor. clippy ve tam kapı çalıştırılmadı.

### 24. Upstream v0.1.8 merge ve yeni 7.3 protokolü (ÇALIŞIYOR, 2026-12-24)

**Kullanıcı oyunda doğruladı (2026-12-24):** giriş, hasar, enerji küresi, harita noktaları; Abyss'in yıldız şartları
(yani `proto73.ps1`'in çevirmesi doğru); Skirk, kritikler, Taarruz'da takım değiştirme/yeniden dene/bırak, komutlar,
bölge seçici. **Düzelmeyen:** Kasvetli Taarruz'da takım kutuları boş ve "Başla" sayfayı kapatmıyor (kullanıcı önce
çalışıyor dedi, aynı gün düzeltti; şimdilik önemli değil).

`work/current-state` (`f39a434b`) + `upstream/main` (`646528619`, v0.1.8, 59 commit: v0.1.7 ve v0.1.8). Dal
`test/upstream-0.1.8`, bundle ile verildi. Protokol submodule'ü `043fb2c` -> `ed0171d` (kullanıcının zip'inden okundu);
client submodule'ü değişmedi.

**Protokol:** `proto73.ps1`'in 1-12. düzeltmelerinin hepsi (`defense_id`, özel enerji, enerji küresi, summon, gadget,
harita noktaları, Abyss, Kasvetli Taarruz) artık upstream'de, aynı alan numaralarıyla. 7.3'te eksik komut 674'ten 469'a
indi. `LeyLineChallengeConfirmTeamRsp`, `SetReliquaryRsp`, `AvailableReliquaryNotify` da eşlendi.
- **Tek fark, Abyss yıldız şartı** (`TowerLevelStarCondData`): upstream `cond_value` 2, `star_cond_index` 7; bizimki
  tersi ve oyunda doğru göründü (2026-12-19). Sunucu yalnız `star_cond_index` gönderiyor. `proto73.ps1` artık yalnız
  bunu çevirir (`1 file changed`), `-Geri` upstream'e döner.

**Çakışmalar (11 dosya) ve kararlar:**
- `give`: upstream'in `GrantWeaponOp`'u (`lv`, `asc`, `r`) alındı, bizim tek silah yolumuz (`weapon_inits`) silindi;
  `give <player> weapons all <lv> <rank>` duruyor. `rank=` yerine `refinement=`; `r5` aynı.
- Upstream'in `artifact give` ve `avatar skill`'i bizim `relic` ve `skill`'in yanında duruyor. Aynı adlı iki
  `GmSkillError` vardı (git görmedi, derleme gösterdi); bizimki `SkillGmError`.
- CATALOGUE: upstream ACC-393..396'yı kullandı. Bizimkiler: `build` 393 -> **401**, `skill` 394 -> **402**, Moonsign
  396 -> **403**; `give lv r` (395) silindi, upstream'in ACC-394'ü kapsıyor. 397-400 aynı. Günlükteki eski
  satırlar eski numaraları taşır.
- `give weapons all`'ın kullanım metnini beklemeyen eski üç kırmızı test düzeltildi.

**Kasvetli Taarruz (madde 22'nin 1. ve 2. eksiği):** upstream istemciyi çözüp gerçek adları verdi
(`names.toml` kanıtları), bizim A-D tahminleri kalktı:
- 24444 `StartRoundReq` = "Başla"; 24017 `ChangeTeamReq` = takım düzenleme, dövüş **başlatmaz** (eskiden başlatıyorduk);
  6596 `RestartBattleReq` = yeniden dene; 27135 `QuitBattleReq` = bırak; 4806 yalnız co-op.
- 27833 (eski D) `ChangeTeamRsp`: istemcide sayfayı kapatan cevap. "Başla"nın kendi cevabı hâlâ adsız (büyük ihtimalle
  eski C, 20958); o yüzden "Başla"ya da 27833 gidiyor. A (1923) ve B (25459) hiç gitmiyor: kutuları boşaltan
  bunlardan biri sanılıyordu. **Oyunda yanlış çıktı (2026-12-24):** yalnız 27833 giderken kutular yine boş, sayfa yine
  açık. Yani kutuları cevaplar boşaltmıyor ve 27833 tek başına "Başla" sayfasını kapatmıyor.
- **Upstream v0.1.10'un yolu (`083` "Battles"):** "Başla"ya cevap göndermiyor; oyuncuyu arenaya yeni bir sahne olarak
  yeniden sokuyor (`enter_again`), yükleme ekranı geliyor. Sayfayı da bu kapatabilir, denenmedi.
- 27528 `EvtAiSyncSkillCdNotify` imiş (canavar bekleme süreleri), eksik değil.
- Upstream'in `ley_line/context.rs`'i takımsız bağlam gönderiyordu; dövüş varken susuyor, yalnız GM'in `dungeon`'uyla
  girilen boş arenada gönderiyor. Bizimki artık oyuncunun adını da taşıyor (`context::brief`).
- Upstream'de boss doğurma, hazırlık ve savaş alanı akışı yok; bizimki duruyor. Eksik 3, 4, 6, 7 sürüyor.

**Upstream'den gelenler (bizi ilgilendiren):** ability hash'leri açık (`is_use_ability_hash`; boş phlogiston
çubuğu), haritada bölge seçici, sandık yenilenmesi, zindandan zindana geçen görevler, 200'e kadar init invoke, profil
sayıları, TCG deste kodu. 7.3 pack'i de güncellenmiş (3. sahnenin eksik blokları, 242 görev koşulu, 62 gadget
denetleyicisi); pack'i yeniden derlemek isteğe bağlı, sonra `abyss73.ps1`, `taarruz73.ps1`, `taarruz-boss73.ps1` yine.

**Kontrol (sandbox; stable derleyici, protokolün kök paketi zip'te olmadığı için taklit):** bütün sunucu (`open-shen`,
v72 ve v73) `cargo check` ile geçti. Testler: game 1556 (`feature-activity,world-play`), player-core 1188,
feature-activity 1279, transport 516, resources 1302, ability 515, scene 343, group 484, play 373, dungeon 656 geçti;
gadget 902 geçti, 2 kırmızı v65-v70 istiyor (zip'te yok). Dört değişen paketin clippy'si temiz, `command_reference`
geçti. Çalışmayan: plugin (WASM) testleri, tam workspace testi, gerçek pack testleri; `proto73.ps1` PowerShell'de
denenmedi.
- Bütün özelliklerle derlenince 9 Kasvetli Taarruz testi `ServerCalls` yok diye düşer: test kurulumunun eksiği, gerçek
  dünyada `runtime/task.rs` ekliyor.

**PC'de deneme:** `TESTLER.md` A8. Geri dönüş: `git switch work/current-state`, `git submodule update`, eski
`proto73.ps1`.

### 25. Upstream v0.1.10 merge, Kasvetli Taarruz upstream'e geçti (ÇALIŞIYOR, 2026-12-24)

**Kullanıcı oyunda doğruladı (2026-12-24):** giriş, hasar, enerji küresi, harita; Abyss 12. katın yeni bossları ve yıldız
şartları; Kasvetli Taarruz'da anahtar, "Başla"dan sonra sayfanın kapanması, boss ve üstteki can çubuğu (madde 22'nin 2.
ve 3. eksiği); `build`, `relic`, `skill`. Ayrıca seçilen savaş alanının bossu,
2 dakikalık sürenin bitince kaybettirmesi, Abyss'te sıfırlanan bekleme süreleri. **Kalan (ikisi de acil değil):** takım
kutuları boş; Taarruz'da kalan süre ekranda yazmıyor (eski kodumuzun galerisi 10:00'dan geri sayıyordu, önce
`bf6679612`'deki `ley_line_gallery.rs` ile upstream'in `arena.rs` `start_battle`'ını karşılaştır). Sol panel sorulmadı.

`work/current-state` (`bf6679612`) + `upstream/main` (`696c3b26a`, v0.1.10). Dal `test/upstream-0.1.10`, bundle ile
verildi. Protokol submodule'ü `ed0171d` -> `412cbe2` (kullanıcının zip'inden okundu). Taarruz mesajları ve
`TowerLevelStarCondData` aynı: **`proto73.ps1` değişmeden gerekli**.

**Karar: Kasvetli Taarruz'da upstream'in kodu olduğu gibi alındı.** Bizim `ley_line_page.rs`, `ley_line_gallery.rs`,
`ley_line_challenge.rs`, `fight_battlefields` ve `start_timed_for` silindi (gerekirse `work/current-state`'in
`bf6679612`'sinde duruyor). Upstream'in akışı (`docs/agents/083_FEATURE_LEY_LINE.md` "Battles"):
- "Başla" (24444) cevapsız; oyuncu arenaya **yeni sahne** olarak girer (yükleme ekranı), kafeste 5 sn geri sayım, sonra
  boss. Yükleme sayfayı da kapatabilir. Boss sayfadan seçilen savaş alanınınki (madde 22'nin 6. eksiği).
- Süre: Zor'a kadar 600 sn, **Tehlikeli ve üstünde 120 sn** (wiki; bizde hepsinde 600'dü).
- "Mücadeleyi Bırak" dövüşü bitirir, zindanı değil; oyuncu hazırlığa döner. Üç boss bitince çıkış gadget'ı.
- Savaş alanı başına en iyi süre kayıtlı kalır, sonraki girişte de; Tehlikeli+ rekorunda bitiş ekranı onay sorar.
- Sezonu sunucu kendisi açar (`season_entries`), bossları pack'ten: `taarruz73.ps1` ve `taarruz-boss73.ps1` silindi.
  **Eski `taarruz-boss73.ps1`'i yeni pack'te çalıştırma**: satırları config 1003 kullanır, yeni arena grubunda olmayabilir.
- Bizden kaybolan: boss'a verilen unvan/özel ad, soldaki panel denemesi, sezon satırı yoksa eski sezonun bossları,
  Korkusuz/Facia'nın boss başına ek can affix'leri (upstream'in satırlarında yok; değerler madde 22'deki tabloda).
- Takım kutuları hâlâ boş (oyunda, 2026-12-24). Upstream'in bağlamı `player_info_list` göndermiyor; bizimki gönderiyordu,
  onda da boştu.

**Pack yeniden derlenmeli (zorunlu):** anahtar (1001), kafes (1007), çıkış (1011) ve boss arenanın grup script'inden
(`230002001` / `230003001` / `230004001`) geliyor; eski pack'te bunlar boştu. Yeni 7.3 pack'inde üç arenanın script'i ve
her sezonun boss satırları var (079, 12-23-2026). Sonra `abyss73.ps1` yeniden çalıştırılır.
- Kaynak depo artık `C:\Users\Boem\Desktop\patch\Open-Shen-Resources`; hazır pack yayımlanmıyor (Releases boş), derlenir.
  Kullanıcının derlediği: `6c807dfff`, `format_minor = 28`, `packs\7.3.0-yeni`; 5269014 için 18 satır, üç arena tam.
- Yeni pack Abyss odalarının bosslarını hâlâ eski sezondan veriyor, ama `level` artık taban değer (95/98/100 yerine **1**);
  sunucu odanın kendi seviyesini ekliyor (`SceneReviseLevel`). `abyss73.ps1` bu yüzden 6 `ATLANDI` verdi; artık seviyeye
  bakmıyor, dosyadakini koruyor. İki pack biçiminde gerçek PowerShell 7.5.4 ile denendi (uygula, tekrar, `-Geri`).
- Sandbox'ta PowerShell: GitHub'daki `PowerShell/PowerShell` release tarball'u iniyor (`v7.5.4`, linux-x64).

**Çakışmalar (9 dosya) ve diğerleri:**
- Bizim CATALOGUE kayıtları **ACC-9xx**'e taşındı, çünkü upstream ACC-397..406'yı da kullandı: 397 -> 901 (`give weapons
  all`), 398 -> 902 (`element`), 399 -> 903 (`talent reset`), 400 -> 904 (cadılık), 401 -> 905 (`build`), 402 -> 906
  (`skill`), 403 -> 907 (Moonsign). Yeni kayıtlar ACC-908'den devam eder. Günlükteki eski satırlar eski numaraları taşır.
- `relic`/`build`'in kullandığı `store_upgraded` upstream'de `store_relic` olmuştu (olay ayrı); git görmedi, derleme
  gösterdi. `store_upgraded` ikisini birleştiren küçük bir sarmalayıcı olarak geri geldi.
- world-ability testlerinde import birleşimi; world-scene'in artık kullanılmayan `resend_scene_team`'i silindi.

**Upstream'den gelenler:** Theater (perdeler, kutsamalar, kendi rakipleri), artifact tanımlama/çıkarma/yeniden
şekillendirme/hurdaya ayırma, Fast Equip, kilit yardımı, profil çerçeveleri, savaş biletinin otomatik sezonu, dünya bossu
ayarları, Natlan'da phlogiston dolumu ve saurian'lar, okyanus akıntıları, görev sayfaları.

**Kontrol (sandbox):** bütün sunucu (`open-shen`, v72 ve v73) `cargo check` ile geçti. Testler: game 1568, player-core
1236, feature-activity 1298, transport 516, resources 1330, ability 525, scene 658, group 498, play 374, dungeon 349,
tower 164 geçti; gadget 956 geçti, 2 kırmızı v65-v70 istiyor (zip'te yok). Bütün özelliklerle game: 1871 geçti, 0 kırmızı (plugin testleri hariç).
player-core, world-ability, world-scene ve game clippy'si temiz; `command_reference` geçti. Çalışmayan: plugin (WASM)
testleri, tam workspace testi, gerçek pack testleri.

**PC'de deneme:** `TESTLER.md` A9. Geri dönüş: `git switch work/current-state`, submodule güncelle, `proto73.ps1`, ve
**eski pack** (`pack\7.3-yedek`) ile kayıt yedeği (`data73-yedek2`) geri.

### 26. Sıfırdan dünya: ayrı kayıt, artırılmış ödüller, seçmeli banner (BIRAKILDI, KOD DURUYOR, 2026-12-29)

**2026-12-29:** kullanıcı sıfırdan oynamaktan vazgeçti, eski hesabıyla devam ediyor. Kod ve ayar dosyası kapalı durur, eski
dünyayı etkilemez; `data73-sifirdan/` PC'de saklanır. Kalan oyun içi denemeleri beklenmiyor.

**Kullanıcının isteği:** eski hesap (her şeyi açık, test hesabı) kaybolmadan ikinci bir hesabı sıfırdan, normale yakın
oynamak; karakterleri bannerdan çıkarmak. Dal `test/sifirdan-dunya` (taban `0113cb334`), bundle ile verildi.

**2026-12-28'de birleştirildi (madde 31).** Önceki karar (2026-12-25): dal GitHub'da ayrı durur, `work/current-state`'e, bütün ödüller ve banner oyunda
görülünce ve kullanıcı onaylayınca birleştirilir. Bu dünyayla ilgili düzeltmeler ve yeni istekler o zamana kadar bu
dala gider. Kullanıcının PC'si bu dalda. İlk izlenim "düzgün görünüyor"; madde madde sonuç `TESTLER.md` A10'da.

- **Ayrı dünya:** `sunucu73-sifirdan.bat` -> `resources/open-shen-7.3-sifirdan.toml`, kayıt `data73-sifirdan/` (kendisi
  oluşur), log `sunucu73-sifirdan.log`. Eski dünya `sunucu73.bat` ve `data73/`; kod ortak, ayarlar yalnız yeni config'te.
  İkisi aynı portları kullanır, aynı anda açılmaz. Bir test iki config'in ortak veritabanı olmadığını denetler.
  `default_permissions = ["command.*"]` (yoksa yeni hesap sohbetten komut çalıştıramaz), `free_recharge = false`.
- **Ödüller (`[game.boost]`, player-core `item/boost.rs`, ACC-908):** sandık 500/1000/2000/4000 primogem, sandıktaki mora,
  kitap ve malzeme 3 kat, artifact 2 kat, tecrübe aynı; ley line'da mora ve tecrübe kitabı 100 kat;
  ışınlanma noktası ve zindan girişi 500, heykel 1000, heykelin her seviyesi 2000; canavar ve boss malzemesi 3 kat
  (şans, mora, tecrübe, artifact aynı);
  görev başı 5000 + Katheryne 5000 (günde 25.000); Abyss oda ve yıldız
  ödülleri 10 kat, 11. ve 12. katta 3/6/9 yıldızda 1/1/2 iksir (üreticisi olmayana üretici de); resin sınırı 1000,
  dakikada 1; CR/CD ağırlığı 3 kat (ana özellik, yeni alt özellik, yükseltme); üreticide set sınırı yok (istemciye
  tanımlama sayısı hiç söylenmez, yoksa düğmeyi kendisi kapatır). Anahtar yazılmazsa resmî değer.
  - Artırılan miktarlar pack'in üretim sınırlarını (`ItemLimit`) atlar. Sandığın nadirliği gadget'ın adından
    (`FallbackKind`), yani pack'te hiç primogem'i olmayan düşük seviye Mondstadt sandıkları da 500 verir.
  - Ekranda eski sayılar kalabilir (`/200`, görev sayfasının önizlemesi): istemcinin kendi verisi.
- **`banner character|weapon @s <isim>` (`[game.gacha] pick_banner`, feature-gacha `pick.rs`, ACC-909):** seçilen 5 yıldızın
  etkinlik bannerı, o türün öncekinin yerine. Kaybedince başka **sınırlı** 5 yıldız (standart havuzdakiler 0 ağırlıkta),
  sonraki kesin seçilen; pity, garanti ve Capturing Radiance seçim değişince sürer (bütün seçimler tek kayıt takvimi
  numarasında). Silahta kader yolu kendiliğinden seçilene ayarlı. Seçim oyuncunun kaydında. Satırı olmayan (Mitya, bazı
  silahlar) en yeni bannerın görseliyle açılır.
- **7.3'te yeni hesap açma çalışıyor** (kullanıcı 2026-12-25'te açtı, oyunun başı sorunsuz). Hikâyenin devamı bilinmiyor.
- Artırılan ödüller geçmişe işlemez (açılmış nokta, heykel, görev); eksik `give @s 201 <miktar>` ile verilir. `unlockmap`
  her noktayı "yeni açıldı" saydığı için nokta ödüllerinin hepsini birden verir.
- **Sonraya kalan (kullanıcıya önerildi, B yolu):** tek bannerda bütün karakterler, resmî Chronicled Wish ekranı (tür 500).
  Panelinin adı bilinmiyor, 7.3'ün `GachaInfo`'sunda `CLNFFFPCMJA` (829) ve `KNLNGGGFJDI` (1936) eşlenmemiş.

### 27. Upstream v0.1.12 merge, sıfırdan dünyanın üstüne (ÇALIŞIYOR, YÜKLENDİ, 2026-12-26)

**Kullanıcının PC'si (2026-12-26):** önce kopyada (`sunucu73-deneme.bat`), sonra asıl hesapta (`sunucu73-sifirdan.bat`) açıldı;
"her şey iyi gibi görünüyor". Madde madde sonuç bildirilmedi. Deneme logunda oyun sırasında `error` ya da `panicked` yok;
açılıştaki `quest share config ... skipped` satırları (DEBUG) eskiden beri var. Yeni pack artık `pack\7.3`, eskisi
`pack\7.3-eski`; yedekler `data73-sifirdan-yedek` ve `data73-yedek3` (geçişten önceki hâller).

**Taban `test/sifirdan-dunya` (`e201e222`), `work/current-state` değil:** kullanıcı aktif olarak `data73-sifirdan`'daki
hesapla oynuyor, ödüller ve `banner` o dalda. Üstüne `upstream/main` (`6c0d88f51`, v0.1.11 ve v0.1.12, 165 commit). Dal
`test/upstream-0.1.12`, bundle ile verildi. Protokol `412cbe2` -> `8703549`; istemci submodule'ü aynı.

- **Kayıt:** upstream yalnız yeni alan ve yeni parça ekliyor, hiçbir parçanın sürümü yükselmiyor. Yine de aktif hesap önce
  kopyada denenir: `sunucu73-deneme.bat` ilk açılışta `data73-sifirdan`'ı `data73-deneme`'ye kopyalar, ortam değişkenleriyle
  yalnız onu ve `pack\7.3-yeni`'yi açar. GM komutları (`quest finish`, `give`) da orada denenir.
- **v0.1.11'e geçilmez:** kurucusuyla gitmesi gereken buz yaratıklarını yanlış kaydediyor, v0.1.12 girişte iade ediyor.
- **`proto73.ps1` hâlâ gerekli:** `TowerLevelStarCondData` upstream'de aynı (`cond_value` 2, `star_cond_index` 7).
- **Pack yeniden derlendi; `abyss73.ps1` artık gereksiz, çalıştırılmaz.** Yeni pack'te sezon 126'nın 12. kat bossları hazır
  (aynı kadro; Winged Lion `26310503`, Glacial Wolf `26300504`, duruşlarıyla), betik bu yüzden altı `ATLANDI` verir ve hiçbir
  şey yazmaz.
- PC'de dalın son commit'i eksikti (bundle "lacks these prerequisite commits" dedi): bundle'dan önce
  `git fetch origin <dal>` çalıştırt. Logda `Select-String` harf ayırmaz, hata ararken `-CaseSensitive` kullan.
- **Çakışmalar (3):** player-core `avatar/mod.rs`, `avatar/skill/depot.rs` (iki taraf da eklemiş), CATALOGUE.
- **Git'in görmediği çift iş:** `SGV_MoonPhaseLevel`'ı artık upstream de yazıyor (game `seam/avatar/moon_phase.rs`, co-op'ta
  sahadakileri sayar, Damselette'in kutsaması 2 verir). Bizim world-ability kodumuz (madde 9) silindi, yoksa kutsamayı
  ezerdi; `set_team_counter_values` -> `set_hexenzirkel_level`. ACC-907'nin iki kontrolü yeniden işaretsiz.

**Upstream'den gelenler:** Kasvetli Taarruz'un artifact ödülü (Zor+, arenada çiçek; sezonun ilk 10 günü, 5269014 için 2 Ocak
10:00'a kadar; oyunda doğrulanmamış), rastgele arena, eski oturumun geç kaydının reddi, KCP kopma tespiti, Snezhnaya treni,
Nod-Krai hatları, buz yaratıkları, dünya bossları, Theater ödülleri, görev düzeltmeleri, hızlı açılış. Düzeldiğine dair kayıt
yok: Taarruz'un takım kutuları ve kalan süresi, Abyss "Ödülleri Al" (madde 10).

**Kontrol (sandbox, kararlı derleyici, bu kez protokolün tamamıyla):** bütün sunucu (v72 ve v73) `cargo check` ile geçti.
Testler: game 1921 (plugin hariç), player-core 1251, world-ability 548, world-gadget 985, player-quest 1102, exploration 470,
gacha 161, tower 165, resources 1350, transport 516, data 455, kcp 96, open-shen 43, kırmızı yok. player-core, world-ability,
gacha ve game clippy'si temiz; `command_reference` geçti. Çalışmayan: plugin (WASM) testlerinin tamamı, tam workspace, gerçek
pack testleri. Bellek yetmediği için `-j1` ve `CARGO_PROFILE_DEV_DEBUG=0`.

**PC'de deneme:** `TESTLER.md` A11. Geri dönüş: `git switch test/sifirdan-dunya`, submodule güncelle, `proto73.ps1`.

### 28. Evre değişince canavarlar siliniyordu: Dragonspine dövüşleri (ÇALIŞIYOR, YÜKLENDİ, 2026-12-26)

- **Şikâyet:** Entombed City Outskirts'te (sahne 3, x 1172, z -549) sütun bulmacası çözülüp sandık açılınca iki Ruin
  Guard, sonra Ruin Grader uyanmalı, o ölünce buz kırılmalı; hiçbiri olmuyordu.
- **Sebep:** dövüş grubu `133008048`. Sandık `count`'u 4 yapar, grup `GoToGroupSuite` ile evre 1'den 3'e geçer ve aynı
  eylem iki uyuyan muhafızı (48013, 48015) uyandırır. Upstream'in `go_to_suite`'i yeni evrede yazmayan bütün üyeleri
  siliyordu, muhafızlar o anda yok oluyordu. Logda grup evre 3'teydi, yalnız uyuyan Grader (48014) duruyordu.
- **Kanıt (Dragonspine'ın 640 grup script'i):** evre değiştikten sonra eski canavarı bekleyen dört yer var: `133008048`
  1->3 ve 3->5, `133008382` 2->1 (buzun altındaki iki Grader), `133008507` 1->2. Canavarın gitmesini bekleyen yer bulunmadı.
  Yükleme de aynı yönde: evre 3'ün `ANY_MONSTER_LIVE` tetikleyicileri kayıttan dönen 48013/48015'i uyanık olanla değiştirir.
- **Düzeltme:** world-group `suite.rs` `go_to_suite` yaşayan canavarları bırakır (`LivingMonsters::Keep`); gadget, bölge ve
  NPC'ler eskisi gibi gider. `RefreshGroup` ve GM `group suite` değişmedi. Resmî kod görülmedi, çıkarım; başka bölgelerin
  script'leri taranmadı. Belirti "evre değişince eski canavarlar ortada kaldı" ise ilk bakılacak yer burası.
- **Buz:** grup `133008312`, görev 7014121 bitince 4 sn sonra kırılır; görev açık değilse Grader ölse de kırılmaz.
- **Kullanıcının PC'si (2026-12-26):** derlendi, `cargo test -p open-shen-world-group suite` 62 geçti; oyunda iki
  muhafız, Grader, buzun kırılması ve alttaki iki Grader (`133008382`) çalışıyor. `133008507` denenmedi. Çalışmayan:
  `a_monster_kept_by_a_go_to_comes_back_at_load` (`suite` filtresine takılmıyor), clippy, tam kapı.
- **Takılı kalan kaydı geri almak:** `group setvar @s 133008048 count 0`, `group suite @s 133008048 1`, muhafızlar görününce
  `group setvar @s 133008048 count 4`.

### 29. Battle pass premium ve 10 kat ödül, 1 Mora'lık Welkin (ÇALIŞIYOR, 2026-12-26)

- **İstek:** battle pass premium'u açık gelsin, ödülleri silah hariç 10 kat olsun; Welkin Paimon'un dükkânından 1 Mora'ya
  alınsın, her gün 50.000 primogem versin, genesis (300) normal kalsın. Yalnız sıfırdan dünyanın config'inde açık.
- **`[game.boost.battle_pass]`** `premium`, `times` (ACC-910): sezon tazelenirken (giriş, günlük sıfırlama, yeni sezon) `Track::Paid`;
  Gnostic Hymn katı, Chorus'un +10 seviyesi ve hediyesi yok. Ödül çarpanı `BattlePassBoost::apply`: para, artifact ve
  malzeme; silah, silah sunan sandık ve çantanın almayacağı kadar olan (isim kartı gibi tekli) eşya 1 kalır.
- **Tuzak:** seçmeli sandık (`AddSelectItem`, `GrantSelectReward`) kaç tane kullanılırsa kullanılsın bir kez verir. Seçimle alınınca
  bir sandık açılır, seçilen ödül çarpılır (`raise_pick`); seçimsiz alınınca çantaya 10 sandık gelir.
- **`[game.boost.welkin]`** `price`, `primogems`: `on_recharge` kart siparişini `free_recharge` kapalıyken de Mora ile tamamlar;
  kristal paketleri ve battle pass ürünleri reddedilmeye (661) devam eder. Günlük miktar sayfaya da bizden gider.
- **Bilinen:** battle pass sayfası eski miktarları, Welkin sayfası gerçek para fiyatını yazar (istemci/sdk fiyat listesi). Satın alma
  akışı 7.3'te de çalışıyor. Komutla vermek: `recharge @s card 101` ya da `give @s 1202 1`. Welkin 180 günü aşınca yeni alım reddedilir. Alınmış battle pass ödülleri geçmişe dönük artmaz.
- **Kullanıcının PC'si (2026-12-26):** `cargo test -p open-shen-feature-shop` 220 geçti, yalnız `schema.lock` kırmızı (Windows satır sonu).
  Oyunda premium kat, 10 kat ödül, tek silah, 1 Mora'lık Welkin ve satılmayan kristal paketi görüldü. Açık: ertesi günkü 50.000.

### 30. Sınırsız stamina: `stamina <player> on|off` (ÇALIŞIYOR, YÜKLENDİ, 2026-12-27)

- Kullanım: `stamina @s on`, `stamina @s off`. İzin `command.stamina` (`.others`). Kayda yazılır (`world-combat/gm-stamina`,
  godmode gibi), relog ve co-op'ta sürer.
- **İki dalda birden (kullanıcının isteği):** `test/sifirdan-dunya` ve `work/current-state` (yalnız bu komut taşındı, 26-29 hâlâ yalnız
  `test`'te). `work` kopyası PC'de derlenmedi, oyunda denenmedi. Madde 31'de iki dal birleşti, bu ayrım kalktı.
- Davranış: açılınca stamina dolar; koşu, tırmanma, süzülme, yüzme, ability (dolu saldırı vb.) ve dalış harcaması hiç düşülmez.
  Yalnız `prop cur_persist_stamina` düşürür. Araçların kendi staminası ve phlogiston kapsam dışı.
- Yer: bütün harcamalar world-combat `change_stamina`'dan geçer; `GmUnlimitedStamina` işareti orada ve `dive.rs` `spend`'de bakılır.
  Düşülmeyen her harcamada istemciye mevcut değer yeniden gönderilir (istemci kendisi sayıyorsa düzelsin diye; gerekli olup olmadığı
  bilinmiyor). Çubuk bir güncellemeden sonra azalırsa ilk bakılacak yer burası.
- **Kullanıcının PC'si (2026-12-27, `test`):** derlendi; koşu, tırmanma, süzülme, yüzme, relog ve `off` oyunda görüldü. Açık:
  Fontaine'de dalış. `cargo test` sonucu bildirilmedi.
- Kontrol (sandbox): protokol deposu ve nightly yok; `stamina.rs` ve `dive.rs` gerçek `ecs`, `commands` ve protobuf derleyicisiyle,
  taklit protokol mesajları ve taklit komşu modüllerle derlendi, testleri geçti (boğulma testleri hariç). `schema.lock` ve
  `COMMANDS.md` girdisi gerçek araçlarla karşılaştırıldı. world-combat'ın kalanı ve game derlenmedi.

### 31. `work/current-state` v0.1.12'ye geçti (ÇALIŞIYOR, YÜKLENDİ, 2026-12-29)

- **İstek:** `work/current-state`'i de son sürüme çıkarmak. Upstream'i ikinci kez birleştirmek yerine `test/sifirdan-dunya`
  (`e48722a7`) birleştirildi: v0.1.12 orada derlenmiş ve oyunda denenmişti, `work`'ün fazladan iki commit'i de aynı stamina işi.
- **Sonuç:** merge commit'inin ağacı `test/sifirdan-dunya` ile bire bir aynı; üstünde yalnız belge commit'i var. Çakışmalar
  yalnız `CLAUDE.md`, `TESTLER.md` ve CATALOGUE'daydı, üçünde de `test` tarafı alındı. Yeniden derlenmedi.
- **Eski dünyaya etkisi:** `resources/open-shen-7.3.toml`'da `[game.boost]` ve `pick_banner` yok, yani ödüller resmî, `banner`
  kapalı. Değişen: upstream v0.1.11 ve v0.1.12, `GoToGroupSuite` düzeltmesi (madde 28).
- **Kullanıcının PC'si (2026-12-29):** eski dünya bu sürümde açıldı, "sorun yok". Geçişten önceki kayıt: `data73-yedek4` (kopyalaması
  istendi, alındığı ayrıca bildirilmedi). v0.1.12 ile yazılan kaydın eski kodla açılacağı garanti değil. Kurulum notları: `pack\7.3` yeni pack olmalı, `abyss73.ps1` çalıştırılmaz, `proto73.ps1` gerekli (madde 27).
- **Unutulan şifre:** auto_create hesaplarında e-posta yok, `/api/v1` sıfırlaması işlemez. Sunucu kapalıyken `accounts.db`'de bir
  hesabın `password_hash`'ine, şifresi bilinen başka bir hesabınki kopyalanır (`sifre73.ps1`, depoda değil; PC'de çalıştı).
  Yanlış yazılan kullanıcı adı yeni, boş bir hesap açar: önce adın doğru olduğuna bakılır, karakterin takma adı farklı olabilir.
- Yalnız v0.1.10'daki hâl gerekirse: `work/current-state`'in `3c300a60` commit'i.

### 32. 12. kata Haziran 2024 canavarları (ÇALIŞIYOR, 2027-01-01)

- **İstek:** 4.7'nin (2024-06-16) Abyss'i, yalnız 12. kat, daha zor. O sezon tabloda 96 numara, ama pack'te 12 odasının
  hiçbirinde grup dosyası yok (sezon 1-62 tam, sonrası eksik; 125 ve 126 var). Bu yüzden sezon 126 açık kalır, canavarları değişir.
- **`abyss12-2024.ps1` (depo kökü, yalnız fork):** `pack\7.3`'te 33914-33916'nın 007/008 grup dosyalarını dalgalarla yeniden yazar.
  Sunucu kapalıyken çalışır; **pack yeniden derlenince tekrar çalıştırılır.** `-Geri` eski hâline döndürür (yedek: `pack\abyss12-yedek`).
- **Seviye:** script seviyesi + odanın `monsterLevel`'i (94/97/99), en çok 200. Varsayılan canavar 120, boss 160; `-Zorluk 1` resmî,
  `-Zorluk 3` 150/200, ya da `-Canavar N -Boss N`. Can eğrisi seviyeyle büyür; oyunun 12. kat can artışı (`LevelEntity_Monster_HpUp_*`)
  bunun üstüne biner.
- **Üstteki boss can çubuğu config_id'ye bağlı:** istemci çubuğu sahne + grup + config_id ile kendi tablosundan açıyor (049, WLD-300).
  Bu odalarda ilk yarının bossu `7045`, ikincininki `8041` numarasını korumalı. Boss başka numara alınca (`7100`) çubuk kafasında
  çıktı, `7045` ile düzeldi. Sohbetten `spawn monster` ile doğan bossun grubu yok, çubuğu hep kafasında.
- **Sınırlar:** seçim ekranı 126'nın canavarlarını gösterir. Pyro Abyss Mage'lerin Smoldering Flames etkisi eklenmedi.
- **Sezon değiştirme:** pack'e `Server/TowerScheduleOverride.json` (`[{"id":1,"scheduleId":N,"start":"…Z","end":"…Z"}]`) konursa
  sunucu o sezonu açar; denenmedi. 16 Ocak'tan sonra 126'yı sabitlemek için kullanılabilir.
- **Kullanıcının PC'si (2027-01-01):** kadro çalışıyor ("oldu"), numara düzeltmesinden sonra boss çubukları üstte ("düzeldi").

## 7.3 geçiş planı (2026-12-17)

**Durum.**
- **2026-12-18 güncellemesi:** kullanıcının istemcisi artık 7.3 ve madde 19'daki kendi 7.3
  kurulumumuzla oynuyor (pack, config, giriş, `defense_id`). Aşağıdaki plan upstream'in asıl
  desteği için hâlâ geçerli; o gelince yerel protokol düzeltmeleri atılır ve upstream alınır.
- Kullanıcının istemcisi 2026-12-17'de hâlâ 7.2 (güncellenmedi). Resmî launcher 7.3'e güncelliyor;
  7.2 istemcisinin bir yedeğini (oyun klasörünün kopyası) tutması önerildi. Upstream'in makinesinde
  7.2 istemcisi kalmadı, yani 7.2 regresyonları upstream'de artık test edilmiyor.
- **Upstream** (`KingRainbow44/Open-Shen`): `upstream/main` bizim `main`'den 60 commit ileride
  (v0.1.6, 2026-12-15). Plan `docs/agents/099_CLIENT_7_3.md` (madde 18'deki merge'le artık bizde de var):
  - Bitti: `v73` protokolü (P1-P4: isimlerin yapıya göre 7.3'e taşınması, ~460 küçük paket hâlâ
    eşlenmemiş), istemci yamasının 7.3 imzaları (C1-C3; `PtrToStringAnsi`, `SdkRsaEncrypt` vb. yeni
    aday), gate/dispatch'in 7.3'ü 7.2'nin yanında kabulü (S2), 7.3 test istemcileri (T1), pack isim
    haritalarının 7.3'e taşınması (R1).
  - Açık: 7.3 pack'inin kurulup doğrulanması (R2/R3), koddaki 7 sabit `v72` (S1: player-watcher,
    feature-activity, feature-gacha, hide and seek, gcg tavern, reunion, robot), 7.3 istemcide yama
    (T2), **oyunda giriş ve temel kontroller (V1)**, dağıtım biçimi (S3).
  - Öneri: 7.2 ve 7.3 ayrı bölge (`accept_versions`), ayrı pack, **ayrı veritabanı** (7.3 kaydı 7.2
    istemcisinde açılmayabilir; ya da kayıtlar yalnız ileri gider).
  - Riskler (upstream planından): giriş akışı (`SdkRsaEncrypt` gövdesi değişti), koruyucu
    `mhypbase.dll` değişti (PLT-11), yeni anahtar id'si, cmd id çakışmaları, yanlış isim eşlemesi,
    7.3 içeriği için Lua/sunucu verisi yok.
- **Kuru merge:** `git merge-tree --write-tree HEAD upstream/main` 2026-12-17'de çakışmasızdı.
  İki tarafın da dokunduğu dosyalar: `resources/src/load.rs`, `transport/proto/schema.lock`,
  `transport/INDEX.md`, CATALOGUE, CHECKLIST, `COMMANDS.md`, game `INDEX.md`, `commands/INDEX.md`,
  `seam/INDEX.md`. (Madde 17'den önce ölçüldü; madde 17 `load.rs`'e eklediği için merge'de tekrar bak.)
- **CATALOGUE numara riski (madde 24'te gerçekleşti ve çözüldü):** bizim ACC-393..400 (ve WLD-265'e eklenen kontrol) kullanıldı;
  upstream'in en büyüğü ACC-392. Upstream ACC-393+ eklerse metin çakışması olmasa da aynı numara iki
  özelliğe gider; merge'den sonra `grep -n "\*\*ACC-39[3-9]\*\*\|\*\*ACC-904\*\*" docs/CATALOGUE.md`
  ile bak, çakışırsa bizimkileri upstream'in en büyüğünden sonrasına yeniden numarala (CLAUDE.md,
  CHECKLIST ve bu dosyadaki atıflar dahil).

**Adımlar (sırayla; her adım yine patch -> kullanıcı testi -> "yükle"):**
1. ~~Madde 17~~ (bitti, 2026-12-17).
2. ~~**Upstream'i al (hâlâ 7.2'de)**~~ (madde 18, bitti ve yüklendi 2026-12-17; aşağıdaki
   komutlar bir sonraki upstream sürümü için de geçerli, bundle yöntemiyle):
   ```sh
   git remote add upstream https://github.com/KingRainbow44/Open-Shen.git   # yoksa
   git fetch upstream
   git checkout main && git merge --ff-only upstream/main && git push origin main
   git checkout work/current-state && git merge main
   git submodule update --init --recursive   # open-shen-proto ve client submodule'leri ilerledi
   ```
   Sonra: çakışmaları çöz (yukarıdaki dosyalar), CATALOGUE numaralarına bak, `cargo build`, bizim
   testleri ve madde 7/9/11/13/14/15/16/17 oyun içi kontrollerini 7.2'de yeniden koş. Upstream
   `accept_versions`'a 7.3'ü ekledi; 7.2 istemciyle girişin bozulmadığını kontrol et.
3. **7.3 pack'i hazır olunca (upstream R2/R3):** 7.3 pack'ini ayrı klasöre koy (ör. `pack/7.3`),
   önce **testleri** çalıştır, sunucuyu sonra:
   ```powershell
   $env:OPEN_SHEN_TEST_PACK = "C:\Users\Boem\Desktop\Open-Shen\pack\7.3"
   cargo test -p open-shen-resources --test load the_real_pack_fills
   ```
   Kırılırsa ya da açılışta `no row fills` görünürse yeni şifreli adı **değerle** bul:
   ```powershell
   # Depot: Yae (5801) satırında 5851'i taşıyan anahtar
   $rows = Get-Content pack\7.3\ExcelBinOutput\AvatarSkillDepotExcelConfigData.json -Raw | ConvertFrom-Json
   $yae = $rows | Where-Object { $_.id -eq 5801 }
   $yae.PSObject.Properties | Where-Object { ($_.Value | ConvertTo-Json -Compress -Depth 6) -match '5851' } | Select-Object Name
   # Talent koşulu: değeri "Hexenzirkel" olan 11 harfli anahtar
   Get-ChildItem pack\7.3\BinOutput\Talent -Recurse -Filter *.json |
     Select-String '"([A-Z]{11})"\s*:\s*"Hexenzirkel"' |
     ForEach-Object { $_.Matches[0].Groups[1].Value } | Sort-Object -Unique
   ```
   (Dosya yolları pack'in 7.2 düzenine göre; 7.3 pack'inde farklıysa `Get-ChildItem -Recurse -Filter
   AvatarSkillDepot*` ile bul.) Bulunan adı ilgili alana ikinci `alias` olarak ekle
   (`#[serde(alias = "LHFOOPMJHBN", alias = "<7.3 adı>")]`) ve birim testine 7.3 adıyla bir satır ekle.
   Depot satırında `proudSkillGroupId` da değiştiyse (`InherentProudSkillOpen` iç anahtarları) aynı
   yolla bul. Koşulun değeri değiştiyse ("Bilinen sınırlar") `grant/mod.rs`
   `HEXENZIRKEL_CONDITION`'a bak. Ayrıca bizim diğer 7.2'ye bağlı varsayımlarımız:
   `builds.toml` artifact id'leri (madde 8; 7.3'te yeni setler/karakterler yok ama id'ler aynı
   kalmalı), Hexenzirkel topic tablosu, feature tag 2001 (Moonsign), Perpetual summon tag'leri.
4. **7.3 istemci (upstream T2/V1 bittikten sonra):** önce 7.2 yedeği, sonra ayrı bölge/veritabanı
   kararı (S3), sonra bizim bütün işaretli ACC/WLD kontrollerimiz 7.3'te yeniden (madde 1, 7, 9,
   11, 13-17; `grep -n "seen by the human 2026-12-1" docs/CATALOGUE.md` listesi).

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
- `crates/open-shen-player-core/src/avatar/mod.rs`, `avatar/skill/gm.rs` (yeni),
  `commands/skill.rs` (yeni), `item/weapon/{gm.rs (yeni),mod.rs,awaken.rs}`
- `crates/open-shen-transport/proto/admin.proto`, `proto/schema.lock`, `src/admin/router.rs`
- `src/open-shen-game/src/admin/exec.rs`, `src/open-shen-game/src/commands/player/give.rs`
- `docs/wiki/COMMANDS.md`, `docs/CATALOGUE.md`, `docs/CHECKLIST.md`, ilgili `INDEX.md`'ler
- `crates/open-shen-world-ability/src/grant/mod.rs`, `src/testing.rs`, `INDEX.md`,
  `crates/open-shen-resources/src/load.rs`, `src/binout/talent.rs,
  `src/excel/scene.rs`, `crates/open-shen-player-core/src/avatar/{info,mod,level}.rs`,
  `src/avatar/skill/depot.rs`, `src/avatar/INDEX.md`, `src/scene_progress/mod.rs`,
  `src/team/counters.rs` (7. madde)
- `crates/open-shen-world-ability/src/lib.rs` (`moon_phase_level`, `moonsign_level`, test modülü),
  `crates/open-shen-world-ability/INDEX.md`, `docs/CATALOGUE.md` ACC-907 (9. madde)
- `give.rs`, `admin/exec.rs`, `admin.proto`, `schema.lock`, `router.rs`, `COMMANDS.md`,
  `CATALOGUE.md` ACC-901, `CHECKLIST.md` (13. madde)
- `crates/open-shen-world-gadget/src/monster/summon.rs` (`has_room`, test),
  `crates/open-shen-world-gadget/INDEX.md`, `crates/open-shen-resources/src/binout/entity/mod.rs`
  (`SummonTag` açıklaması), `docs/CATALOGUE.md` WLD-265 (14. madde)
- `src/open-shen-game/src/commands/player/element.rs` (yeni), `commands/player/mod.rs`,
  `commands/mod.rs`, game `commands/INDEX.md`, player-core `avatar/skill/depot.rs`,
  `avatar/mod.rs`, `avatar/INDEX.md` (15. madde)
- player-core `commands/{avatar,moderation,skill}.rs`, `avatar/skill/mod.rs`, `avatar/mod.rs`,
  `INDEX.md`, `avatar/INDEX.md`, `open-shen-types/src/command_grants.rs` (16. madde)
- `docs/CATALOGUE.md` ACC-902/903, `docs/wiki/COMMANDS.md` (15–16. madde)
- `crates/open-shen-resources/src/{load.rs,excel/avatar/mod.rs,binout/talent.rs,INDEX.md}`,
  `crates/open-shen-resources/tests/load.rs`, `crates/open-shen-world-ability/{src/lib.rs,INDEX.md}`,
  `docs/CATALOGUE.md` ACC-904, `docs/CHECKLIST.md` ACC 1.34 (17. madde)
- `resources/open-shen-7.3.toml` (yeni), `resources/INDEX.md`, `.gitignore` (`/data73/`),
  `TESTLER.md` (yeni, kökte) (19. madde)
- `proto73.ps1` (yeni, kökte; yalnız fork) (20. madde; 22. maddede 8-12. düzeltmeler)
- `sunucu73.bat` (yeni, kökte; yalnız fork, kullanıcının 7.3 başlatıcısı)
- `abyss73.ps1` (yeni, kökte; yalnız fork, pack'teki Abyss grup dosyaları) (21. madde)
- `abyss12-2024.ps1` (yeni, kökte; yalnız fork, pack'teki Abyss grup dosyaları) (32. madde)
- `taarruz73.ps1`, `taarruz-boss73.ps1`: madde 25'te silindi;
  feature-activity `src/activities/{ley_line.rs,INDEX.md}`; world-play `src/gallery/mod.rs` (`start_timed_for`);
  world-scene `src/team/mod.rs` (`resend_scene_team`); game `src/seam/mod.rs`, `src/seam/activity/{mod.rs,ley_line.rs,
  INDEX.md}` ve yeni `ley_line_{challenge,gallery,page}.rs`; `docs/CATALOGUE.md` FUT-12 (22. madde)
- player-core `src/avatar/{info,mod}.rs`, `src/avatar/INDEX.md`; game `src/seam/dungeon/tower.rs`, `src/seam/INDEX.md`;
  `docs/CATALOGUE.md` DUN-66 (23. madde)
- `sunucu73-sifirdan.bat`, `resources/open-shen-7.3-sifirdan.toml` (yeni); player-core `item/{boost.rs (yeni),mod.rs,
  equipment.rs}`, `item/relic/{mod,upgrade,offer,dust}.rs`, `basic/{mod,resin}.rs`; player-quest `daily/mod.rs`;
  feature-tower `settle/reward.rs`; feature-exploration `reward.rs`, `city/{mod,explore}.rs`; feature-gacha `{pick.rs (yeni),banner,handlers,lib,save,state,testing}.rs`,
  `proto/{save.proto,schema.lock}`; game `config.rs`, `preset.rs`, `builder.rs`, `seam/{interact,gacha,monster_drop}.rs`,
  `commands/{mod.rs,banner.rs (yeni)}`; types `command_grants.rs`; open-shen `all_in_one/mod.rs` (test); `.gitignore`;
  `docs/CATALOGUE.md` ACC-908/909 (26. madde)
- world-group `src/{suite,spawn,persist}.rs`, `INDEX.md`; `docs/CATALOGUE.md` WLD-163 (28. madde)
- player-core `item/{boost.rs,use_item/mod.rs,INDEX.md}`; feature-shop `recharge.rs`, `battle_pass/{handlers,schedule}.rs`; game
  `config.rs`, `preset.rs`; `resources/open-shen-7.3-sifirdan.toml`; `docs/CATALOGUE.md` ACC-910 (29. madde)
- world-combat `src/vitals/{stamina,dive}.rs`, `src/{persist,lib}.rs`, `proto/{save.proto,schema.lock}`, `INDEX.md`; game
  `commands/{mod.rs,scene/combat.rs,INDEX.md}`, `seam/mod.rs`, `builder.rs` (test); `docs/CATALOGUE.md` ACC-911 (30. madde)

## Açık işler / sıradaki adımlar

**Sıradaki iş (2026-12-29): eski dünyada `TESTLER.md` A11 ve A15'in kalanı. Kasvetli Taarruz'un artifact ödülü yalnız 2 Ocak
10:00'a kadar denenebilir. A10 (sıfırdan dünya) bırakıldı.**

**Önceki (2026-12-26): `TESTLER.md` A10 ve A11'in kalanı, sonra onayla `work/current-state`'e birleştirme (madde 31).**

**Önceki (2026-12-25): madde 26'nın oyun içi denemesi (`TESTLER.md` A10), sonra onayla `work/current-state`'e
birleştirme.**
Önceki: `TESTLER.md` A9'un kalanı; istenirse Kasvetli Taarruz'un takım kutuları.

**Önceki (2026-12-23): upstream'in 7.3 protokolünü beklemek (geldi, madde 24).** Kasvetli Taarruz (madde 22) oynanıyor ve yüklendi;
kullanıcı kalan eksiklere (takım kutuları, sayfanın kapanması, üst can çubuğu, sol panel) upstream protokolü
güncelleyince dönmek istiyor. İlk iş o zaman madde 22'nin "Devam ederken" paragrafı.

**Önceki sıradaki iş (2026-12-19):** 7.3 denemesine devam (madde 19-20): `TESTLER.md`'deki kalan A1, A4-A6
testleri (A2, A3 geçti; madde 20 ile enerji küresi, Abyss akışı ve harita düzeldi);
çıkan 7.3 eşleme sorunlarını madde 19'daki yöntemle düzeltmek (yerel protokol düzeltmeleri).
GM modu 0.1.3 ile çalışıyor (2026-12-23, madde 19).
Abyss 12. kat sezon 126'da (madde 21); 11. kat eski sezonda, kullanıcı için önemli değil. 2027-01-16'da
sezon 127 başlayınca yeni katların Lua'sı yine elle yazılacak.

**Eski not (2026-12-17):** madde 18 bitti ve yüklendi. 7.3 planı adım 3: upstream'in 7.3
pack'ini (R2/R3) ve oyun içi 7.3 doğrulamasını (V1) beklemek; o sırada `git fetch upstream` ile
`upstream/main`'i ara ara kontrol et (`git log --oneline main..upstream/main`). Bekleme sırasında
yapılabilecek küçük işler: Abyss "Ödülleri Al" (sezon sıfırlamasında), Perpetual yeniden çağırma
kontrolü, `skill`/`give lv r` oyun kontrolleri (ACC-906, `give` için ACC-394), Kasvetli Taarruz (rafta). Ardından 7.3 planı adım 3 (upstream'in 7.3 pack'ini beklemek).

- Cadılık (7. madde) testleri: temizlikteki `info.rs` testi, `fmt --check` ve paket clippy'si
  kullanıcı PC'sinde çalıştırılmadı (bkz. 7a "Test durumu"). Nicole görevi 76159'un oda kapısı
  (sahne 20354) çıkmıyor; kullanıcı için öncelik değil.
- Kapıyı çalıştır (`fmt`, `clippy -D warnings`, `test`). Tam kapı hiç çalışmadı; madde 18'de
  bulunan kırmızı test (WLD-263) bunun bedeliydi. fmt farkları madde 18'de temizlendi.
- `relic` için `locales/` altına Fluent metinleri gerekebilir (`COMMANDS.md` girdisi madde 18'de
  bless ile üretildi).
- `gm_rewrite` ve `stat`/`sub` parse'ı için birim testleri (Hexerei sayımı madde 17'de).
- Odette/Furina: hangi parçanın neyi çözdüğünü doğrula. Gadget hook'u madde 18'de kalıcı olarak
  silindi; kullanıcı oyunda sorun görmedi, hedefli çözüm düşük öncelik.
- Kapı durumu (2026-12-15, kullanıcının Windows makinesi; aşağıdaki fmt farkları ve
  `items_after_test_module` madde 18'de giderildi, tam kapı hâlâ çalışmadı): `cargo build` geçti.
  - `cargo fmt --all --check` checkpoint kodunda fark buldu: `avatar/skill/mod.rs` (`open_depot`
    döngüsü), `commands/relic.rs`, `item/relic/upgrade.rs` (`gm_rewrite`), `world-ability/src/lib.rs`
    (`HEXEREI` dizisi ve dosya sonu, ikisi de 9. maddede düzeltildi), `world-gadget/src/lib.rs`
    (yorum girintisi). `build` ve
    `gm_set_rolls` dosyaları temiz. Düzeltme: `cargo fmt --all`, ayrı `chore` commit'i.
  - `cargo clippy` `open-shen-client`'ta (Windows DLL, `win/reconnect.rs`, `static_detour!`)
    `too_many_arguments` ile duruyor; upstream kodu, bizim değil. Bizim crate'ler için
    `--exclude open-shen-client` ile çalıştırılmalı, henüz sonucu yok. `gm_rewrite` test
    modülünden sonra durduğu için `items_after_test_module` uyarısı bekleniyor.
  - `cargo test --workspace` henüz çalıştırılmadı.
- `build`: oyun içi kontroller tamam (ACC-905). Açık kalanlar: `cargo test -p open-shen-game build`
  çıktısını gör; Keqing'in Icy Veins sayfası eski (Night build'i foxievi'den), Barbara, Collei,
  Ningguang, Razor, Tartaglia ve Gezgin'in Cryo dışı elementleri KQM/genel bilgiye dayanıyor;
  bunlar güncel bir kaynakla tekrar gözden geçirilebilir. İsteğe bağlı: ad aramasına kısa adlar
  (`ayaka`, `raiden`) eklemek, bu bir kod değişikliği.
- `skill` ve `give lv/r`: testlerin çoğu çalıştırılmadı, oyun içi kontroller işaretlenmedi.
  Ayrıntı ve yapılacaklar: yukarıdaki "5–6 için doğrulama durumu" ve "sorun giderme rehberi".
- Checkpoint commit'ini istenirse kurallara uygun commit'lere böl:
  `fix(world-gadget)`, `fix(player-core)`, `feat(player-core)` ve `feat(world-ability)`.
- Abyss kat atlama "Ödülleri Al" takılması (10. madde): bir sonraki sezon sıfırlamasında
  `log_packets` ile düğmenin 7.2 cmd id'sini yakala, sonra `TakeTowerSkipRewardReq` handler'ı.
- Perpetual Mechanical Array (14. madde): ölen mekaların sonraki fazda yeniden çağrıldığını oyunda
  dene (WLD-265'in işaretsiz kontrolü).
- **Kasvetli Taarruz (Stygian Onslaught): madde 22'de, oynanıyor ve yüklendi (2026-12-23).** Aşağısı
  2026-12-17'nin notu; "sebep teşhis edilmedi" kısmı takvimdi, `LeyLineFight.json` 7.3 pack'inde var.
  Kullanıcı "düşündüğümden uğraştırıcı" deyip erteledi; kod değişmedi.
  - Upstream modu `ley_line` adıyla büyük ölçüde yazmış: `feature-activity/src/activities/ley_line.rs`,
    game seam `activity/ley_line.rs`, plan `docs/agents/083_FEATURE_LEY_LINE.md`, CATALOGUE FUT-12,
    sunucu verisi `docs/agents/079_SERVER_DATA.md` "Stygian Onslaught bosses and rewards". Sezon,
    zorluk kilitleri, takım onayı (20391 -> 28510), zindana giriş, bitiş (26544), rekorlar, popüler
    liste (8055), artifact alanı seçimi/ödülü (7624/5027/22026), arkadaş profili hazır.
  - Belirti: sayfa "Bozukluk Bastırıldı" + "X天X小时后再次解锁" gösteriyor (istemci aktif sezon
    görmüyor). Pack'te 5269013 sezonu 2026-11-11 10:00 – 2026-12-23 09:59:59, yani sunucuya göre
    açık olmalı. Sebep teşhis edilmedi. Adaylar: `time shift`/`time set` ile kaymış saat
    (`time reset`), pack'te 7.2.0 overlay'i ve etkinlik 5269'un koşul grubu 526901 eksik
    (CHECKLIST L25-2), 5269'un takvim satırı açılmıyor, giriş görevi 71670.
    İlk adım: `RUST_LOG=info,open_shen_feature_activity=debug,open_shen_game=debug` ile giriş
    logu, pack'te `526901` araması, kullanıcıya time komutu ve 71670 sorulacak (sorulmadı).
  - Asıl engel: savaş sahnelerinde (30002–30004, zindan 20000–20002) yalnız konum var; boss
    canavarı, challenge ve tetikleyici resmî sunucu verisi. Upstream bunu isteğe bağlı
    `Server/LeyLineFight.json`'dan okuyor (`resources/src/server/challenge/ley_line.rs`
    `LeyLineFightRow`: schedule, difficulty, level, levelConfig, scene, dungeon, monsters
    {round, wave, group, config, monster, level, affixes}, challenges, galleryIds); dosya yok, bu
    yüzden zindan boş ve dövüş bitmiyor. Plan: dosyayı kendimiz yazmak. `LeyLineLevelConfig`
    (87 boss) ad ve canavar ikonu taşıyor -> ikondan monster id; seviye `LeyLineLevel.reviseLevel`
    (39/69/89/99/104/109); konum sahne grubundan; süre bossu öldürme challenge'ından. Üst
    zorlukların güçlendirmeleri tahmin olur. Önce bu sezonun 3 bossu, tek zorluk, tek oyunculu.
  - Ayrıca: zindandaki çık düğmesi bir şey göndermiyor (sunucu 21710 dövüş bağlamını hiç
    göndermiyor; 083 açık soru 14). Relog ile çıkılıyor. Co-op ve arkadaş rekorları yok.

## Değişiklik günlüğü

Yeni satırı en alta ekle: `YYYY-MM-DD: ne yapıldı (commit)`.

- 2026-12-15: Odette/Furina yetenek düzeltmesi, `relic` (custom artifact) komutu, Hexerei
  `SGV_HexenzirkelLevel` desteği (`3ff83ecfa`, checkpoint).
- 2026-12-15: Bu hafıza bölümü oluşturuldu (mimari, sistemler, komut/plugin altyapısı,
  özel geliştirmeler).
- 2026-12-15: `build` komutu (hazır artifact build'leri, foxievi 7.2 belgesi) ve player-core
  `gm_set_rolls` (`c79c460`, `0a08753`). Windows'ta derlendi, Varka ile oyunda çalıştı.
- 2026-12-15: `skill` komutu (talent seviyeleri, düşürme dahil) ve `give ... lv<n> r<n>` (silah
  seviyesi/refinement). Kullanıcı Windows'ta derledi, oyunda denedi ("çalışıyor"); testlerin çoğu
  çalıştırılmadı. Commit'ler: `feat(player-core)` skill, `feat(game)` give, `docs` (bu dosya ve
  COMMANDS/CATALOGUE/CHECKLIST).
- 2026-12-15: Cadılık pasifleri ve cadılık setlerinin görev şartlı etkisi (7. madde):
  `Hexenzirkel` koşullu talent satırları, `special_proud_skill_list` (AvatarInfo, SceneAvatarInfo,
  AvatarSkillDepotChangeNotify). Kullanıcı Windows'ta derledi ve oyunda doğruladı.
- 2026-12-16: `builds.toml` baştan araştırılıp üretildi (madde 8): 123 karakter, 456 build, ID'ler
  pack'le doğrulandı, Sandrone ikonu `MarionetteNew`. Ara patch ve tam patch oyunda denendi,
  kullanıcı doğruladı. Commit'ler: `feat(game)` builds.toml, `docs` (bu dosya, CATALOGUE, CHECKLIST).
- 2026-12-16: Moonsign seviyesi `SGV_MoonPhaseLevel` (madde 9): Night of the Sky's Unveiling
  kriti ve Silken Moon EM'si artık Moonsign seviyesine göre geliyor. Blizzard Strayer'ın statlarda
  görünmemesi normal. Kullanıcı oyunda doğruladı (ACC-396). Commit bekliyor: `fix(world-ability)`.
- 2026-12-16: Abyss kat atlama ekranında "Ödülleri Al" takılması kaydedildi (madde 10, açık):
  muhtemelen `TakeTowerSkipRewardReq` handler'ı yok; kullanıcı bekleme kararı verdi, kod değişmedi.
- 2026-12-16: Witch's Revelation pasifleri (madde 11): depot özel açılışları
  `special_proud_skill_list`'e (`special_passives`). Kullanıcı oyunda doğruladı (Yae, Wriothesley).
  Commit'ler: `fix(player-core)`, `docs` (bu dosya).
- 2026-12-16: Disenchantment in Deep Shadow kritiğinin statlarda görünmemesi incelendi (madde 12):
  vuruş anı efekti, hata değil. Kod değişmedi; Stellar-Conduct'ın koşulu sayıp saymadığı ve
  oyun içi kritik sıklığı testi açık.
- 2026-12-16: `give <player> weapons all <level> <rank>` (madde 13): bütün 3-5 yıldızlı silahlar.
  Kullanıcı derledi, testler geçti; oyunda 244/248 silah verildi, atlananlar madde 13'te.
  Commit'ler: `feat(game)` komut, `docs` (bu dosya).
- 2026-12-17: Perpetual Mechanical Array'in mekaları (madde 14): `maxNum`'suz summon tag'i
  sınırsız sayılıyor. Kullanıcı oyunda doğruladı (mekalar kalıyor, işaretli meka bağışıklığı
  bozuyor); yeniden çağırma denenmedi. `summon` ve `summon_tags` testleri geçti. Commit'ler:
  `fix(world-gadget)`, `docs` (bu dosya).
- 2026-12-17: `element <player> <element>` (madde 15) ve `talent reset <player>
  <active|team|all>` (madde 16). Kullanıcı derledi, testler geçti, oyunda dört kontrol de
  doğrulandı (ACC-398, ACC-399). Commit'ler: `feat(game)` element, `feat(player-core)` talent
  reset, `docs` (bu dosya).
- 2026-12-17: Kasvetli Taarruz (Stygian Onslaught) incelendi ve rafa kaldırıldı ("Açık işler"):
  sayfa kapalı görünüyor (sebep bilinmiyor), boss verisi (`Server/LeyLineFight.json`) yok. Kod
  değişmedi; yalnız bu dosya.
- 2026-12-17: 7.3 değerlendirmesi (upstream 60 commit ileride, 7.3 yarım; plan "7.3 geçiş planı")
  ve madde 17: şifreli iki kolon düz ad + `alias`, boş kolon uyarısı, gerçek pack testi, cadılık
  listesi pack'ten. Kullanıcı derledi; testler ve clippy geçti, oyunda doğrulandı (ACC-400).
  Commit'ler: `feat(resources)`, `refactor(world-ability)`, `docs`.
- 2026-12-17: Hafıza dosyası ayrıntılandı: özel geliştirmeler özet tablosu, push ve PC eşitleme
  akışı, madde 17'nin tasarım kararları ve bilinen sınırları, 7.3 planına komutlarıyla adımlar,
  sıradaki önerilen iş.
- 2026-12-17: Madde 18: GitHub'da `backup/7.2-before-upstream` yedek dalı (`70f6db1`); upstream
  v0.1.6 merge'ü (tek çakışma bir `INDEX.md` satırı), `gm_rewrite` taşındı, gadget'taki ölü hook
  silindi, rustfmt farkları temizlendi, kırmızı WLD-263 testi düzeltildi, CMB-88/WLD-263 ve
  INDEX'ler. Kullanıcıya git bundle olarak verildi; PC'de testler, clippy ve oyun kontrolleri
  geçti (Windows'ta `schema.lock` testi satır sonu yüzünden kırmızı, beklenen).
- 2026-12-17: Madde 18 yüklendi: `main` upstream v0.1.6'ya (`9fdc74e6d`), `work/current-state` merge
  ve temizlik commit'leriyle ileri sarıldı; `backup/7.2-before-upstream` korundu. PC testleri
  (Windows `schema.lock` satır sonu hariç) ve oyun kontrolleri geçti; WLD-263 tek oyunculu kontrol
  işaretli. Hafızaya bundle yöntemi, PC eşitleme ve sıradaki iş yazıldı.
- 2026-12-17: Kullanıcının isteğiyle kesin kural eklendi: `backup/7.2-before-upstream` dalına
  kullanıcı açıkça söylemeden asla dokunulmaz ("Depolar ve akış").
- 2026-12-18: GitHub'da `backup/7.2-final` dalı (`b15db3d`, kullanıcının isteği). 7.3 denemesi
  (madde 19): kullanıcı istemciyi 7.3'e güncelledi; resources deposunun `v7.3.0+202612152045`
  etiketinden 7.3 pack'i derlendi, tuzak testi geçti; `resources/open-shen-7.3.toml` (ayrı `data73`),
  istemci yaması 7.3'te bütün imzaları buldu, giriş çalıştı; GM modu `NetworkManager.Tick` yüzünden
  çalışmıyor, sohbet konsolu açıldı; yerel protokol düzeltmesi `AttackResult.defense_id` ile
  canavarlar hasar alıyor. Test listesi `TESTLER.md`. Commit'ler: `chore` config, `docs` test listesi
  ve bu dosya.
- 2026-12-18: 7.3'te A2 testleri geçti (cadılık pasifleri, setler ve silah buff'ları, Varka, Night of
  the Sky's Unveiling kritiği, Yae/Wriothesley ekleri). Skirk'ün Serpent's Subtlety göstergesi E ile
  dolmuyordu: ikinci yerel protokol düzeltmesi `AbilityMetaAddSpecialEnergyValue` (7.3 adı
  `AKPADLIMLAL`, alan 10), kullanıcı uyguladı ve oyunda doğruladı. `AbilityMetaModifierDurabilityChange`
  aday olarak not edildi. Commit: `docs` (bu dosya ve `TESTLER.md`).
- 2026-12-18: Mavuika'nın göstergesi 7.3'te doğrulandı (relog dahil); A3 (7.3'ün yeni karakterleri)
  geçti. Madde 8a: `build`'e Anastasya ve Danica (Game8, 9 build; Epochal Advent = set 15049), patch
  olarak verildi, oyunda denenmedi. PC'de `cargo test -p open-shen-game build` madde 13'ten kalan iki kırmızı
  `handler` testini gösterdi (build testleriyle ilgisiz); `give` dal sırası düzeltildi (`give-order.patch`).
- 2026-12-18: Madde 8a ve `give` dal sırası oyunda doğrulandı ve yüklendi. Commit'ler: `feat(game)`
  builds.toml, `fix(game)` give, `docs` (bu dosya, `TESTLER.md`, CATALOGUE).
- 2026-12-19: Madde 20: 7.3'te eşlenmemiş alanlar yüzünden harita noktaları kilitli, Abyss "0. Kat"
  ve her odadan sonra bitiyor, enerji küresi yoktu. Düzeltmeler (GenerateElemBall, Summon,
  ApplyEntityId payload'ları; `GetScenePointRsp.unlocked_point_list`; Abyss'in altı alanı) kökteki
  yeni `proto73.ps1`'de, madde 19'un iki düzeltmesiyle birlikte. Belirsiz alanlar oyunda denenerek
  bulundu; hepsi doğrulandı. Epochal Advent kritiğinin statlarda görünmemesi hata değil. Kullanıcı
  patch'i uyguladı, hepsini yeniden denedi ve yükledi. Commit'ler: `chore` betik, `docs` (bu dosya,
  `TESTLER.md`).
- 2026-12-19: Kullanıcı PowerShell 7'ye geçti (`pwsh` 7.7.1); madde 19 ve `TESTLER.md`'deki çalıştırma
  komutları ona göre (`cmd /c` yok, log UTF-8). Kullanıcının 7.3 başlatıcısı `sunucu73.bat` `pwsh`'e
  geçirilip depoya kondu; sunucu artık onunla açılıyor. Commit'ler: `chore` bat, `docs`.
- 2026-12-19: Madde 21: 7.3 Abyss'te sezon 126'nın 12. katı eski sezonun canavarlarıyla açılıyordu (pack'in
  oda Lua'ları sezon 125'in kopyası). Kökteki yeni `abyss73.ps1` 33914–33916'nın altı boss satırını yeni
  sezonla değiştiriyor; kadro rehberden, kimlikler pack tablolarından. Kullanıcı uyguladı, oyunda çalıştı ve
  yükledi. 11. kat eski sezonda bırakıldı. Commit'ler: `chore` betik, `docs` (bu dosya, `TESTLER.md`).
- 2026-12-21: Madde 22: Kasvetli Taarruz sayfası takvim yüzünden kapalıydı (pack'te 5269'un satırı 12-15'te
  bitiyor); kökteki yeni `taarruz73.ps1` 5269013 ve 5269014'ü yazıyor. Zindanın içi boştu: `fight_bosses`
  (feature-activity) ve seam'de boss doğurma, son boss ölünce zafer. Patch olarak verildi; derlenmedi,
  oyunda denenmedi. Commit bekliyor: `chore` betik, `feat(feature-activity)`, `feat(game)`, `docs`.
- 2026-12-21: Madde 22 beşinci tur: bağlam ve çıkış diyaloğu oyunda çalıştı, "Savaş Tamamlandı" geldi. Kilit
  bu sezonun temizlemesini de sayıyor; bitiş paketine savaş alanı süreleri (`proto73.ps1` madde 9,
  `fight_won_by_round`) (`taarruz5.patch`). Resmî akış (hazırlık gadget'ı, takım ekranı) not edildi, açık iş.
- 2026-12-21: Madde 22 dördüncü tur: savaş alanı sırası oyunda doğrulandı. Takım ekranını istemci kendisi
  atlıyor (Normal–Zor muhtemelen tek takım). Çıkış düğmesi için dövüş bağlamı: 7.3 cmd 3815 bulundu, base'e
  `LeyLineChallengeContextNotify` (`proto73.ps1` madde 8, sandbox'ta protokol crate'leri derlenerek doğrulandı),
  sunucu sahneye girişte ve her savaş alanında gönderiyor (`taarruz4.patch`). Oyunda denenmedi.
- 2026-12-21: Madde 22 üçüncü tur: sayfa açıldı, zindana girildi, boss doğup savaştı. Yanlış boss
  (en düşük `levelConfigId`, Yengeç) yerine savaş alanları seviye satırının sırasıyla (`DIBOJPCFGLL`:
  Dalgabüken, Yengeç, Moongecko) birer birer doğuyor, üçüncü ölünce zafer (`fight_battlefields`,
  `taarruz3.patch`). Açık: takım dizme ekranı ve çıkış düğmesi (21710 dövüş bağlamı, madde 22).
- 2026-12-21: Madde 22 ikinci tur: takvim açıldı ama sayfa kapalıydı; hesaptaki eski, kapanmış 5269013
  kaydı aynı schedule'la yeniden açılmıyordu. `taarruz73.ps1` 5269013'ü 2026-12-16'dan başlatıyor
  (`taarruz2.patch`, ilk patch'in üstüne).
- 2026-12-21: Madde 22 altıncı tur (oyunda): zorluklar aynı sezonda açılıyor, Tehlikeli/Korkusuz'da takım ekranı
  geliyor, "Mücadele Tamamlandı" toplam süre ve "Yeni Rekor"la geliyor. Sorunlar: yalnız 1. takımla dövülüyor,
  bitişte savaş alanı satırları "BossName/XXs", çıkış diyaloğunda 0 sn. Kullanıcının hedefi (resmî sunucudaki
  gibi), yapılanlar, sorunlar ve plan madde 22'ye yazıldı. Kullanıcının isteğiyle yalnız `CLAUDE.md` ve
  `TESTLER.md` yüklendi; kod (taarruz1-5.patch) PC'de. Commit: `docs`.
- 2026-12-23: Madde 22, 7-17. turlar: savaş alanı başına takım, mor anahtar ve hazırlık, 10 dakikalık geri sayım,
  yeniden dene / bırak, bitiş ve çıkış ekranlarındaki adlar ve süreler, İmparator'un gadget'ları, sezon 5269014'ün
  bossları (`taarruz-boss73.ps1`). Eksikler: takım kutuları, sayfanın kapanması (son hâli denenmedi), üst can çubuğu,
  sol panel. Kullanıcı "yeterli" dedi ve yükletti; upstream'in 7.3 protokolü gelince devam. Commit'ler: `chore`
  betikler, `feat(world-play)`, `feat(world-scene)`, `feat(feature-activity)`, `feat(game)`, `docs`.
- 2026-12-23: GM modu 7.3'te çalışıyor: kurulu panel 0.1.2'ydi, 0.1.3 kuruldu (madde 19). Kod değişmedi.
  Commit: `docs`.
- 2026-12-23: Madde 23: Abyss'te yeniden başlatınca iki takımın bekleme süreleri sıfırlanıyor, oyunda doğrulandı.
  Commit'ler: `feat(player-core)`, `fix(game)`, `docs`.
- 2026-12-24: Madde 24: upstream v0.1.8 `test/upstream-0.1.8` dalında birleştirildi, Kasvetli Taarruz upstream'in
  gerçek mesaj adlarına geçti, `proto73.ps1` tek alana indi. Kullanıcı ana kontrolleri oyunda doğruladı.
- 2026-12-24: Madde 24 yüklendi. Madde 25: upstream v0.1.10 `test/upstream-0.1.10` dalında birleştirildi; Kasvetli
  Taarruz upstream'in koduna geçti, iki `taarruz` betiği silindi, bizim ACC kayıtları 9xx'e taşındı. `abyss73.ps1` yeni
  pack'e uyarlandı. Kullanıcı ana kontrolleri oyunda doğruladı.
- 2026-12-25: Madde 26: sıfırdan oynanacak ikinci 7.3 dünyası, `[game.boost]` ödülleri ve `banner` komutu
  `test/sifirdan-dunya` dalında yazıldı; kullanıcının isteğiyle ayrı dal olarak yüklendi, birleştirme denemeden sonra.
- 2026-12-26: Madde 27: upstream v0.1.12, aktif hesabın dalı `test/sifirdan-dunya` üstünde birleştirildi
  (`test/upstream-0.1.12`); Moonsign yazımı upstream'e geçti, `sunucu73-deneme.bat` eklendi. Kopyada denendi, asıl hesap geçti ve yüklendi.
- 2026-12-26: Madde 28: `GoToGroupSuite` yaşayan canavarları silmiyor; Dragonspine'ın Ruin Guard ve Ruin Grader dövüşleri
  bu yüzden başlamıyordu. Kullanıcı derledi, oyunda düzeldiğini söyledi ve yükletti.
  Commit'ler: `fix(world-group)`, `docs`.
- 2026-12-26: Madde 28'in kalan iki kontrolü (buz, alttaki iki Ruin Grader) oyunda geçti. Madde 29: battle pass premium ve 10 kat
  ödül, 1 Mora'lık Welkin günde 50.000 primogem. Kullanıcı derledi ve oyunda doğruladı. Commit'ler: `feat`, `docs`.
- 2026-12-27: Madde 30: `stamina <player> on|off` (sınırsız stamina). Kullanıcı derledi, oyunda doğruladı (dalış açık) ve iki dala da yükletti. Commit'ler:
  `feat(game)`, `docs`.
- 2026-12-28: Madde 31: `test/sifirdan-dunya` (v0.1.12, madde 26-30) `work/current-state`'e birleştirildi; kod `test` ile aynı.
  Bundle olarak verildi. Commit'ler: merge, `docs`.
- 2026-12-29: Madde 31 yüklendi: kullanıcı eski dünyayı v0.1.12'de açtı ("sorun yok"), sıfırdan dünyayı bıraktı. Tek çalışma dalı
  `work/current-state`; dosyanın başına "Hangi daldayız" kutusu eklendi. Commit: `docs`.
- 2027-01-01: Madde 32: 12. kata Haziran 2024 canavarları, seviyeleri yükseltilmiş; kökteki yeni `abyss12-2024.ps1`. Boss can
  çubuğunun config_id'ye bağlı olduğu bulundu. Kullanıcı ikisini de oyunda doğruladı. Commit: `chore`.
