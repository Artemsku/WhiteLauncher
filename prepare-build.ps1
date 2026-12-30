$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$dir=New-Item -ItemType Directory -Force -Path "$PSScriptRoot\.deps"
function Get-BuildAsset([string]$Uri,[string]$File,[string]$Sha=''){
  $dest=Join-Path $dir.FullName $File
  Invoke-WebRequest -UseBasicParsing -Uri $Uri -OutFile $dest
  if($Sha -and (Get-FileHash $dest).Hash -ne $Sha){throw "Checksum mismatch for $File"}
}
Get-BuildAsset 'https://repo.maven.apache.org/maven2/org/ow2/asm/asm/9.10.1/asm-9.10.1.jar' asm.jar ed825d10ab1399c8c0cb669e688cf0c8c82629b4c8399b58352b68e92ca10fcb
Get-BuildAsset 'https://github.com/jedisct1/minisign/releases/download/2.0.1/minisign-2.0.1-win64.zip' mini.zip c96dba875b7b8ad9c0e5f1341182ee1854f03f8b0315dfd7faa39a9770297bf9
Expand-Archive .deps/mini.zip .deps/minisign -Force
$env:Path="$PSScriptRoot\.deps\minisign\minisign-win64\x86_64;$env:Path"
$v=(Get-Content packages/oneclient_core/assets/oneforall-eos-agent-version.txt -Raw).Trim()
foreach($name in @("oneforall-eos-agent-$v.jar",'agent-release.json','agent-release.json.minisig')){
  Get-BuildAsset "https://github.com/OneForAllLauncher/oneforall-helper-agent/releases/download/v$v/$name" $name
}
python .github/scripts/verify-eos-agent.py .deps
if($LASTEXITCODE){throw 'Signature verification failed'}
