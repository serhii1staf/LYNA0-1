param([Parameter(Mandatory=$true)][string]$GameZip,[Parameter(Mandatory=$true)][string]$Output)
$ErrorActionPreference="Stop"
$compiler=Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$icon=Join-Path $PSScriptRoot "..\native\laguna.ico"
$code=Join-Path $PSScriptRoot "Setup.cs"
& $compiler /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /r:System.IO.Compression.dll /r:System.IO.Compression.FileSystem.dll /r:Microsoft.CSharp.dll "/win32icon:$icon" "/resource:$GameZip,payload" "/resource:$icon,icon" "/out:$Output" $code
if($LASTEXITCODE){throw "Installer build failed"}
