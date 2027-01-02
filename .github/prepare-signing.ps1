# Run ONCE on the maintainer's Windows PC. No network, sync or repository writes.
# Keep the private PEM outside all checkouts. Only the public modulus is printed.
[CmdletBinding()]
param([switch]$Initialize, [string]$OpenSslPath, [string]$OpenSslSha256)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Use the Windows mirror account.' }
$openssl = (& "$PSScriptRoot/local-mirror.ps1" -Mode OpenSSL -OpenSslPath $OpenSslPath -OpenSslSha256 $OpenSslSha256).Path
$folder = Join-Path $env:LOCALAPPDATA 'zPlayerMirror\keys'
$path = Join-Path $folder 'windows.pem'
if ($env:ZPLAYER_MIRROR_KEY_FILE) {
    $path = $env:ZPLAYER_MIRROR_KEY_FILE
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw 'Check the configured key path.' }
}
if (!(Test-Path -LiteralPath $path)) {
    if (!$Initialize) { throw 'Missing signing key. Restore the backup or use -Initialize for first enrollment.' }
    if (Test-Path -LiteralPath $folder) { throw 'Key directory already exists. Check backups before continuing.' }
    $sid = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl = [Security.AccessControl.DirectorySecurity]::new()
    $acl.SetOwner($sid)
    $acl.SetAccessRuleProtection($true,$false)
    $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new($sid,'FullControl','ContainerInherit, ObjectInherit','None','Allow'))
    [void][IO.Directory]::CreateDirectory($folder,$acl)
    if (!(Get-Acl -LiteralPath $folder).AreAccessRulesProtected) { throw 'Failed to secure key directory.' }
    & $openssl genrsa -out $path 3072
    if ($LASTEXITCODE) { throw 'Key generation failed.' }
    # Elevated test runners may assign Administrators as the default owner.
    # Set ownership only for the file just created, never modify an existing key.
    $fileAcl = Get-Acl -LiteralPath $path
    $fileAcl.SetOwner($sid)
    Set-Acl -LiteralPath $path -AclObject $fileAcl
}
$result = & $openssl rsa -in $path -noout -modulus
if ($LASTEXITCODE -or $result -cnotmatch '^Modulus=([A-Fa-f0-9]+)$') { throw 'Cannot read signing key.' }
$hex = $Matches[1]
if ($hex.Length -notin @(512,768,1024)) { throw 'Expected RSA 2048/3072/4096.' }
$bytes = for ($i=0; $i -lt $hex.Length; $i+=2) { [Convert]::ToByte($hex.Substring($i,2),16) }
[Convert]::ToBase64String([byte[]]$bytes)
