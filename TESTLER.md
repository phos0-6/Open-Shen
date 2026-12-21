# Test listesi (fork)

Bizim fork'un yapılacak bütün testleri tek yerde. `CLAUDE.md` gibi bu dosya da Türkçe ve yalnız bu
fork'a ait (upstream'de yok). Resmî oyun içi kontrol kayıtları yine `docs/CATALOGUE.md`'de; burası
kullanıcının takip listesi ve 7.3 denemesinin defteri.

İşaretler: `[ ]` yapılmadı, `[x]` oyunda görüldü (tarihiyle). Başarısız olan bir test altına
`FAIL <tarih>: <ne görüldü>` satırı alır ve geçene kadar kalır.

## Nasıl çalıştırılır

**7.3 sunucusu** (config: `resources/open-shen-7.3.toml`; pack `pack/7.3`, kayıt `data73/`):

Kullanıcı sunucuyu kökteki **`sunucu73.bat`** ile açıyor (çift tık): depo kökünde `pwsh` ile
aşağıdaki komutu çalıştırır, `RUST_LOG`'u paket logu açık olacak şekilde ayarlar
(`info,open_shen_gate=debug,open_shen_game=debug`), log `sunucu73.log`'a UTF-8 yazılır. Elle açmak için
PowerShell 7 (`pwsh`) penceresinde (2026-12-19'dan beri; kırmızı stderr yok):

```powershell
cd C:\Users\Boem\Desktop\Open-Shen
cargo run -p open-shen --bin open-shen -- --config resources/open-shen-7.3.toml 2>&1 | Tee-Object -FilePath sunucu73.log
```

Eski Windows PowerShell 5.1'de aynı satır `cmd /c "... 2>&1" | Tee-Object -FilePath sunucu73.log` biçiminde
yazılır; log UTF-16 olur.

- Önce 7.3 protokol düzeltmeleri uygulanmış olmalı (`CLAUDE.md` madde 19-20). Depo kökünden
  `.\proto73.ps1` (5.1'de `powershell -ExecutionPolicy Bypass -File .\proto73.ps1`): sonunda yeşil "tamam" ve şu satır yazmalı: GitHub'daki
  betikle `6 files changed, 53 insertions(+), 21 deletions(-)`; PC'deki patch'li betikle (madde 22, taarruz5)
  `9 files changed, 123 insertions(+), 23 deletions(-)`. `git submodule update`'ten sonra ya da
  `git -C crates\open-shen-proto diff --stat` başka bir şey gösteriyorsa yeniden çalıştır (betik her
  seferinde temizleyip baştan uygular).
- Abyss 12. katı yeni sezonun (126) bosslarıyla açmak için depo kökünden `.\abyss73.ps1` (`CLAUDE.md`
  madde 21): sonunda yeşil "tamam" yazmalı. Pack yeniden derlenince tekrar çalıştır; geri almak için
  `.\abyss73.ps1 -Geri`. Sunucu kapalıyken çalıştır, sonra sunucuyu yeniden aç.
- Paket satırlı log için elle açarken sunucuyu açmadan önce aynı pencerede
  `$env:RUST_LOG = "info,open_shen_gate=debug,open_shen_game=debug"` (yalnız o pencerede geçerli);
  `sunucu73.bat` bunu kendisi yapar.
- GM komutları: oyunda arkadaş listesindeki "Server"a sohbetten yaz (ör. `give @s mora 10`). GM
  modu (`open-shen-gm.dll`) 7.3'te çalışmıyor, bkz. A6.
- İstemci: 7.3 oyun klasörü `C:\Users\Boem\Desktop\7.3`, oyun exe'den açılır (launcher'dan değil).

**7.2 sunucusu** (eski kurulum, `data/` ve `pack/7.2`):
`cargo run -p open-shen --bin open-shen -- --config resources/open-shen.example.toml` ve 7.2 istemci
yedeği. İkisi aynı portları kullanır; aynı anda çalıştırma.

**Sorun çıkınca gönderilecekler:** ne yaptın, ne gördün ve şunun çıktısı:

```powershell
Select-String -Path sunucu73.log -Pattern 'ERROR|WARN|undecodable|UnknownCmdId|no handler' | Select-Object -Last 40
```

Bir mesajın alanları `_unknown` görünüyorsa (ör. `{"field":9,...}`) ya da bir ability satırında
`"raw":"..."` varsa o paketin `Select-String` satırı da gönderilir: 7.3'te eşlenmemiş alan ya da
mesaj demektir (madde 19'daki `defense_id` ve Skirk düzeltmeleri gibi).

## A. 7.3 oyun içi testleri

### A1. Giriş ve temel dünya

- [x] Mevcut hesapla giriş (`data73`, uid 100000000), oturum `version=V73` (2026-12-18)
- [x] Sohbet konsolu: "Server" listede, komutlar çalışıyor (2026-12-18)
- [x] Canavarlar hasar alıyor (`AttackResult.defense_id` düzeltmesinden sonra, 2026-12-18)
- [x] Skirk: E (normal ve basılı) Serpent's Subtlety veriyor, ulti açılıyor
  (`AbilityMetaAddSpecialEnergyValue` düzeltmesinden sonra, 2026-12-18)
- [x] Mavuika: takım arkadaşlarından Fighting Spirit doluyor, 100'de ulti açılıyor, 200'de duruyor, ulti
  boşaltıyor, karakter değişince ve relog sonrası değer kalıyor (2026-12-18)
- [x] Haritada heykeller, waypoint'ler ve zindan girişleri açık görünüyor, relog sonrası da (madde 20,
  `unlocked_point_list`) (2026-12-19)
- [x] Yetenek vuruşları enerji küresi düşürüyor (madde 20, `AbilityActionGenerateElemBall`) (2026-12-19)
- [ ] Takımdaki karakterler arasında geçiş, waypoint'e ışınlanma, zıplama, tırmanma, süzülme
- [ ] Canavar ölüyor, eşya ve deneyim düşüyor
- [ ] Oyuncu hasar alıyor, can barı düşüyor, iyileşme çalışıyor
- [ ] Element tepkileri: buharlaşma, erime, aşırı yükleme, donma; Lunar tepkiler (Lunar-Charged,
  Lunar-Bloom vb.)
- [ ] Sandık açılıyor, ödülü geliyor
- [ ] Relog sonrası aynı yerde başlanıyor, karakter seviyeleri ve eşyalar duruyor
- [ ] NPC ile konuşma, bir görev adımı ilerliyor
- [ ] Çanta, karakter ekranı, silah ve artifact ekranları açılıyor
- [ ] Yemek yeme, eşya kullanma
- [ ] Gacha ekranı açılıyor, bir dilek çekiliyor (`give @s 223 10` ile Intertwined Fate)

### A2. Bizim düzeltmelerimiz 7.3'te

- [ ] Furina: E'den sonra karakter değiştirince Salon üyeleri kalıyor ve saldırıyor (madde 1a, WLD-263)
- [ ] Odette: özel pasifleri açık, yetenekleri normal (madde 1b)
- [x] 12 cadılık karakterinin pasifi açık, Küçük Cadının Sözlüğü'nde hepsi tamamlanmış (madde 7);
  cadılık setleri ve silah buff'ları da çalışıyor (2026-12-18)
- [x] Varka: yetenek sayfası normal; 4'lü A Day Carved From Rising Winds ile +%20 kritik (madde 7, ACC-400)
  (2026-12-18)
- [ ] Takım Bonusu > Cadılık: yalnız Varka -> 1 ve Saklı Ayin kapalı; 4 cadılık karakteri -> 4 ve
  etkin; savaşta Saklı Ayin ikinci cadılık karakteriyle geliyor (ACC-400)
- [x] Yae: Witch's Revelation pasifi açık, ulti Sesshou Sakura'ları yok etmiyor, değiştirince pasif
  açık kalıyor; Wriothesley de (madde 11) (2026-12-18)
- [x] Zibai (4'lü Night of the Sky's Unveiling) + Columbina: Lunar tepkiden 4 sn içinde kritik +%30;
  tek Moonsign karakteriyle +%15 (ACC-396) (2026-12-18, kritik buff'ı)
- [ ] Aino (4'lü Silken Moon's Serenade): takım EM'si tek Moonsign'la +60, ikiyle +120 (ACC-396)
- [ ] Sunucu açılış logunda `no row fills` yok (madde 17; 2026-12-18 açılışlarında yoktu)
- [x] Gerçek pack testi 7.3 pack'inde geçti: `the_real_pack_fills_...` (2026-12-18)

### A3. 7.3'ün yeni karakterleri

Her yeni karakter için (`avatar add @s "<tam İngilizce ad>"`, `avatar level @s "<ad>" 90`,
`skill @s active all 10`, `talent unlock @s "<ad>" 6`):

- [x] Karakter veriliyor, takıma konuyor, sahaya çıkıyor (2026-12-18)
- [x] Yetenek sayfası çiziliyor (Çince yer tutucu ya da "Skill name" yok) (2026-12-18)
- [x] Pasifler ve takımyıldızlar açık görünüyor (2026-12-18)
- [x] Normal saldırı, E ve Q çalışıyor, hasar veriyor (2026-12-18)
- [x] Çağrılan obje / summon'lar kalıyor ve karakter değişince kaybolmuyor (2026-12-18)
- [x] Varsa takım mekanikleri (Moonsign, cadılık, Stellar vb.) çalışıyor (2026-12-18)
- Not: hangi karakterlerle denendiği yazılmadı ("7.3'ün yeni karakterleri, hepsi çalışıyor").
  `build`'e Anastasya ve Danica eklendi (A5); diğer 7.3 karakterleri için hâlâ boş gelir.

### A4. Spiral Abyss

- [ ] Abyss açılıyor; hangi sezon ve hangi düşmanlar görünüyor (not et)
- [x] Odada kat/oda başlığı doğru ("12. Kat – 1. Oda"), soldaki yıldız şartları ve süre görünüyor;
  1. oda bitince 2. odaya geçiliyor (madde 20) (2026-12-19)
- [x] 12. katta sezon 126'nın bossları doğuyor (`abyss73.ps1`): 12-1 Chimeric Winged Lion / Watcher: Fallen
  Vigil, 12-2 Immortal Construct / Battle-Hardened Glacial Wolf, 12-3 Battle-Hardened Chimeric Volkodlak
  Archer / Cryo Primo Geovishap; savaş ve geçişler sorunsuz (madde 21) (2026-12-19)
- [ ] 11. kat hâlâ sezon 125'in canavarlarıyla (önemli değil; istenirse madde 21'in yöntemiyle)
- [ ] Bir katın 3. odası bitince sonraki kata geçiliyor ya da kat bitti ekranı geliyor (`next_floor_id`,
  `continue_state` 2)
- [ ] Sezon özeti / "Ödülleri Al" ekranı çıkarsa düğme çalışıyor mu (madde 10). Takılırsa logu sakla:
  düğmenin cmd id'sini burada yakalarız
- [ ] 12. katın bir odası: canavarlar doğuyor, süre işliyor, yıldızlar sayılıyor, ikinci yarıya geçiş
- [ ] Oda bitince ödül ve yıldızlar kaydediliyor, relog sonrası duruyor
- [ ] Perpetual Mechanical Array: 4 meka kalıyor ve vurulabiliyor, işaretli meka bağışıklığı bozuyor
  (madde 14, WLD-265)
- [ ] Perpetual: ilk mekalar ölünce sonraki bağışık fazda yeniden çağrılıyor (madde 14, WLD-265 açık kontrol)

### A5. Bizim komutlarımız 7.3'te

- [ ] `build @s arlecchino dps`: liste geliyor, 5 parça giyiliyor (ACC-393)
- [x] `build @s anastasya` ve `build @s danica`: yeni buildler listeleniyor; `build @s anastasya epochal`
  4'lü Epochal Advent (Kritik Hasar taç) giydiriyor, `build @s danica furnace-support` ER kum ve ATK% taçlı
  Heart of the Furnace giydiriyor (ACC-393) (2026-12-18)
- [x] `give @s weapons all 90 5`: sayı makul (7.2'de 244), çanta doğru (ACC-397) (2026-12-18, `give`
  dal sırası düzeltmesinden sonra)
- [ ] `give @s 11509 lv90 r5` ve `give @s 11509 lv80` (ACC-395); `lv90 r5` 2026-12-18'de çalıştı, `lv80`
  denenmedi
- [ ] `relic @s 81521 20 cr cd:5 atk% er em` (madde 2)
- [ ] `skill @s active all 10`, `skill @s active 3 9` (ACC-394)
- [ ] `element @s electro` Gezgin sahadayken (ACC-398)
- [ ] `talent reset @s active` C6 bir karakterde, relog sonrası takımyıldız yok (ACC-399)

### A6. GM modu (`mods/open-shen-gm.dll`)

- FAIL 2026-12-18: mod yükleniyor ve çiziyor ama `game hooks failed, the GM button and transport
  are off: no match for NetworkManager.Tick`. 7.3 istemcisinde fonksiyonun imzası değişmiş.
  Co-op tuşunun yanındaki GM düğmesi çıkmıyor. Geçici çözüm: sohbet konsolu.
- [ ] Modun 7.3 sürümü (yazarı güncellerse) ya da `NetworkManager.Tick`'in 7.3 imzası bulunup mod
  yeniden derlenince: GM düğmesi çıkıyor, bir komut çalışıyor

### A7. Kasvetli Taarruz (madde 22; hedef: resmî sunucudaki gibi)

**Kod GitHub'da değil:** bu testlerin dayandığı değişiklikler kullanıcının PC'sinde patch olarak duruyor
(`taarruz.patch` … `taarruz5.patch`, sırayla, taban `a40de13a7`). Kurulum: patch'ler, sonra sunucu kapalıyken
`.\taarruz73.ps1` (yeşil "tamam") ve `pwsh -File .\proto73.ps1` (`9 files changed, 123 insertions(+),
23 deletions(-)`), sonra `sunucu73.bat`. Sayfa "Görev'e git" derse önce `quest finish @s 7167002` ve
`quest finish @s 7167003`. Zindandan geçici çıkış: çıkış düğmesi -> "Çık" (eskiden relog ya da
`tp @s 977 261 -196 3`).

Geçenler (2026-12-21):

- [x] Sayfa açılıyor: sezon "Dev Dalgaların Arasında Kapışma", üç savaş alanı, zorluk listesi
- [x] "Başla" ile zindana giriliyor, bosslar sayfadaki sırayla doğuyor: 1. Dalgabüken, 2. Yengeç, 3. Moongecko
  (logda `has 3 battlefields`, her biri için `ley line boss ... spawned`)
- [x] Dövüş bağlamı gidiyor (`LeyLineChallengeContextNotify cmd_id=3815`, battlefield 1-2-3)
- [x] Çıkış düğmesi "Mücadele rekorları kaydedilecek" diyaloğunu açıyor, "Çık" zindandan çıkarıyor
  (`PlayerQuitDungeonReq`)
- [x] Üçüncü boss ölünce "Mücadele Tamamlandı": toplam süre ve "Yeni Rekor" (Tehlikeli, 77 sn)
- [x] Zor bitince Tehlikeli, Tehlikeli bitince Korkusuz aynı sezonda açılıyor
- [x] Tehlikeli ve üstünde "Başla" takım ekranını açıyor (üç savaş alanı, her birine takım)

Açık sorunlar (ayrıntı ve plan `CLAUDE.md` madde 22):

- [ ] Tehlikeli+ kurulan üç takımın her biri kendi savaş alanında sahada
  - FAIL 2026-12-21: yalnız 1. takım geliyor, bütün bosslar 1. takımla, takım değiştirilemiyor
- [ ] Bitiş ekranında savaş alanı satırları boss adı ve süresiyle
  - FAIL 2026-12-21: satırlar "BossName / XXs" (şablon), toplam süre doğru
- [ ] Çıkış diyaloğunda "Toplam Geçen Süre" o ana kadarki süre
  - FAIL 2026-12-21: 0 sn
- [ ] Normal–Zor resmî akış: zindana tek ana karakterle giriş, ortadaki "Savaş Hazırlığı" gadget'ı, takım
  ekranı, boss seçimi ("Savaş Alanını Değiştir"), boss başına bitiş ve hazırlığa dönüş
  - FAIL 2026-12-21: takım ekranı yok, açık dünya takımıyla girilip üç boss arka arkaya dövülüyor
- [ ] Boss başına bitiş ekranı ("Savaş Tamamlandı", o bossun süresi, diğerleri "Kayıt Yok") ve "Tüm savaşları
  tamamla 0/3" göstergesi
- [ ] Süre sınırı ve süre bitince kayıp; Tehlikeli+ bir karakter iki takımda olamıyor
- [ ] Takım ölünce başarısız bitiş; yeniden başlatınca yalnız 1. savaş alanının bossu doğuyor
- [ ] Relog sonrası sayfada zorluk kayıtları ve süreleri duruyor
- [ ] Zor+ artifact ödülü (salgın dönemindeyse; öncelikli değil)
- [ ] 2026-12-23 10:00'dan sonra sezon 5269014: sayfa açık (bossları 5269013'ünkü, veri yok)

