# 7.3 Kasvetli Taarruz (etkinlik 5269) sezon 5269014'ün (2026-12-23 – 2027-02-03) bossları (CLAUDE.md madde 22).
# Pack'in Server\LeyLineFight.json'ında yalnız bir önceki sezonun (5269013) satırları var; sunucu satırı
# olmayan sezonda eskisini kullandığı için eski bosslar doğuyor. Bu betik yeni sezonun 18 satırını ekler
# (6 zorluk x 3 boss). Yalnız pack\7.3'e dokunur (depoda değişiklik yok).
# Depo kökünden çalıştır:
#   .\taarruz-boss73.ps1          yeni sezonun satırlarını yazar (ilk çalıştırmada dosyanın yedeğini alır)
#   .\taarruz-boss73.ps1 -Geri    yedeği geri koyar
# Kaç kez çalıştırılırsa çalıştırılsın sonuç aynıdır. Pack yeniden derlenirse tekrar çalıştır.
# Değişiklik sunucu yeniden başlatılınca geçerli olur.
param([switch]$Geri, [string]$Pack = (Join-Path (Join-Path $PSScriptRoot 'pack') '7.3'))

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding($false)

$dosya = Join-Path (Join-Path $Pack 'Server') 'LeyLineFight.json'
if (-not (Test-Path $dosya)) { throw "bulunamadi: $dosya" }
$yedek = "$dosya.taarruz-yedek"

if ($Geri) {
  if (-not (Test-Path $yedek)) {
    Write-Host "yedek yok ($yedek), geri alinacak bir sey yok" -ForegroundColor Yellow
    return
  }
  Copy-Item $yedek $dosya -Force
  Remove-Item $yedek
  Write-Host 'tamam (eski satirlar geri geldi). Sunucuyu yeniden baslat.' -ForegroundColor Green
  return
}

$sezon = 5269014

# Arena: zindan, sahne, sahnenin grubu, zindanın hazırlık ve savaş galerileri (LeyLineDungeonExcelConfigData).
$arenalar = @{
  20000 = @{ sahne = 30002; grup = 230002001; galeri = @(83301, 83302) }
  20001 = @{ sahne = 30003; grup = 230003001; galeri = @(83303, 83304) }
  20002 = @{ sahne = 30004; grup = 230004001; galeri = @(83305, 83306) }
}

# Her zorluk: seviye (reviseLevel + 1), arena (eski sezonun aynı zorluktaki arenası; yenisininki bilinmiyor)
# ve üç boss: LeyLineLevelConfigExcelConfigData satırı, canavar, eklenen can affix'leri. Sıra sayfanın sırası:
# Kimerik Kabukören (Chimera_Starlutra), Muhafız Kılıcı (Snegurochka_Contessa_02), Buzul Kurdu
# (Magbeast_Steppenwolf_02_Wind; yanındaki buz ruhunu savaşta kendisi çağırıyor).
# Canavarlar MonsterExcelConfigData'nın bu mod için ayrılmış düşük/orta/yüksek kayıtları. Can affix'leri:
# 1-3'te eski sezonunki (+%20), 4-6'da yayımlanmış can değerlerini tam veren toplam. Kurdun 4. zorluktaki
# canı bulunamadı, öteki iki boss'un affix'i (+%300) kullanıldı.
$zorluklar = @(
  @{ no = 1; seviye = 40;  arena = 20002; bosslar = @(@(1014041, 26311003, @(1522)), @(1012043, 25135205, @(1522)), @(1009041, 26300506, @(1522))) }
  @{ no = 2; seviye = 70;  arena = 20002; bosslar = @(@(1014041, 26311003, @(1522)), @(1012043, 25135205, @(1522)), @(1009041, 26300506, @(1522))) }
  @{ no = 3; seviye = 90;  arena = 20001; bosslar = @(@(1014041, 26311003, @(1522)), @(1012043, 25135205, @(1522)), @(1009041, 26300506, @(1522))) }
  @{ no = 4; seviye = 100; arena = 20001; bosslar = @(@(1014051, 26311004, @(1541)), @(1012053, 25135206, @(1541)), @(1009051, 26300508, @(1541))) }
  @{ no = 5; seviye = 105; arena = 20000; bosslar = @(@(1014061, 26311005, @(1523, 1541)), @(1012063, 25135207, @(1543)), @(1009061, 26300510, @(1525, 1543))) }
  @{ no = 6; seviye = 110; arena = 20002; bosslar = @(@(1014061, 26311005, @(1526, 1548)), @(1012063, 25135207, @(1526, 1548)), @(1009061, 26300510, @(1530, 1548))) }
)

# Canavarın kendi affix'leri (MonsterExcelConfigData `affix`).
$kendi = @{
  26311003 = @(5566, 55316, 63105); 26311004 = @(5566, 55316, 63105); 26311005 = @(5731, 55316, 63105)
  25135205 = @(5599, 55316);        25135206 = @(5599, 55316);        25135207 = @(5599, 55316)
  26300506 = @(5599);               26300508 = @(5599, 5605);         26300510 = @(5599, 5605)
}

$yeni = foreach ($z in $zorluklar) {
  $arena = $arenalar[$z.arena]
  $savasAlani = 0
  foreach ($b in $z.bosslar) {
    $savasAlani++
    [ordered]@{
      challenges    = @()
      difficultyId  = $z.no
      dungeonId     = $z.arena
      galleryIds    = $arena.galeri
      levelConfigId = $b[0]
      levelId       = 101400 + $z.no
      monsters      = @([ordered]@{
          affixIds  = @($b[2] + $kendi[$b[1]] | Sort-Object)
          configId  = 1003
          groupId   = $arena.grup
          level     = $z.seviye
          monsterId = $b[1]
          round     = $savasAlani
          wave      = 1
        })
      sceneId       = $arena.sahne
      scheduleId    = $sezon
    }
  }
}

$satirlar = @(Get-Content $dosya -Raw | ConvertFrom-Json)
$kalan = @($satirlar | Where-Object { $_.scheduleId -ne $sezon })
$simdiki = @($satirlar | Where-Object { $_.scheduleId -eq $sezon })
if ((ConvertTo-Json $simdiki -Depth 6 -Compress) -eq (ConvertTo-Json @($yeni) -Depth 6 -Compress)) {
  Write-Host 'zaten yapilmis: LeyLineFight.json'
  Write-Host 'tamam (degisiklik yok).' -ForegroundColor Green
  return
}

if (-not (Test-Path $yedek)) { Copy-Item $dosya $yedek }

[IO.File]::WriteAllText($dosya, (ConvertTo-Json -InputObject @($kalan + $yeni) -Depth 6), $utf8)

Write-Host "tamam ($(@($yeni).Count) yeni satir, toplam $(@($kalan).Count + @($yeni).Count)). Sunucuyu yeniden baslat." -ForegroundColor Green
