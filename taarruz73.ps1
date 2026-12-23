# 7.3 Kasvetli Taarruz (etkinlik 5269) takvimi (CLAUDE.md madde 22).
# 7.3 pack'inin Server\ActivitySchedule.json'ında 5269'un tek satırı (sezon 5269013) 2026-12-15'te bitiyor;
# takvim etkinliği kapatınca istemci sayfayı "Bozukluk Bastırıldı" gösteriyor. Bu betik 5269'un satırlarını
# LeyLineChallengeExcelConfigData'daki iki sezonla değiştirir: 5269013 (2026-11-11 – 2026-12-23) ve
# 5269014 (2026-12-23 – 2027-02-03). Sezon saatleri sunucunun saat diliminde okunur; aşağıdaki UTC
# saatleri İstanbul (+03) için. Yalnız pack\7.3'e dokunur (depoda değişiklik yok).
# Depo kökünden, PowerShell 7.5 veya yenisiyle çalıştır:
#   .\taarruz73.ps1          takvimi yazar (ilk çalıştırmada dosyanın yedeğini alır)
#   .\taarruz73.ps1 -Geri    yedeği geri koyar
# Kaç kez çalıştırılırsa çalıştırılsın sonuç aynıdır. Pack yeniden derlenirse tekrar çalıştır.
# Değişiklik sunucu yeniden başlatılınca geçerli olur.
param([switch]$Geri, [string]$Pack = (Join-Path (Join-Path $PSScriptRoot 'pack') '7.3'))

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding($false)

if ($PSVersionTable.PSVersion -lt [version]'7.5') {
  throw "PowerShell 7.5 veya yenisi gerekli (ConvertFrom-Json -DateKind); bu $($PSVersionTable.PSVersion)"
}

$dosya = Join-Path (Join-Path $Pack 'Server') 'ActivitySchedule.json'
if (-not (Test-Path $dosya)) { throw "bulunamadi: $dosya" }
$yedek = "$dosya.taarruz-yedek"

if ($Geri) {
  if (-not (Test-Path $yedek)) {
    Write-Host "yedek yok ($yedek), geri alinacak bir sey yok" -ForegroundColor Yellow
    return
  }
  Copy-Item $yedek $dosya -Force
  Remove-Item $yedek
  Write-Host 'tamam (eski takvim geri geldi). Sunucuyu yeniden baslat.' -ForegroundColor Green
  return
}

$etkinlik = 5269
$yeni = @(
  # Başlangıç sezonun değil (2026-11-11): eski takvimle 2026-12-15 05:59:59Z'de kapanmış bir kayıt, aynı
  # sezonun yeni girişinde ancak başlangıç o bitişten sonraysa yeniden açılır (lifecycle.rs).
  [ordered]@{ scheduleId = 5269013; activityId = $etkinlik; beginTime = '2026-12-16T00:00:00Z'; endTime = '2026-12-23T06:59:59Z' },
  [ordered]@{ scheduleId = 5269014; activityId = $etkinlik; beginTime = '2026-12-23T07:00:00Z'; endTime = '2027-02-03T06:59:59Z' }
)

$satirlar = @(Get-Content $dosya -Raw | ConvertFrom-Json -DateKind String)
$ozet = { param($r) "$($r.scheduleId) $($r.beginTime) $($r.endTime)" }
$simdiki = @($satirlar | Where-Object { $_.activityId -eq $etkinlik } | ForEach-Object { & $ozet $_ })
$istenen = @($yeni | ForEach-Object { & $ozet $_ })
if (($simdiki -join '|') -eq ($istenen -join '|')) {
  Write-Host 'zaten yapilmis: ActivitySchedule.json'
  Write-Host 'tamam (degisiklik yok).' -ForegroundColor Green
  return
}

if (-not (Test-Path $yedek)) { Copy-Item $dosya $yedek }

$kalan = @($satirlar | Where-Object { $_.activityId -ne $etkinlik })
$hepsi = @($kalan + $yeni | Sort-Object { [uint32]$_.scheduleId })
[IO.File]::WriteAllText($dosya, (ConvertTo-Json -InputObject $hepsi -Depth 4), $utf8)

Write-Host "eski 5269 satirlari: $($simdiki -join ', ')"
Write-Host "yeni 5269 satirlari: $($istenen -join ', ')"
Write-Host "tamam ($($hepsi.Count) satir). Sunucuyu yeniden baslat." -ForegroundColor Green