## B. Açık kalan eski testler (7.2'den; artık 7.3'te de yapılabilir)

- [ ] ACC-394: `skill @s active all 10` (3 yetenek 10, relog'suz), `skill @s active 3 9`
- [ ] ACC-394: `skill @s team e 6` dört sahip olunan karakterle; takımyıldız +3 üstüne ekleniyor
- [ ] ACC-394: `skill @s all all 10`, relog; hepsi 10'da kalıyor
- [ ] ACC-395: `give @s 11509 lv90 r5` (90/90, R5), `give @s 11509 lv80` (80/80, R1)
- [ ] ACC-395: `give @s 202 1000 lv20` reddediliyor (silah değil); hedef offline iken `give @<uid>
  11509 lv90` reddediliyor
- [ ] WLD-263 co-op: ev sahibi Furina'nın E'sini kullanıp değiştiriyor; misafir Salon üyelerini görüyor
- [ ] WLD-263 co-op: kalan iki işaretsiz kontrol (`docs/CATALOGUE.md`)
- [ ] WLD-265: gate trace açıkken moon slime (20012301) çağırınca kontrol (`docs/CATALOGUE.md`)
- [ ] Madde 12: Disenchantment in Deep Shadow; düşük kritikli buildle Superconduct / Stellar-Conduct
  etkisindeki düşmana 20-30 vuruş, kritik sıklığı ekrandakinden ~%16 fazla mı
- [ ] Madde 7: Nicole görevi 76159, `7615905` "Odaya gir" kapısı (düşük öncelik)

## C. Derleme ve birim testleri (PC'de)

- [ ] Tam kapı (hiç çalışmadı):
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --exclude open-shen-client --all-targets -- -D warnings`
    (Windows'ta upstream'in `std::os::unix` / bootstrap hataları bekleniyor; bizim paketler için
    `cargo clippy -p open-shen-player-core -p open-shen-world-ability -p open-shen-world-gadget -p open-shen-resources -p open-shen-game --all-targets -- -D warnings`)
  - `cargo test --workspace` (Windows'ta `schema.lock` testleri satır sonu yüzünden kırmızı; beklenen)
- [ ] 7.3 pack'inde bütün yükleme testleri:
  `$env:OPEN_SHEN_TEST_PACK = "C:\Users\Boem\Desktop\Open-Shen\pack\7.3"` sonra
  `cargo test -p open-shen-resources --test load` (satır sayısı testleri 7.3 için tanımlı olmayabilir;
  kırmızıları not et)
- [x] `cargo test -p open-shen-resources --test load the_real_pack_fills` 7.3 pack'inde (2026-12-18)
- [ ] Bizim paketler filtresiz: `cargo test -p open-shen-player-core`, `-p open-shen-world-ability`,
  `-p open-shen-world-gadget`, `-p open-shen-game`
- [ ] `cargo test -p open-shen-game build` (madde 8'de sonucu bildirilmedi)
