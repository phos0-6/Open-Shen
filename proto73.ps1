# 7.3 yerel protokol düzeltmesi (CLAUDE.md madde 24).
# Eski düzeltmelerin hepsi (defense_id, enerji küreleri, harita, Abyss, Kasvetli Taarruz) upstream v0.1.8'in
# protokolünde (ed0171d) var; bu betikte yalnız onunla uyuşmayan tek alan kaldı.
# Her çalıştırmada crates\open-shen-proto submodule'ünü temizler ve düzeltmeyi baştan uygular, yani kaç kez
# çalıştırılırsa çalıştırılsın sonuç aynıdır. Depo kökünden:
#   .\proto73.ps1          düzeltmeyi uygular
#   .\proto73.ps1 -Geri    upstream'in hâline döner
param([switch]$Geri)

$ErrorActionPreference = 'Stop'
$kok = Join-Path $PSScriptRoot 'crates\open-shen-proto'
$dosya = Join-Path $kok 'v73\proto\cmd_tower.proto'
if (-not (Test-Path $dosya)) { throw "bulunamadi: $dosya (git submodule update --init --recursive)" }

git -C $kok checkout -- .
if ($LASTEXITCODE -ne 0) { throw 'git checkout basarisiz' }
if ($Geri) {
  Write-Host 'tamam: protokol upstream haline dondu.' -ForegroundColor Green
  return
}

# Abyss yıldız şartları (TowerLevelStarCondData): iki uint32'nin numaraları upstream'de bizimkinin tersi.
# Sunucu yalnız star_cond_index'i gönderiyor; 2 numarayla şartlar oyunda doğru göründü (2026-12-19), alan
# eşlenmemişken "Stage conditions to be met" yazıyordu.
$utf8 = New-Object System.Text.UTF8Encoding($false)
$metin = [IO.File]::ReadAllText($dosya, $utf8)
$deger = '  uint32 cond_value = 2;'
$sira = '  uint32 star_cond_index = 7;'
foreach ($satir in $deger, $sira) {
  $adet = ($metin.Length - $metin.Replace($satir, '').Length) / $satir.Length
  if ($adet -ne 1) {
    throw "ATLANDI ($adet eslesme): $satir. Protokol degismis; derleme yapma, ciktiyi Claude'a gonder."
  }
}
$metin = $metin.Replace($deger, '  uint32 star_cond_index = 2;').Replace($sira, '  uint32 cond_value = 7;')
[IO.File]::WriteAllText($dosya, $metin, $utf8)

git -C $kok diff --stat
Write-Host 'tamam: 7.3 duzeltmesi uygulandi (Abyss yildiz sartlari).' -ForegroundColor Green
