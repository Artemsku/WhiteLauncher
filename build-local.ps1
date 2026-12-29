$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$env:RUSTUP_HOME='D:\RustTools\rustup'
$env:CARGO_HOME='D:\RustTools\cargo'
$env:Path='D:\RustTools\cargo\bin;'+$env:Path
$env:CARGO_TARGET_DIR="$PSScriptRoot\target"
$d=(Resolve-Path .\deps).Path; $m=Get-Item '.\deps\minisign\minisign-win64\x86_64\minisign.exe'; $env:JAVA_HOME='D:\Java 21'; $env:JAVAC='D:\Java 21\bin\javac.exe';$env:Path=$m.DirectoryName+';D:\Java 21\bin;'+$env:Path; $env:ONEFORALL_BUNDLED_EOS_JAR="$d\oneforall-eos-agent-0.4.0.jar"; $env:ONEFORALL_ASM_JAR="$d\asm.jar"; python WhiteLauncher\.github\scripts\verify-eos-agent.py deps; if($LASTEXITCODE){throw 'Signature verification failed'}; 
Set-Location WhiteLauncher; $env:TEMP='D:\testwclient\chatgpt\tmp';$env:TMP=$env:TEMP; $env:CARGO_PROFILE_DEV_DEBUG='0'; $ErrorActionPreference='Continue'; cargo build --offline --locked -p oneclient_app --bin WhiteLauncher -j 6
if ($LASTEXITCODE) {throw 'Build failed'}
python .\whiteclient\tests\verify_embedded.py ..\target\debug\WhiteLauncher.exe
if ($LASTEXITCODE) {throw 'WhiteClient payload verification failed'}
Copy-Item -LiteralPath '..\target\debug\WhiteLauncher.exe' -Destination '..\WhiteLauncher.exe' -Force
Set-Location $PSScriptRoot
