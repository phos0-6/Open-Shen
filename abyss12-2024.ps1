#requires -Version 7
# Sezon 126'nın 12. katına Haziran 2024 (4.7, sezon 96) canavarlarını koyar, seviyelerini yükseltir.
# Yalnız pack\7.3 içindeki 33914-33916 sahnelerinin 007 (ilk yarı) ve 008 (ikinci yarı) grup dosyaları değişir.
# Open-Shen klasöründen, sunucu kapalıyken çalıştır:
#   abyss12-2024.ps1              zor (canavar 120, boss 160)
#   abyss12-2024.ps1 -Zorluk 1    2024'teki resmî seviyeler (95 / 98 / 100)
#   abyss12-2024.ps1 -Zorluk 3    çok zor (canavar 150, boss 200)
#   abyss12-2024.ps1 -Canavar 110 -Boss 140    kendi seviyelerin (en çok 200)
#   abyss12-2024.ps1 -Geri        eski canavarlara döner
# Pack yeniden derlenirse tekrar çalıştır. Sezon 126, 2027-01-16'da biter.
param(
  [ValidateSet(1, 2, 3)][int]$Zorluk = 2,
  [ValidateRange(0, 200)][int]$Canavar = 0,
  [ValidateRange(0, 200)][int]$Boss = 0,
  [switch]$Geri,
  [string]$Pack = (Join-Path (Get-Location).Path 'pack/7.3')
)
$ErrorActionPreference = 'Stop'
$isaret = '-- abyss12-2024'
$utf8 = [Text.UTF8Encoding]::new($false)
if (-not (Test-Path (Join-Path $Pack 'pack.toml'))) { throw "Pack bulunamadı: $Pack. Önce Open-Shen klasörüne geç." }
if (Get-Process -Name 'open-shen' -ErrorAction SilentlyContinue) { throw 'Sunucu açık. Önce sunucu penceresini kapat.' }
$sahneKok = Join-Path $Pack 'Scripts/Scene'
$yedek = Join-Path (Split-Path $Pack -Parent) 'abyss12-yedek'
function Yol([int]$no, [int]$g) { Join-Path $sahneKok "$no/scene${no}_group2${no}00$g.lua" }

# Dalgalar: her iç dizi bir dalga. Kaynak: 4.7'nin 12. kat rehberleri.
$odalar = @(
  @{ No = 33914; Ad = '12-1'; Resmi = 95; G = 7; Dalga = @(@(24040101, 24040201, 24040301), @(24010101), @(24030201, 24030201), @(25410301, 25410201)) }
  @{ No = 33914; Ad = '12-1'; Resmi = 95; G = 8; Dalga = @(@(21030201, 22010101, 22010101), @(22030201, 22030201), @(22080101, 22080101)) }
  @{ No = 33915; Ad = '12-2'; Resmi = 98; G = 7; Dalga = @(, @(25090101)) }
  @{ No = 33915; Ad = '12-2'; Resmi = 98; G = 8; Dalga = @(@(25100101, 25100201), @(24060901, 24060901), @(22050101, 22050101), @(24061201, 24060801, 24060201)) }
  @{ No = 33916; Ad = '12-3'; Resmi = 100; G = 7; Dalga = @(, @(24050101)) }
  @{ No = 33916; Ad = '12-3'; Resmi = 100; G = 8; Dalga = @(@(23020101, 23010601, 23010601), @(26100301, 26160302, 26160302), @(26100401, 26160102, 26160102)) }
)
$bosslar = 25090101, 24050101   # Maguu Kenki, ASIMON

# title_id, special_name_id, affix: Monster tablolarından; affix'e pack'in öteki Abyss satırları gibi 9009 eklendi.
$bilgi = @{
  21030201 = @(3202, 2320201, '1073, 9009');       22010101 = @(4001, 2400101, '2001, 9009')
  22030201 = @(4022, 2402101, '5568, 9009');       22050101 = @(4032, 2403101, '9009')
  22080101 = @(4061, 2406101, '9009');             23010601 = @(5102, 2500101, '9009')
  23020101 = @(5001, 2500101, '9009');             24010101 = @(6001, 2600101, '9009')
  24030201 = @(6006, 2600501, '9009');             24040101 = @(6111, 2611101, '9009')
  24040201 = @(6112, 2611101, '9009');             24040301 = @(6113, 2611101, '9009')
  24050101 = @(6121, 2612101, '9009');             24060201 = @(6132, 2613101, '9009, 40601, 40603')
  24060801 = @(6138, 2613801, '9009, 40601, 40603'); 24060901 = @(6139, 2613901, '9009, 40601, 40603')
  24061201 = @(6142, 2614101, '9009, 40601, 40603'); 25090101 = @(7201, 2720101, '5013, 9009')
  25100101 = @(7144, 2714101, '5045, 9009');       25100201 = @(7145, 2714101, '5045, 9009')
  25410201 = @(7333, 2733301, '5271, 9009');       25410301 = @(7338, 2733801, '5271, 9009')
  26100301 = @(8051, 2805101, '9009');             26100401 = @(8052, 2805201, '9009')
  26160102 = @(8071, 2806101, '9009');             26160302 = @(8073, 2806101, '9009')
}

