$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$env:RUSTUP_HOME='D:\RustTools\rustup'
$env:CARGO_HOME='D:\RustTools\cargo'
$env:Path="D:\RustTools\cargo\bin;$env:Path"
$env:RUSTFLAGS='-C target-feature=+crt-static'
$rc=(Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\rc.exe' | Sort-Object FullName -Descending | Select-Object -First 1).FullName
$crt=(Get-ChildItem 'C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT' -Directory | Sort-Object FullName -Descending | Select-Object -First 1).FullName
if(!$crt -or !$rc){throw 'Windows SDK and MSVC x64 CRT required'}
$app="$PSScriptRoot\target\debug\WhiteLauncher.exe"
python WhiteLauncher\whiteclient\tests\verify_embedded.py $app
if($LASTEXITCODE){throw 'Invalid launcher'}
$payload=[ordered]@{
  'LICENSE'="$PSScriptRoot\WhiteLauncher\LICENSE"
  'NOTICE.txt'="$PSScriptRoot\WhiteLauncher\NOTICE.txt"
  'msvcp140.dll'="$crt\msvcp140.dll"
  'vcruntime140.dll'="$crt\vcruntime140.dll"
  'vcruntime140_1.dll'="$crt\vcruntime140_1.dll"
  'WhiteLauncher.exe'=$app
}
$stage=Join-Path $PSScriptRoot ('tmp\pack-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null
$lines=@('1 ICON "'+ "$PSScriptRoot\WhiteLauncher\packages\oneclient_app\icons\icon.ico" +'"')
$lines+='1 24 "'+"$PSScriptRoot\WhiteLauncher\setup\app.manifest"+'"'
$id=101
foreach($file in $payload.Values){$lines+="$id RCDATA "+[char]34+$file+[char]34;$id++}
($lines -replace '\\','/') | Set-Content "$stage\setup.rc" -Encoding ascii
& $rc /nologo /fo "$stage\setup.res" "$stage\setup.rc"
if($LASTEXITCODE){throw 'Resource compilation failed'}
$target="$PSScriptRoot\WhiteLauncher\setup\target"
cargo rustc --release --offline --locked --target-dir $target --manifest-path WhiteLauncher/setup/Cargo.toml -- -C "link-arg=$stage\setup.res"
if($LASTEXITCODE){throw 'Rust build failed'}
$exe="$stage\WhiteLauncher-Setup.exe"
Copy-Item -LiteralPath "$target\release\white-setup.exe" -Destination $exe
$p=Start-Process -FilePath $exe -ArgumentList '--verify' -PassThru -Wait -WindowStyle Hidden
if($p.ExitCode){throw "Extraction failed in $stage"}
if($p){$p.Dispose()}
foreach($file in $payload.Keys){
 if((Get-FileHash -LiteralPath $payload[$file]).Hash -ne (Get-FileHash -LiteralPath "$stage\verify\$file").Hash){throw "Mismatch: $file"}
}
$link=(New-Object -ComObject WScript.Shell).CreateShortcut("$stage\verify\WhiteLauncher.lnk")
if($link.TargetPath -ne "$stage\verify\WhiteLauncher.exe" -or $link.WorkingDirectory -ne "$stage\verify"){throw 'Shortcut failed'}
$dest="$PSScriptRoot\WhiteLauncher-Setup.exe"
for($attempt=0;;$attempt++){
 try {
  if(Test-Path -LiteralPath $dest){[IO.File]::Replace($exe,$dest,"$stage\old.exe")}else{[IO.File]::Move($exe,$dest)}
  break
 } catch [IO.IOException] {
  if($attempt -ge 10){throw}
  Start-Sleep -Milliseconds 500
 }
}
if(Test-Path -LiteralPath "$stage\old.exe"){Remove-Item -LiteralPath "$stage\old.exe"}
foreach($file in $payload.Keys){Remove-Item -LiteralPath "$stage\verify\$file"}
Remove-Item -LiteralPath "$stage\verify\WhiteLauncher.lnk","$stage\setup.res","$stage\setup.rc"
[IO.Directory]::Delete("$stage\verify")
[IO.Directory]::Delete($stage)
'Verified installer, repair, shortcut and all six files'

