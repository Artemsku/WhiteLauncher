# Run locally as the release maintainer. Only publish the .sig file beside the installer.
param([string]$Installer="$PSScriptRoot\WhiteLauncher-Setup.exe",
      [string]$Version, [switch]$Initialize)
$ErrorActionPreference='Stop'
$name='WhiteLauncher-update-v1'
$public=Join-Path $PSScriptRoot 'packages\white_update\publisher.key.pub'
if($Initialize){
    if(Test-Path $public){ throw 'A publisher key is already pinned' }
    if(![Security.Cryptography.CngKey]::Exists($name)){
        $params=[Security.Cryptography.CngKeyCreationParameters]::new()
        $params.ExportPolicy=[Security.Cryptography.CngExportPolicies]::AllowExport
        $params.KeyUsage=[Security.Cryptography.CngKeyUsages]::Signing
        $new=[Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256,$name,$params)
        $new.Dispose()
    }
}
$key=[Security.Cryptography.CngKey]::Open($name)
$signer=[Security.Cryptography.ECDsaCng]::new($key)
try {
    $point=$signer.ExportParameters($false).Q
    $encoded=[Convert]::ToHexString([byte[]](@(4)+$point.X+$point.Y)).ToLowerInvariant()
    if($Initialize){[IO.File]::WriteAllText($public,$encoded);return}
    if($encoded -cne [IO.File]::ReadAllText($public).Trim()){throw 'Unexpected signing identity'}
    if($Version -notmatch '^\d+\.\d+\.\d+$'){throw 'Specify -Version major.minor.patch'}
    $path=(Resolve-Path -LiteralPath $Installer).Path
    $hash=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
    $message=[Text.Encoding]::UTF8.GetBytes("WhiteLauncher/windows-x64/$Version/$hash")
    $sig=$signer.SignData($message,[Security.Cryptography.HashAlgorithmName]::SHA256)
    if(!$signer.VerifyData($message,$sig,[Security.Cryptography.HashAlgorithmName]::SHA256)){throw 'Signature failed'}
    [IO.File]::WriteAllBytes("$path.sig",$sig)
    "Signed $Version SHA256 $hash"
} finally {
    $signer.Dispose()
    $key.Dispose()
}
