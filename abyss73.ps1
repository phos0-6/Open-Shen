# 7.3 Abyss sezon 126 (2026-12-16 – 2027-01-16) canavarları, 12. kat (CLAUDE.md madde 21).
# Pack'teki 33914-33916 sahnelerinin grup dosyaları bir önceki sezonun kopyası; bu betik her yarının
# boss satırını yeni sezonun bossuyla değiştirir. Yalnız pack\7.3'e dokunur (depoda değişiklik yok).
# Depo kökünden çalıştır:
#   .\abyss73.ps1          yeni sezonun bosslarını yazar
#   .\abyss73.ps1 -Geri    eski sezonun satırlarına döner
# Satırların seviyesine bakmaz, dosyadakini korur: 0.1.10'un pack'inde 1, öncekinde 95-100.
# Kaç kez çalıştırılırsa çalıştırılsın sonuç aynıdır. Pack yeniden derlenirse tekrar çalıştır.
# Değişiklik sunucu yeniden başlatılınca geçerli olur.
param([switch]$Geri, [string]$Pack = (Join-Path (Join-Path $PSScriptRoot 'pack') '7.3'))

$ErrorActionPreference = 'Stop'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$script:hata = 0
$script:degisen = 0

$sahne = Get-ChildItem $Pack -Recurse -Directory -Filter '33914' |
  Where-Object { $_.Parent.Name -eq 'Scene' -and (Test-Path (Join-Path $_.FullName 'scene33914_group233914007.lua')) } |
  Select-Object -First 1
if (-not $sahne) { throw "Scene\33914 bulunamadi: $Pack" }
$sahneler = $sahne.Parent.FullName

$konum7 = 'pos = { x = 0.009, y = -0.102, z = 0.006 }, rot = { x = 0.000, y = 0.000, z = 0.000 }'
$konum8 = 'pos = { x = -0.010, y = -0.102, z = 0.023 }, rot = { x = 0.000, y = 0.000, z = 0.000 }'

# Her satır: sahne, grup (7 = ilk yarı, 8 = ikinci yarı), eski sezonun satırı, yeni sezonun satırı.
$satirlar = @(
  # 12-1 ilk yarı: Slime_Moon_01 -> Chimeric Winged Lion (Abyss affix'i 63102)
  @(33914, 7,
    "{ config_id = 7045, monster_id = 20012302, $konum7, level = 95, pose_id = 1001, title_id = 9042, special_name_id = 2904201, affix = { 9009 } }",
    "{ config_id = 7045, monster_id = 26310506, $konum7, level = 95, title_id = 8143, special_name_id = 2814601, affix = { 9009, 55316, 63102 } }"),
  # 12-1 ikinci yarı: Volkodlak_Whale_01 -> Watcher: Fallen Vigil
  @(33914, 8,
    "{ config_id = 8041, monster_id = 25134602, $konum8, level = 95, pose_id = 111, title_id = 7452, special_name_id = 2814701, affix = { 5717, 9009, 55316 } }",
    "{ config_id = 8041, monster_id = 24111101, $konum8, level = 95, title_id = 6192, special_name_id = 2619201, affix = { 9009 } }"),
  # 12-2 ilk yarı: Frostnight Scion -> Immortal Construct
  @(33915, 7,
    "{ config_id = 7045, monster_id = 20081002, $konum7, level = 98, title_id = 2234, special_name_id = 2224101, affix = { 5591, 9009 } }",
    "{ config_id = 7045, monster_id = 25140101, $konum7, level = 98, title_id = 7451, special_name_id = 2745101, affix = { 9009, 55316 } }"),
  # 12-2 ikinci yarı: Volkodlak boss -> Battle-Hardened Glacial Wolf (geçen sezonun 12-2 satırıyla aynı ayarlar)
  @(33915, 8,
    "{ config_id = 8041, monster_id = 25135203, $konum8, level = 98, pose_id = 1002, title_id = 8148, special_name_id = 2815001, affix = { 9009, 55316 } }",
    "{ config_id = 8041, monster_id = 26300402, $konum8, level = 98, pose_id = 100, title_id = 8136, special_name_id = 2814101, affix = { 5576, 9009 }, is_elite = true }"),
  # 12-3 ilk yarı: 26302102 -> Battle-Hardened Chimeric Volkodlak Archer
  @(33916, 7,
    "{ config_id = 7045, monster_id = 26302102, $konum7, level = 100, pose_id = 111, title_id = 8138, special_name_id = 2814001, affix = { 5613, 5638, 9009 } }",
    "{ config_id = 7045, monster_id = 25133802, $konum7, level = 100, title_id = 9032, special_name_id = 2904701, affix = { 9009, 55316 }, is_elite = true }"),
  # 12-3 ikinci yarı: Perpetual Mechanical Array -> Primo Geovishap (Cryo)
  @(33916, 8,
    "{ config_id = 8041, monster_id = 24021101, $konum8, level = 100, title_id = 6101, special_name_id = 2610101, affix = { 9009 } }",
    "{ config_id = 8041, monster_id = 26050301, $konum8, level = 100, title_id = 8003, special_name_id = 2800301, affix = { 9009, 60503 } }")
)

# Satırın seviyesi ne olursa olsun bulan kalıp.
function Kalip([string]$satir) {
  [regex]::Escape($satir) -replace 'level\\ =\\ \d+', 'level\ =\ (?<seviye>\d+)'
}

foreach ($s in $satirlar) {
  $no, $grup, $eski, $yeni = $s
  if ($Geri) { $eski, $yeni = $yeni, $eski }
  $ad = "scene${no}_group2${no}00${grup}.lua"
  $yol = Join-Path (Join-Path $sahneler $no) $ad
  if (-not (Test-Path $yol)) {
    Write-Host "YOK: $ad" -ForegroundColor Red
    $script:hata++
    continue
  }
  $t = [IO.File]::ReadAllText($yol, $utf8)
  $bulunan = [regex]::Matches($t, (Kalip $eski))
  $adetEski = $bulunan.Count
  $adetYeni = [regex]::Matches($t, (Kalip $yeni)).Count
  if ($adetEski -eq 0 -and $adetYeni -eq 1) {
    Write-Host "zaten yapilmis: $ad"
    continue
  }
  if ($adetEski -ne 1 -or $adetYeni -ne 0) {
    Write-Host "ATLANDI (eski $adetEski, yeni $adetYeni eslesme): $ad" -ForegroundColor Red
    $script:hata++
    continue
  }
  $eslesme = $bulunan[0]
  $satir = $yeni -replace 'level = \d+', "level = $($eslesme.Groups['seviye'].Value)"
  $t = $t.Remove($eslesme.Index, $eslesme.Length).Insert($eslesme.Index, $satir)
  [IO.File]::WriteAllText($yol, $t, $utf8)
  Write-Host "degisti: $ad"
  $script:degisen++
}

if ($script:hata -gt 0) {
  Write-Host "$($script:hata) hata; yukaridaki kirmizi satirlara bak." -ForegroundColor Red
  exit 1
}
$yon = if ($Geri) { 'eski sezon' } else { 'sezon 126' }
Write-Host "tamam ($yon, $($script:degisen) dosya degisti). Sunucuyu yeniden baslat." -ForegroundColor Green
