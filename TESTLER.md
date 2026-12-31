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

- Önce `.\proto73.ps1` çalıştırılmış olmalı (`CLAUDE.md` madde 24): sonunda yeşil "tamam" ve
  `1 file changed` yazmalı. `git submodule update`'ten sonra yeniden çalıştır.
- Abyss 12. katı yeni sezonun (126) bosslarıyla açmak için depo kökünden `.\abyss73.ps1` (`CLAUDE.md`
  madde 21): sonunda yeşil "tamam" yazmalı. Pack yeniden derlenince tekrar çalıştır; geri almak için
  `.\abyss73.ps1 -Geri`. Sunucu kapalıyken çalıştır, sonra sunucuyu yeniden aç. **0.1.12'nin pack'inde gerekmez**, bosslar
  hazır (madde 27).
- Paket satırlı log için elle açarken sunucuyu açmadan önce aynı pencerede
  `$env:RUST_LOG = "info,open_shen_gate=debug,open_shen_game=debug"` (yalnız o pencerede geçerli);
  `sunucu73.bat` bunu kendisi yapar.
- GM komutları: GM paneli (co-op tuşunun yanındaki düğme, bkz. A6) ya da arkadaş listesindeki
  "Server"a sohbetten yaz (ör. `give @s mora 10`).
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
- [x] Varka: yetenek sayfası normal; 4'lü A Day Carved From Rising Winds ile +%20 kritik (madde 7, ACC-904)
  (2026-12-18)
- [ ] Takım Bonusu > Cadılık: yalnız Varka -> 1 ve Saklı Ayin kapalı; 4 cadılık karakteri -> 4 ve
  etkin; savaşta Saklı Ayin ikinci cadılık karakteriyle geliyor (ACC-904)
- [x] Yae: Witch's Revelation pasifi açık, ulti Sesshou Sakura'ları yok etmiyor, değiştirince pasif
  açık kalıyor; Wriothesley de (madde 11) (2026-12-18)