# Altı dosya da yerinde değilse hiçbir şey yazılmaz.
foreach ($o in $odalar) { if (-not (Test-Path (Yol $o.No $o.G))) { throw "Dosya yok: $(Yol $o.No $o.G). Hiçbir şey değişmedi." } }

if ($Geri) {
  $n = 0
  foreach ($o in $odalar) {
    $y = Yol $o.No $o.G
    if (-not [IO.File]::ReadAllText($y).StartsWith($isaret)) { continue }
    $b = Join-Path $yedek (Split-Path $y -Leaf)
    if (-not (Test-Path $b)) { throw "Yedek yok: $b" }
    Copy-Item $b $y -Force; $n++
  }
  Write-Host "Tamam: $n dosya eski hâline döndü. Sunucuyu yeniden başlat." -ForegroundColor Green
  return
}

if (-not $Canavar) { $Canavar = @{ 1 = 0; 2 = 120; 3 = 150 }[$Zorluk] }
if (-not $Boss) { $Boss = @{ 1 = 0; 2 = 160; 3 = 200 }[$Zorluk] }

# Odanın seviyesi script'tekine eklenir (tablo: 94 / 97 / 99).
$kat = @{}
$zindan = @{}; foreach ($r in (Get-Content (Join-Path $Pack 'ExcelBinOutput/DungeonExcelConfigData.json') -Raw -Encoding utf8 | ConvertFrom-Json -AsHashtable -DateKind String)) { $zindan[[int]$r['id']] = [int]$r['sceneId'] }
foreach ($r in (Get-Content (Join-Path $Pack 'ExcelBinOutput/TowerLevelExcelConfigData.json') -Raw -Encoding utf8 | ConvertFrom-Json -AsHashtable -DateKind String)) { $kat[$zindan[[int]$r['dungeonId']]] = [int]$r['monsterLevel'] }

# Duruşlar (pose_id): pack'in öteki Abyss odalarında aynı canavar varsa en sık kullanılanı alınır.
$say = @{}
Write-Host 'Pack''teki Abyss odalarına bakılıyor...'
$klasorler = Get-ChildItem $sahneKok -Directory | Where-Object { $_.Name -match '^3[3-6]\d{3}$' -and $_.Name -notin '33914', '33915', '33916' }
foreach ($f in ($klasorler | Get-ChildItem -File -Filter '*_group*.lua')) {
  foreach ($m in [regex]::Matches([IO.File]::ReadAllText($f.FullName), 'monster_id\s*=\s*(\d+)[^\r\n]*?pose_id\s*=\s*(\d+)')) {
    $i = [int]$m.Groups[1].Value
    if ($bilgi.ContainsKey($i)) {
      if (-not $say[$i]) { $say[$i] = @{} }
      $say[$i][[int]$m.Groups[2].Value]++
    }
  }
}
$durus = @{}
foreach ($i in $say.Keys) { $durus[$i] = ($say[$i].GetEnumerator() | Sort-Object @{ E = 'Value'; Descending = $true }, Name | Select-Object -First 1).Name }

$yerler = @{ 1 = @(, @(0, -8)); 2 = @(@(-2.5, -8), @(2.5, -8)); 3 = @(@(0, -9), @(-3, -7.5), @(3, -7.5)) }
function Sayi($x) { ([double]$x).ToString('0.000', [Globalization.CultureInfo]::InvariantCulture) }

