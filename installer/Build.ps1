param([Parameter(Mandatory=$true)][string]$GameZip,[Parameter(Mandatory=$true)][string]$Output,
      [string]$RepairOutput)
$ErrorActionPreference="Stop"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$compiler=Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$icon=Join-Path $PSScriptRoot '..\native\laguna.ico'
$code=Join-Path $PSScriptRoot 'Setup.cs'
$shell=Join-Path $PSScriptRoot 'ShellLinks.cs'
$index=Join-Path $PSScriptRoot ('files-'+[guid]::NewGuid().ToString('N')+'.tmp')
$GameZip=(Resolve-Path -LiteralPath $GameZip).Path
$sha=[Security.Cryptography.SHA256]::Create()
try {
    $zip=[IO.Compression.ZipFile]::OpenRead($GameZip)
    try {
        $lines=foreach($entry in $zip.Entries) {
            if(!$entry.FullName.StartsWith('Laguna53/') -or $entry.FullName.Contains('..')){throw 'Unexpected installation path'}
            if(!$entry.Name){continue}
            $stream=$entry.Open()
            try {$digest=[Convert]::ToBase64String($sha.ComputeHash($stream))}
            finally {$stream.Dispose()}
            "$digest`t$($entry.FullName.Substring('Laguna53/'.Length))"
        }
    } finally {$zip.Dispose()}
    $lines+=[Convert]::ToBase64String($sha.ComputeHash([IO.File]::ReadAllBytes($icon)))+"`tLagunaOcean.ico"
    [IO.File]::WriteAllLines($index,[string[]]$lines,[Text.UTF8Encoding]::new($false))
    $common=@('/nologo','/target:winexe','/platform:x64','/optimize+','/codepage:65001','/r:System.IO.Compression.dll','/r:System.IO.Compression.FileSystem.dll',"/win32icon:$icon","/resource:$index,index")
    & $compiler @common "/resource:$GameZip,payload" "/resource:$icon,icon" "/out:$Output" $code $shell
    if($LASTEXITCODE){throw "Installer build failed"}
    if($RepairOutput) {
        & $compiler @common /define:REPAIR "/out:$RepairOutput" $code $shell
        if($LASTEXITCODE){throw "Repair build failed"}
    }
} finally {
    $sha.Dispose()
    if(Test-Path -LiteralPath $index){Remove-Item -LiteralPath $index}
}