- [x] Zibai (4'lü Night of the Sky's Unveiling) + Columbina: Lunar tepkiden 4 sn içinde kritik +%30;
  tek Moonsign karakteriyle +%15 (ACC-907) (2026-12-18, kritik buff'ı)
- [ ] Aino (4'lü Silken Moon's Serenade): takım EM'si tek Moonsign'la +60, ikiyle +120 (ACC-907)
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
- [x] "Mücadeleye en baştan başla": E ve Q bekleme süreleri sıfırlanıyor (madde 23) (2026-12-23)
- [ ] Sezon özeti / "Ödülleri Al" ekranı çıkarsa düğme çalışıyor mu (madde 10). Takılırsa logu sakla:
  düğmenin cmd id'sini burada yakalarız
- [ ] 12. katın bir odası: canavarlar doğuyor, süre işliyor, yıldızlar sayılıyor, ikinci yarıya geçiş
- [ ] Oda bitince ödül ve yıldızlar kaydediliyor, relog sonrası duruyor
- [ ] Perpetual Mechanical Array: 4 meka kalıyor ve vurulabiliyor, işaretli meka bağışıklığı bozuyor
  (madde 14, WLD-265)
- [ ] Perpetual: ilk mekalar ölünce sonraki bağışık fazda yeniden çağrılıyor (madde 14, WLD-265 açık kontrol)

### A5. Bizim komutlarımız 7.3'te

- [ ] `build @s arlecchino dps`: liste geliyor, 5 parça giyiliyor (ACC-905)
- [x] `build @s anastasya` ve `build @s danica`: yeni buildler listeleniyor; `build @s anastasya epochal`
  4'lü Epochal Advent (Kritik Hasar taç) giydiriyor, `build @s danica furnace-support` ER kum ve ATK% taçlı
  Heart of the Furnace giydiriyor (ACC-905) (2026-12-18)
- [x] `give @s weapons all 90 5`: sayı makul (7.2'de 244), çanta doğru (ACC-901) (2026-12-18, `give`
  dal sırası düzeltmesinden sonra)
- [ ] `give @s 11509 lv90 r5` ve `give @s 11509 lv80` (ACC-394); `lv90 r5` 2026-12-18'de çalıştı, `lv80`
  denenmedi
- [ ] `relic @s 81521 20 cr cd:5 atk% er em` (madde 2)
- [ ] `skill @s active all 10`, `skill @s active 3 9` (ACC-906)
- [ ] `element @s electro` Gezgin sahadayken (ACC-902)
- [ ] `talent reset @s active` C6 bir karakterde, relog sonrası takımyıldız yok (ACC-903)

### A6. GM modu (`mods/open-shen-gm.dll`)

- [x] Panel 0.1.3 ile GM modu 7.3'te çalışıyor (2026-12-23). 2026-12-18'deki hata (`no match for
  NetworkManager.Tick`) eski 0.1.2 panelindendi; güncelleme yolu `CLAUDE.md` madde 19.

### A7. Kasvetli Taarruz (madde 22; hedef: resmî sunucudaki gibi)

Madde 25'ten beri mod upstream'in kodu ve yeni pack'le çalışıyor; aşağıdakiler eski kodumuzun kayıtları, güncel liste A9.
Sayfa "Görev'e git"
derse önce `quest finish @s 7167002` ve `quest finish @s 7167003`.

Geçenler:

- [x] Sayfa açılıyor: sezon, üç savaş alanı, zorluk listesi (2026-12-21)
- [x] Zor bitince Tehlikeli, Tehlikeli bitince Korkusuz aynı sezonda açılıyor (2026-12-21); Facia da oynanıyor
  (2026-12-23)
- [x] Tehlikeli ve üstünde takım ekranı; kurulan her takım kendi savaş alanında sahada (2026-12-22)
- [x] Mor anahtar ve worktop; başlatınca boss doğuyor, her boss arasında hazırlığa dönülüyor (2026-12-23)
- [x] Üstte 10:00'dan geri sayım (2026-12-23)
- [x] Savaşta yeniden dene ve "Mücadeleyi Bırak"; açık dünyaya çıkınca menü ve çıkış düğmesi normal (2026-12-23)
- [x] Çıkış diyaloğu ve bitiş ekranı boss adları ve süreleriyle doğru (2026-12-23)
- [x] Sezon 5269014'ün bossları (Kimerik Kabukören, Muhafız Kılıcı, Buzul Kurdu) doğuyor ve savaşıyor (2026-12-23)

Açık sorunlar (ayrıntı `CLAUDE.md` madde 22; upstream'in 7.3 protokolü beklenecek):

- [ ] Anahtarın sayfasında takım kutuları dolu
  - FAIL 2026-12-23: 16 ve 17. patch'lerde boş. Yüklenen sürüm (yalnız C ve D cevabı) denenmedi
- [ ] "Başla"dan sonra sayfa kendiliğinden kapanıyor
  - FAIL 2026-12-23: 17. patch'te açık kaldı (16'da kapanıyordu). Yüklenen sürüm denenmedi
- [ ] Üstte boss adı ve can çubuğu
  - FAIL 2026-12-23: can yalnız canavarın başının üstünde
- [ ] Solda "Savaşı X/600sn içinde tamamla / Rekor" paneli
  - FAIL 2026-12-23: panel yok
- [ ] Normal–Zor'da zindanda takım dizme ve boss seçme ("Savaş Alanını Değiştir")

Henüz denenmeyenler:

- [ ] On dakika bitince dövüş kaybediliyor; takım ölünce başarısız bitiş
- [ ] Relog sonrası sayfada zorluk kayıtları ve süreleri duruyor
- [ ] Zor+ artifact ödülü (öncelikli değil)
- [ ] Yeni bossların 1-5. zorluklardaki canı makul (1-3'te ve 4'te kurt için tahmin)

### A8. Upstream v0.1.8 (madde 24, `test/upstream-0.1.8` dalı)

- [x] Derleme geçiyor, giriş normal (2026-12-24)
- [x] Hızlı regresyon (eski düzeltmelerimiz artık upstream protokolünden): canavar hasar alıyor, enerji küresi
  düşüyor, haritada noktalar açık (2026-12-24)
- [x] Skirk'ün göstergesi doluyor (2026-12-24)
- [x] Cadılık ve Moonsign kritikleri (ability hash'leri artık açık): Varka +%20, Zibai + Columbina +%30 (2026-12-24)
- [x] Abyss: soldaki yıldız şartları doğru (2026-12-24)
- [ ] Kasvetli Taarruz: anahtarın sayfasında takım kutuları dolu: **hâlâ boş** (2026-12-24)
- [ ] Kasvetli Taarruz: "Başla" sayfayı kapatıyor: **hâlâ açık kalıyor**, elle kapatılıyor (2026-12-24)
- [x] Kasvetli Taarruz: takımı değiştirip kaydedince dövüş başlamıyor; "Başla" ile yeni takım sahada (2026-12-24)
- [x] Kasvetli Taarruz: yeniden dene ve "Mücadeleyi Bırak" çalışıyor (2026-12-24)
- [x] `give @s 11509 lv90 r5`, `give @s weapons all 90 5`, `build`, `relic`, `skill` çalışıyor (2026-12-24)
- [x] Haritadaki bölge seçicide açılmış ülkeler görünüyor (2026-12-24)

### A9. Upstream v0.1.10 (madde 25, `test/upstream-0.1.10` dalı, yeni pack)

- [x] Derleme geçiyor, giriş normal; canavar hasar alıyor, enerji küresi düşüyor, harita açık (2026-12-24)
- [x] Abyss: 12. katta yeni bosslar (`abyss73.ps1` yeniden çalıştı), yıldız şartları doğru (2026-12-24)
- [x] Abyss: yeniden başlatınca bekleme süreleri sıfırlanıyor (2026-12-24)
- [ ] Abyss: boss seviyeleri 95 / 98 / 100 civarı
- [ ] Kasvetli Taarruz: sayfa açık, sezon 5269014, eski zorluk kayıtları duruyor
- [x] Kasvetli Taarruz: zindanda ortada anahtar (2026-12-24)
- [x] Kasvetli Taarruz: üstte boss can çubuğu (2026-12-24)
- [ ] Kasvetli Taarruz: anahtarın sayfasında takım kutuları dolu
  - FAIL 2026-12-24: v0.1.10'da da boş; kullanıcı için önemli değil
- [x] Kasvetli Taarruz: "Başla" yükleme ekranıyla arenayı yeniden açıyor, sayfa kapanıyor, 5 sn sonra boss geliyor (2026-12-24)
- [x] Kasvetli Taarruz: sayfadan seçilen savaş alanının bossu yükleme ekranıyla geliyor, resmîdeki gibi (2026-12-24)
- [ ] Kasvetli Taarruz: boss ölünce bitiş ekranı ve süre; anahtar geri geliyor; üçü bitince çıkış beliriyor
- [ ] Kasvetli Taarruz: yeniden dene; bırakınca hazırlığa dönüyor, oradan çıkılıyor
- [x] Kasvetli Taarruz: Tehlikeli+ süresi 2 dakika, süre bitince kayıp ve başarısız ekranı (2026-12-24)
- [ ] Kasvetli Taarruz: kalan süre ekranda yazıyor
  - FAIL 2026-12-24: süre işliyor ama ekranda görünmüyor (eski kodumuzda 10:00'dan geri sayıyordu); acil değil
- [x] `build`, `relic`, `skill` çalışıyor (2026-12-24)
- [ ] `give @s weapons all 90 5` çalışıyor
- [ ] Artifact'i menüden yükseltme normal; `relic`'ten sonra da

### A10. Sıfırdan dünya (madde 26) (BIRAKILDI, 2026-12-29)

Kullanıcı eski hesabına döndü; aşağıdaki işaretsizler beklenmiyor.

`sunucu73-sifirdan.bat` ile aç (log `sunucu73-sifirdan.log`). Eski dünya `sunucu73.bat`; ikisi aynı anda açılmaz.

- [x] Eski hesapta artifact üretici: iksirle istenen kadeh geliyor (2026-12-25)
- [x] Yeni kullanıcı adıyla giriş; doğuş ekranı ve oyunun başı açılıyor (2026-12-25)
- [ ] Sıradan sandık 500 primogem veriyor, ekranda tek satırda
- [ ] `banner character @s furina`: dilek menüsünde onun bannerı var; başka karakter yazınca o geliyor
- [ ] 50/50 kaybında başka sınırlı karakter, sonraki 5 yıldız seçilen karakter
- [ ] `banner weapon @s <silah>`: silah bannerı ve kader yolu seçilen silahta
- [ ] Resin dakikada 1 doluyor, 200'ü geçiyor
- [ ] Ley line: mora ve tecrübe kitabı 100 kat
- [ ] Işınlanma noktası ve zindan girişi 500, heykel 1000, heykel seviyesi 2000 primogem
- [ ] Canavar malzemesi üçer üçer düşüyor; boss malzemeleri 3 kat
- [ ] Görev başı 5000, Katheryne'de 5000 primogem
- [ ] Abyss ödülleri 10 kat; 11. ve 12. katta 4'er iksir
- [ ] Üreticide aynı set üçüncü kez tanımlanıyor
- [ ] `sunucu73.bat` ile eski dünya: eski hesap yerinde, ödüller eskisi gibi

### A11. Upstream v0.1.12 (madde 27, `test/upstream-0.1.12` dalı)

`sunucu73-deneme.bat` ile, hesabın kopyasında (`data73-deneme`, `pack\7.3-yeni`; log `sunucu73-deneme.log`).

Kullanıcı kopyada ve asıl hesapta "iyi görünüyor" dedi (2026-12-26); işaretsizler tek tek bildirilmedi.

- [x] Derleme geçiyor, giriş normal, hesap yerinde (2026-12-26)
- [ ] Canavar hasar alıyor, enerji küresi düşüyor, bir sandık açılıyor (ödül hâlâ artırılmış)
- [ ] Açık görev ilerliyor; relog'dan sonra yerinde
- [ ] `banner character @s furina` bannerı açıyor, bir dilek çekiliyor
- [ ] Moonsign: iki Moonsign karakteriyle Lunar tepkide Night of the Sky's Unveiling kritiği +%30, tekiyle +%15 (ACC-907)
- [ ] Abyss: 12. katın bossları ve yıldız şartları doğru (hesap açtıysa)
- [ ] Kasvetli Taarruz: Zor'da bir savaş alanı kazanınca anahtarın doğusunda çiçek, artifact ödülü alınıyor (2 Ocak'a kadar)
- [x] Asıl hesap geçti (`sunucu73-sifirdan.bat`) (2026-12-26)

### A12. Dragonspine dövüşleri (madde 28)

- [x] `133008048`: evre 1'e alınıp `count` 4 yapılınca iki Ruin Guard uyanıyor ve savaşıyor (2026-12-26)
- [x] İkisi ölünce Ruin Grader uyanıyor (2026-12-26)
- [x] Ruin Grader ölünce birkaç saniye sonra ortadaki buz kırılıyor (2026-12-26)
- [x] Altta: buz eritilince iki Ruin Grader uyanıyor (`133008382`) (2026-12-26)
- [ ] Başka bir yerde evre değişince ortada fazladan canavar kalmıyor (genel gözlem)
- [ ] `cargo test -p open-shen-world-group a_monster_kept` geçiyor

### A13. Battle pass ve Welkin (madde 29)

- [x] Battle pass açık, premium katın kilidi yok (2026-12-26)
- [x] Ulaşılan bir seviyenin ödülü listedekinin 10 katı geliyor (iki kattan da) (2026-12-26)
- [x] Silah sandığından bir silah geliyor (2026-12-26)
- [x] Welkin dükkândan alınıyor: 1 Mora gidiyor, 300 genesis ve 50.000 primogem geliyor (2026-12-26)
- [ ] Ertesi gün (04:00) 50.000 primogem daha
- [x] Kristal paketleri hâlâ satılmıyor (2026-12-26)

### A14. Sınırsız stamina (madde 30)

- [x] `stamina @s on`: koşarken, tırmanırken, süzülürken ve yüzerken çubuk hiç azalmıyor, hareket yarıda kesilmiyor (2026-12-27)
- [x] Relog'dan sonra da açık; `stamina @s off` deyince eskisi gibi azalıyor (2026-12-27)
- [ ] Fontaine'de dalarken hızlanınca dalış çubuğu azalmıyor
- [ ] `cargo test -p open-shen-world-combat` geçiyor (Windows'ta yalnız `schema.lock` kırmızı olabilir)
- [ ] `cargo test -p open-shen-game stamina_on_and_off` ve `command_reference` geçiyor

### A15. `work/current-state` v0.1.12'de (madde 31)

Kod `test/sifirdan-dunya` ile aynı. Eski dünyayla: önce `data73`'ü kopyala, sonra `sunucu73.bat`.

- [x] Eski hesap açılıyor; karakterler, eşyalar ve konum yerinde (2026-12-29)
- [ ] Ödüller resmî miktarda (ör. sıradan sandık 500 primogem vermiyor), `banner` "off" diyor
- [ ] `build`, `relic`, `skill`, `stamina` çalışıyor
- [ ] Sıfırdan dünya `sunucu73-sifirdan.bat` ile eskisi gibi açılıyor

### A16. 12. katta Haziran 2024 canavarları (madde 32)

Sunucu kapalıyken depo kökünden `.\abyss12-2024.ps1`; geri dönmek için `-Geri`.

- [x] Yeni canavarlar doğuyor (2027-01-01)
- [x] Kenki (12-2) ve ASIMON'un (12-3) can çubuğu ekranın üstünde (2027-01-01)
- [ ] Üç odanın iki yarısı da bitiyor, süreye göre yıldız veriliyor
- [ ] `-Geri` sezon 126'nın bosslarını geri getiriyor

## B. Açık kalan eski testler (7.2'den; artık 7.3'te de yapılabilir)

- [ ] ACC-906: `skill @s active all 10` (3 yetenek 10, relog'suz), `skill @s active 3 9`
- [ ] ACC-906: `skill @s team e 6` dört sahip olunan karakterle; takımyıldız +3 üstüne ekleniyor
- [ ] ACC-906: `skill @s all all 10`, relog; hepsi 10'da kalıyor
- [ ] ACC-394: `give @s 11509 lv90 r5` (90/90, R5), `give @s 11509 lv80` (80/80, R1)
- [ ] ACC-394: `give @s 202 1000 lv20` reddediliyor (silah değil); hedef offline iken `give @<uid>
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