function Lua($o) {
  $no = $o.No; $g = $o.G; $gid = [int]"2${no}00$g"; $i6 = [int]"2${no}006"; $i9 = [int]"2${no}009"
  $kapi = $g -eq 7 ? 7010 : 8009
  $yari = $g - 6
  $toplam = 0; $satir = @(); $evre = @(); $cfg = $g * 1000 + 100
  $tetik = "`"ANY_MONSTER_LIVE_${g}901`", " + ($o.Dalga.Count -gt 1 ? "`"ANY_MONSTER_DIE_${g}902`", " : '') + "`"CHALLENGE_SUCCESS_${g}903`", `"CHALLENGE_FAIL_${g}904`""
  $dalgaNo = 0
  foreach ($d in $o.Dalga) {
    $dalgaNo++; $tk = $dalgaNo -eq 1 ? "$tetik " : ''; $kimler = @(); $k = 0
    foreach ($id in $d) {
      $bossMu = $id -in $bosslar
      $hedef = $bossMu ? $Boss : $Canavar
      if (-not $hedef) { $hedef = $o.Resmi }
      $lv = [Math]::Max(1, $hedef - $kat[$no])
      $p = $bossMu ? @(0, 0) : $yerler[@($d).Count][$k]
      $t, $ad, $aff = $bilgi[$id]
      $ps = $durus.ContainsKey($id) ? "pose_id = $($durus[$id]), " : ''
      # Oyun üstteki can çubuğunu sahne + grup + config_id ile seçiyor; boss, eski bossun numarasını korumalı.
      $kim = $bossMu ? ($g -eq 7 ? 7045 : 8041) : $cfg++
      $satir += "`t{ config_id = $kim, monster_id = $id, pos = { x = $(Sayi $p[0]), y = -0.102, z = $(Sayi $p[1]) }, rot = { x = 0.000, y = 0.000, z = 0.000 }, level = $lv, ${ps}title_id = $t, special_name_id = $ad, affix = { $aff } }"
      $kimler += $kim; $k++; $toplam++
    }
    $evre += "`t{`n`t`tmonsters = { $($kimler -join ', ') },`n`t`tgadgets = { $kapi },`n`t`tnpcs = { },`n`t`tregions = { },`n`t`ttriggers = { $tk},`n`t`trand_weight = 100`n`t}"
  }
  $son = $o.Dalga.Count + 2
  $bos = { param($gg) "`t{`n`t`tmonsters = { },`n`t`tgadgets = { $gg},`n`t`tnpcs = { },`n`t`tregions = { },`n`t`ttriggers = { },`n`t`trand_weight = 100`n`t}" }
  $evreler = @(& $bos "$kapi ") + $evre + @(& $bos '')
  $h = { param($s) "`tif 0 ~= $s then`n`t`treturn -1`n`tend" }
  $cokDalga = $o.Dalga.Count -gt 1
  $L = [Collections.Generic.List[string]]::new()
  $L.Add($isaret)
  $L.Add("local base_info = {`n`tgroup_id = $gid`n}`n")
  $L.Add("monsters = {`n$($satir -join ",`n")`n}`n`nnpcs = {`n}`n")
  $L.Add("gadgets = {`n`t{ config_id = $kapi, gadget_id = 70290196, pos = { x = 5.917, y = -0.566, z = 2.600 }, rot = { x = 0.000, y = 0.000, z = 0.000 }, level = 1 }`n}`n`nregions = {`n}`n")
  $tr = @("`t{ config_id = 100${g}901, name = `"ANY_MONSTER_LIVE_${g}901`", event = 11, source = `"`", condition = `"`", action = `"action_EVENT_ANY_MONSTER_LIVE_${g}901`" }")
  if ($cokDalga) { $tr += "`t{ config_id = 100${g}902, name = `"ANY_MONSTER_DIE_${g}902`", event = 1, source = `"`", condition = `"condition_EVENT_ANY_MONSTER_DIE_${g}902`", action = `"action_EVENT_ANY_MONSTER_DIE_${g}902`", trigger_count = 0 }" }
  $tr += "`t{ config_id = 100${g}903, name = `"CHALLENGE_SUCCESS_${g}903`", event = 16, source = `"$yari`", condition = `"`", action = `"action_EVENT_CHALLENGE_SUCCESS_${g}903`" }"
  $tr += "`t{ config_id = 100${g}904, name = `"CHALLENGE_FAIL_${g}904`", event = 17, source = `"$yari`", condition = `"`", action = `"action_EVENT_CHALLENGE_FAIL_${g}904`" }"
  $L.Add("triggers = {`n$($tr -join ",`n")`n}`n")
  $degisken = $cokDalga ? "`t{ config_id = 1, name = `"monster_wave`", value = 0, no_refresh = false }`n" : ''
  $L.Add("variables = {`n$degisken}`n")
  $L.Add("init_config = {`n`tsuite = 1,`n`tend_suite = 0,`n`trand_suite = false`n}`n")
  $L.Add("suites = {`n$($evreler -join ",`n")`n}`n")
  # Mücadele başlar
  $L.Add("function action_EVENT_ANY_MONSTER_LIVE_${g}901(context, evt)")
  if ($g -eq 8) { $L.Add("`tlocal seconds = ScriptLib.GetGroupVariableValueByGroup(context, `"TPL_TIME`", $i6)`n`tif seconds == nil or seconds < 0 then`n`t`treturn -1`n`tend") }
  if ($cokDalga) { $L.Add((& $h 'ScriptLib.SetGroupVariableValue(context, "monster_wave", 1)')) }
  $sure = $g -eq 7 ? '1, 197, 600' : '2, 198, seconds'
  $L.Add((& $h "ScriptLib.ActiveChallenge(context, $sure, $gid, $toplam, 0)"))
  $L.Add("`treturn 0`nend`n")
  if ($cokDalga) {
    $L.Add("function condition_EVENT_ANY_MONSTER_DIE_${g}902(context, evt)`n`tif ScriptLib.GetGroupMonsterCount(context) ~= 0 then`n`t`treturn false`n`tend`n`tlocal wave = ScriptLib.GetGroupVariableValue(context, `"monster_wave`")`n`tif wave < 1 or wave >= $($o.Dalga.Count) then`n`t`treturn false`n`tend`n`treturn true`nend`n")
    $L.Add("function action_EVENT_ANY_MONSTER_DIE_${g}902(context, evt)`n`tlocal wave = ScriptLib.GetGroupVariableValue(context, `"monster_wave`") + 1")
    $L.Add((& $h 'ScriptLib.SetGroupVariableValue(context, "monster_wave", wave)'))
    $L.Add("`tScriptLib.AddExtraGroupSuite(context, $gid, wave + 1)`n`treturn 0`nend`n")
  }
  $L.Add("function action_EVENT_CHALLENGE_SUCCESS_${g}903(context, evt)")
  if ($g -eq 7) {
    foreach ($s in "SetGroupVariableValueByGroup(context, `"TPL_TIME`", evt.param2, $i6)", "SetGroupVariableValueByGroup(context, `"stage`", 1, $i6)",
      'TowerMirrorTeamSetUp(context, 2)', "SetGroupGadgetStateByConfigId(context, $i6, 6001, 0)", "SetWorktopOptionsByGroupId(context, $i6, 6001, {176})",
      "SetGroupGadgetStateByConfigId(context, $i9, 9001, 0)", "SetGroupGadgetStateByConfigId(context, $i9, 9002, 0)", 'SetIsAllowUseSkill(context, 0)') { $L.Add((& $h "ScriptLib.$s")) }
  } else { $L.Add((& $h "ScriptLib.SetGroupVariableValueByGroup(context, `"stage`", 2, $i6)")) }
  $L.Add("`treturn 0`nend`n")
  $L.Add("function action_EVENT_CHALLENGE_FAIL_${g}904(context, evt)")
  $L.Add((& $h "ScriptLib.RefreshGroup(context, { group_id = $gid, suite = $son })"))
  $L.Add((& $h 'ScriptLib.CauseDungeonFail(context)'))
  $L.Add("`treturn 0`nend`n")
  $L -join "`n"
}

# Önce hepsi üretilir, sonra yedeklenip yazılır.
$yeni = foreach ($o in $odalar) {
  if (-not $kat[$o.No]) { throw "Sahne $($o.No) için oda seviyesi bulunamadı. Hiçbir şey değişmedi." }
  @{ Yol = Yol $o.No $o.G; Metin = (Lua $o); Oda = $o }
}
$null = New-Item -ItemType Directory -Force $yedek
foreach ($y in $yeni) {
  if (-not [IO.File]::ReadAllText($y.Yol).StartsWith($isaret)) { Copy-Item $y.Yol (Join-Path $yedek (Split-Path $y.Yol -Leaf)) -Force }
  [IO.File]::WriteAllText($y.Yol, $y.Metin, $utf8)
  Write-Host ("  {0} {1}. yarı: {2} dalga yazıldı" -f $y.Oda.Ad, ($y.Oda.G - 6), $y.Oda.Dalga.Count)
}
$sv = { param($x) $x ? "$x" : 'resmî (95/98/100)' }
Write-Host "Duruşu pack'ten bulunan canavar: $($durus.Count)/$($bilgi.Count)"
Write-Host "Tamam: canavar seviyesi $(& $sv $Canavar), boss (Kenki, ASIMON) $(& $sv $Boss). Şimdi sunucuyu aç." -ForegroundColor Green
