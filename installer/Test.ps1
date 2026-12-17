param([string]$Installer,[string]$Repair,[string]$Workspace)
$ErrorActionPreference='Stop'
$OutputEncoding=[Console]::OutputEncoding=[Text.Encoding]::UTF8
if([Threading.Thread]::CurrentThread.ApartmentState -ne 'STA'){throw 'Run with pwsh -STA'}
[Threading.Thread]::CurrentThread.CurrentUICulture=[Globalization.CultureInfo]::GetCultureInfo('nb-NO')
$western=[Text.Encoding]::GetEncoding(1252)
$cyr=[Text.Encoding]::GetEncoding(1251)
$dir=Join-Path (Resolve-Path $Workspace).Path ([Guid]::NewGuid().ToString('N'))
$root=Join-Path $dir 'Bruker\Programs\Laguna\0.5.3'
$desktop=Join-Path $dir 'Bruker\Desktop'
$menu=Join-Path $dir 'Bruker\Start Menu\Programs'
$null=New-Item -ItemType Directory -Path $desktop,$menu
$full=[Reflection.Assembly]::LoadFile((Resolve-Path $Installer).Path).GetType('Setup').GetMethod('Install',[Reflection.BindingFlags]'NonPublic,Static')
$repairOnly=[Reflection.Assembly]::LoadFile((Resolve-Path $Repair).Path).GetType('Setup').GetMethod('Install',[Reflection.BindingFlags]'NonPublic,Static')
function Invoke-Package($pkg,$dest,$desk,$start,$encoding){
    $pkg.Invoke($null,[object[]]@([string]$dest,[string]$desk,[string]$start,$encoding.PSObject.BaseObject))
}
function Assert-That($ok,[string]$what){
    if(!$ok){throw "FAILED $what"}
    "OK $what"
}
function Test-SavedLink($location,$base){
    if(!(Test-Path -LiteralPath $location -PathType Leaf)){return $false}
    $file=Get-Item -LiteralPath $location
    $folder=(New-Object -ComObject Shell.Application).NameSpace($file.DirectoryName)
    $shortcut=$folder.ParseName($file.Name).GetLink()
    $icon=''
    $index=$shortcut.GetIconLocation([ref]$icon)
    return ($shortcut.Path -eq (Join-Path $base 'Laguna.exe') -and $shortcut.WorkingDirectory -eq $base -and $index -eq 0 -and $icon -eq (Join-Path $base 'LagunaOcean.ico'))
}
$latin=Join-Path $desktop 'Laguna V.lnk'
$ru=Join-Path $desktop 'Лагуна V.lnk'
Assert-That ($western.GetString($western.GetBytes('Лагуна V.lnk')) -eq '?????? V.lnk') 'CP1252 reproduces the six question marks'
$missing=$false
try{Invoke-Package $repairOnly $root $desktop $menu $western}catch{$missing=$_.Exception.GetBaseException().Message.Contains('Laguna.exe')}
Assert-That ($missing -and !(Test-Path $latin)) 'repair refuses a missing installation'
$status=Invoke-Package $full $root $desktop $menu $western
Assert-That ((Test-SavedLink $latin $root) -and $status.Contains('Laguna V')) 'first install, nb-NO UI + Western filename, target, icon and working directory'
Assert-That ((Get-ChildItem -LiteralPath $root -Recurse -File).Count -eq 22) '21 game files and icon'
$exe=Join-Path $root 'Laguna.exe'
$settings=Join-Path $root 'laguna.ini'
[IO.File]::WriteAllText($settings,'keep-settings')
$time=[IO.File]::GetLastWriteTimeUtc($exe)
$held=[IO.File]::Open($exe,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
try {
    $null=Invoke-Package $full $root $desktop $menu $western
} finally {$held.Close()}
Assert-That (([IO.File]::GetLastWriteTimeUtc($exe) -eq $time) -and ([IO.File]::ReadAllText($settings) -eq 'keep-settings')) 'same-version reinstall skips identical locked files and keeps settings'
$alt=Join-Path $dir 'OneDrive - Bærum\Рабочий стол'
$null=New-Item -ItemType Directory -Path $alt
$null=Invoke-Package $repairOnly $root $alt $menu $cyr
Assert-That ((Test-SavedLink (Join-Path $alt 'Лагуна V.lnk') $root) -and [IO.File]::GetLastWriteTimeUtc($exe) -eq $time) 'small repair build, Unicode desktop, game untouched'
$blocked=Join-Path $dir 'unavailable-desktop'
$null=New-Item -ItemType Directory -Path $blocked
foreach($name in @('Лагуна V.lnk','Laguna V.lnk')) {
    [IO.File]::WriteAllText((Join-Path $blocked $name),'unrelated')
}
$result=Invoke-Package $full $root $blocked $menu $western
Assert-That ($result.Contains('Пуск') -and (Test-SavedLink (Join-Path $menu 'Laguna V.lnk') $root)) 'occupied desktop names fall back to Start menu'
Assert-That ([IO.File]::ReadAllText((Join-Path $blocked 'Лагуна V.lnk')) -eq 'unrelated') 'unrelated shortcut preserved'
$result=Invoke-Package $full $root '' $blocked $western
Assert-That ($result.Contains('Laguna.exe') -and (Test-Path $exe)) 'desktop unavailable and Start blocked do not fail installation'
$failDesk=Join-Path $dir 'simulated-write-failure'
foreach($name in @('Лагуна V.lnk','Laguna V.lnk')) {
    $null=New-Item -ItemType Directory -Path (Join-Path $failDesk $name)
}
$result=Invoke-Package $repairOnly $root $failDesk '' $western
Assert-That ($result.Contains('Laguna.exe') -and (Get-ChildItem $failDesk -File).Count -eq 0) 'failed shortcut writes leave no partial links'
$data=Join-Path $root 'data/tide.pcm'
$hash=(Get-FileHash -LiteralPath $data).Hash
[IO.File]::WriteAllText($data,'damaged fixture')
$bad=$false
try{Invoke-Package $repairOnly $root $desktop $menu $western}catch{$bad=$_.Exception.GetBaseException().Message.Contains('tide.pcm')}
Assert-That $bad 'repair identifies damaged game data'
$null=Invoke-Package $full $root $desktop $menu $western
Assert-That ((Get-FileHash -LiteralPath $data).Hash -eq $hash) 'full setup repairs damaged data'
$old=Join-Path (Split-Path $root) '0.5.1'
$null=New-Item -ItemType Directory -Path $old
[IO.File]::WriteAllText((Join-Path $old 'player.txt'),'previous-player')
[IO.File]::WriteAllText((Join-Path $old 'laguna.ini'),'older-settings')
$oldLink=(New-Object -ComObject WScript.Shell).CreateShortcut($ru)
$oldLink.TargetPath=Join-Path $old 'Laguna.exe'
$oldLink.Save()
$null=Invoke-Package $full $root $desktop $menu $cyr
Assert-That ((Test-SavedLink $ru $root) -and ([IO.File]::ReadAllText((Join-Path $root 'player.txt')) -eq 'previous-player') -and ([IO.File]::ReadAllText($settings) -eq 'keep-settings')) 'updates previous shortcut, migrates player and preserves newer settings'
"QA_PATH=$root"
