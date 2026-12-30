param([string]$Deps = "$PSScriptRoot\.deps", [switch]$Release)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$Deps=(Resolve-Path -LiteralPath $Deps).Path
$version=(Get-Content packages/oneclient_core/assets/oneforall-eos-agent-version.txt -Raw).Trim()
$env:ONEFORALL_BUNDLED_EOS_JAR=Join-Path $Deps "oneforall-eos-agent-$version.jar"
$env:ONEFORALL_ASM_JAR=Join-Path $Deps 'asm.jar'
$mini=Join-Path $Deps 'minisign\minisign-win64\x86_64'
if(Test-Path "$mini\minisign.exe"){$env:Path="$mini;$env:Path"}
if($env:JAVA_HOME){$env:JAVAC=Join-Path $env:JAVA_HOME 'bin\javac.exe'}
if((Get-FileHash $env:ONEFORALL_ASM_JAR).Hash -ne 'ed825d10ab1399c8c0cb669e688cf0c8c82629b4c8399b58352b68e92ca10fcb'){throw 'ASM checksum mismatch'}
python .github/scripts/verify-eos-agent.py $Deps
if($LASTEXITCODE){throw 'Agent signature verification failed'}
if(!$env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR="$PSScriptRoot\target"}
$env:CARGO_PROFILE_DEV_DEBUG='0'
$flags=@()
$profile='debug'
if($Release){$flags+='--release';$profile='release'}
cargo build --locked -p oneclient_app --bin WhiteLauncher @flags
if($LASTEXITCODE){throw 'Build failed'}
python whiteclient/tests/verify_embedded.py "$env:CARGO_TARGET_DIR\$profile\WhiteLauncher.exe"
if($LASTEXITCODE){throw 'WhiteClient payload verification failed'}
