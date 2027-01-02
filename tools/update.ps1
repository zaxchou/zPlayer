# Embedded in zPlayer.exe. Runs with the current user's permissions on Windows 10+.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$repo = 'zaxchou/zPlayer'
$mirror = 'https://gitee.com/zaxchou/z-player'
# MSI-PC public key. SHA-256 over DER SPKI: 3d45ef33c3e0c68c43486a932c54a17567971419a18330d7227ac6fea8e2254d
$mirrorModulus = 'pptNZ0kqTrEmQBkv8ruU9CiZovHfvRBOttbr5SqciQ9YxFk0JaDUnKE8FSBs0d/mSei7eLK6PUibZVZWlezzbaoMWt9dSdTII2hdIeJw8qgKKczpw5vxywG0o6+gOV+7hskQecx4lP/bFAB9C4HxuohxvPmgMDHr8HGT0tOCyS62wgo4yjZn8c+OIw8lWHgxgflAdWRA8M2VF/1WBnkBZJ2Qc4L9qrXhwyoDq/zSCjizCSviU+tOLPhRLE9OCFLzpdxXmFZ+eIm0C6UKnlg1YyUWJqa3y8DgpIaUcUbIu/NEq9Ra3ptZ9RDkxEDhgl4m/qZ/ruiBFuo/xEn9+AXLHZ/s6yKcE5uRpCfO5ppDJwrHMhpTLzCgfLyfH3f6uVBqT6XnksmrQ3qy13kgFTrsFEvTIuUkfHdessQ34kP5DEFvxUArDvcVvbzh0Q/NzZhIGVeomaStn+XZo2NJlXLRneOa79Z+InT4rMwtZG97VYXkDhv7oQCqOnoMmoA8fiT1'
$arch = $env:ZP_ARCH
if ($arch -notin @('x64','arm64')) { throw 'Unknown player architecture' }
$gh = Join-Path $env:ProgramFiles 'GitHub CLI\gh.exe'

# Windows PowerShell launched from another host can inherit a module search
# path without Get-FileHash. Use the system .NET SHA-256 implementation.
function Get-StreamDigest($stream) {
    $provider = [System.Security.Cryptography.SHA256]::Create()
    try {
        return [BitConverter]::ToString($provider.ComputeHash($stream)).Replace('-','').ToLowerInvariant()
    } finally { $provider.Dispose() }
}

function Get-ArchiveDigest($file) {
    $stream = [IO.File]::OpenRead($file)
    try { return Get-StreamDigest $stream } finally { $stream.Dispose() }
}

function Read-MirrorRelease {
    $url = 'https://gitee.com/api/v5/repos/zaxchou/z-player/releases'
    $headers = @{ 'User-Agent' = 'zPlayer-Updater' }
    try {
        $release = Invoke-RestMethod -Uri "$url/latest" -UseBasicParsing -MaximumRedirection 0 -Headers $headers -TimeoutSec 10
        if (!$release.tag_name) { throw 'Missing release metadata' }
    } catch {
        # Gitee can serve a 500 on latest while the same repository's list works.
        # Only recover discovery. Never retry a bad signature against another tag.
        for ($attempt = 0; $attempt -lt 2; $attempt++) {
            try {
                $rows = Invoke-RestMethod -Uri ($url + '?per_page=20') -UseBasicParsing -MaximumRedirection 0 -Headers $headers -TimeoutSec 15
                if ($rows -is [string]) { throw 'Invalid release list' }
                break
            } catch {
                $status = [int]$_.Exception.Response.StatusCode
                if ($attempt -gt 0 -or ($status -ge 400 -and $status -lt 500)) { throw }
                Start-Sleep -Seconds 2
            }
        }
        $release = $null
        foreach ($row in $rows) {
            if ($row.prerelease -isnot [bool] -or $row.prerelease -or $row.draft -or $row.tag_name -cnotmatch '^v[0-9]+[.][0-9]+[.][0-9]+$') { continue }
            if (!$release -or [version]$row.tag_name.Substring(1) -gt [version]$release.tag_name.Substring(1)) { $release = $row }
        }
    }
    if ($release.prerelease -isnot [bool] -or $release.prerelease -or $release.draft -or $release.tag_name -cnotmatch '^v[0-9]+[.][0-9]+[.][0-9]+$') {
        throw 'Expected a public stable mirror'
    }
    return $release
}

function Get-MirrorItem($release, [version]$current) {
    if ($arch -cnotin @('x64','arm64') -or $release.body -isnot [string] -or $release.tag_name -isnot [string]) { throw 'Unexpected mirror fields' }
    if (!$mirrorModulus -or $release.prerelease -isnot [bool] -or $release.prerelease -or $release.draft) { throw 'No trusted mirror release' }
    $pattern = '(?m)^zPlayer-windows-v1 (v[0-9]+[.][0-9]+[.][0-9]+) ([0-9a-f]{64}) ([0-9a-f]{64}) ([A-Za-z0-9+/]{512})\r?$'
    $rows = [regex]::Matches([string]$release.body, $pattern)
    if ($rows.Count -ne 1 -or [regex]::Matches($release.body, '(?m)^zPlayer-windows-v1 ').Count -ne 1) { throw 'Expected one signed update record' }
    $fields = $rows[0].Groups
    $tag = $fields[1].Value
    if ($tag -cne $release.tag_name) { throw 'Wrong mirror tag' }
    $message = 'zPlayer-windows-v1 ' + $tag + ' ' + $fields[2].Value + ' ' + $fields[3].Value
    $key = New-Object System.Security.Cryptography.RSAParameters
    $key.Modulus = [Convert]::FromBase64String($mirrorModulus)
    $key.Exponent = [byte[]](1,0,1)
    $rsa = [Security.Cryptography.RSA]::Create()
    try {
        $rsa.ImportParameters($key)
        if ($rsa.KeySize -ne 3072 -or !$rsa.VerifyData([Text.Encoding]::ASCII.GetBytes($message),
                [Convert]::FromBase64String($fields[4].Value), [Security.Cryptography.HashAlgorithmName]::SHA256,
                [Security.Cryptography.RSASignaturePadding]::Pkcs1)) { throw 'Invalid update signature' }
    } finally { $rsa.Dispose() }
    $version = $tag.Substring(1)
    if ([version]$version -lt $current) { throw 'Stale mirror' }
    if ([version]$version -eq $current) { return }
    $name = 'zPlayer-' + $version + '-Windows-' + $arch + '-portable.zip'
    $hash = if ($arch -eq 'arm64') { $fields[3].Value } else { $fields[2].Value }
    return [pscustomobject]@{ Version=$version; Name=$name; Hash=$hash; Url="$mirror/releases/download/$tag/$name" }
}

function Get-StableRelease {
    $api = 'https://api.github.com/repos/' + $repo + '/releases/latest'
    try {
        return Invoke-RestMethod -Uri $api -UseBasicParsing -MaximumRedirection 0 -Headers @{ 'User-Agent' = 'zPlayer-Updater' } -TimeoutSec 10
    } catch {
        # A private repository is invisible to anonymous GitHub clients.
        if ($env:GITHUB_ACTIONS -ne 'true' -or !$env:GH_TOKEN -or !(Test-Path -LiteralPath $gh)) { throw }
        $result = & $gh api --hostname github.com ('repos/' + $repo + '/releases/latest')
        if ($LASTEXITCODE) { throw 'GitHub sign-in required' }
        $script:privateRepo = $true
        return ($result | ConvertFrom-Json)
    }
}

function Select-Update($release, [version]$current) {
    if ($release.draft -or $release.prerelease) { return }
    if ($release.tag_name -cnotmatch '^v([0-9]+\.[0-9]+\.[0-9]+)$') { throw 'Unexpected tag' }
    $version = $Matches[1]
    if ([version]$version -le $current) { return }
    $name = 'zPlayer-' + $version + '-Windows-' + $arch + '-portable.zip'
    if ([version]$version -lt [version]'0.8.0' -and $arch -eq 'x64') {
        $name = 'zPlayer-' + $version + '-Windows-x64.zip'
    }
    $items = @($release.assets | Where-Object { $_.name -ceq $name })
    if ($items.Count -ne 1 -or $items[0].digest -cnotmatch '^sha256:([a-f0-9]{64})$') {
        throw 'Expected one Windows archive with a GitHub digest'
    }
    $hash = $Matches[1]
    $url = 'https://github.com/' + $repo + '/releases/download/v' + $version + '/' + $name
    if ($items[0].browser_download_url -cne $url) { throw 'Unexpected release URL' }
    return [pscustomobject]@{ Version=$version; Name=$name; Hash=$hash; Url=$url }
}

# Bounded, ASCII-only progress on the existing receipt pipe. The GUI peeks
# at complete lines without blocking. Only the final verified receipt counts.
function Write-UpdateProgress([string]$state) {
    if ($env:ZP_PROGRESS -eq '1') { [Console]::WriteLine($state) }
}

function Copy-UpdateStream($source, $output, [long]$length) {
    $buffer = [byte[]]::new(131072)
    $done = 0L
    $last = 0
    while (($count = $source.Read($buffer,0,$buffer.Length)) -gt 0) {
        $done += $count
        if ($done -gt 128MB) { throw 'Update too large' }
        $output.Write($buffer,0,$count)
        if ($length -gt 0) {
            $percent = [Math]::Min(99, [int][Math]::Floor(100.0 * $done / $length))
            if ($percent -gt $last) {
                Write-UpdateProgress ('D' + $percent)
                $last = $percent
            }
        }
    }
    if ($length -gt 0 -and $done -ne $length) { throw 'Incomplete update' }
}

function Receive-Update($item, $destination) {
    Write-UpdateProgress 'D0'

    if ($script:privateRepo -and $item.Url.StartsWith('https://github.com/')) {
        & $gh release download ('v' + $item.Version) --repo ('github.com/' + $repo) --pattern $item.Name --output $destination
        if ($LASTEXITCODE) { throw 'GitHub download failed' }
    } else {
        $request = [Net.HttpWebRequest]::Create($item.Url)
        $request.UserAgent = 'zPlayer-Updater'
        $request.Timeout = 30000
        $request.ReadWriteTimeout = 30000
        $response = $request.GetResponse()
        try {
            if ($response.ResponseUri.Scheme -ne 'https') { throw 'Unexpected redirect' }
            $output = [IO.File]::Open($destination,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
            try { Copy-UpdateStream $response.GetResponseStream() $output $response.ContentLength }
            finally { $output.Dispose() }
        } finally { $response.Dispose() }
    }
}

function Save-Update($item, $cache) {
    [void][IO.Directory]::CreateDirectory($cache)
    $dest = Join-Path $cache ($item.Hash + '.zip')
    if (Test-Path -LiteralPath $dest) {
        Write-UpdateProgress 'V'
        if ((Get-ArchiveDigest $dest) -eq $item.Hash) { return }
    }
    # The Rust parent can remove a partial download if the user switches sources.
    $tmp = Join-Path $cache "download-$PID.part"
    if ([IO.File]::Exists($tmp)) { [IO.File]::Delete($tmp) }
    try {
        Receive-Update $item $tmp
        Write-UpdateProgress 'V'
        if ((Get-ArchiveDigest $tmp) -ne $item.Hash) { throw 'Incorrect SHA-256' }
        Move-Item -LiteralPath $tmp -Destination $dest -Force
    } finally {
        if ([IO.File]::Exists($tmp)) { [IO.File]::Delete($tmp) }
    }
}

function Get-VerifiedUpdate([version]$current, $cache, [string]$source = 'auto') {
    $script:privateRepo = $false
    if ($source -cnotin @('auto','github','gitee')) { throw 'Unknown update source' }
    if ($source -cne 'gitee') {
        try {
            $release = Get-StableRelease
            if (!$release.tag_name -or $release.draft -or $release.prerelease) {
                throw 'Missing public stable release'
            }
            $item = Select-Update $release $current
        } catch {
            # A captive portal or API error must not be reported as up to date.
            if ($source -ceq 'github') { throw }
            $source = 'gitee'
        }
    }
    if ($source -ceq 'gitee') {
        $item = Get-MirrorItem (Read-MirrorRelease) $current
        if ($item) { Save-Update $item $cache }
        return $item
    }
    if (!$item) { return }
    try {
        Save-Update $item $cache
    } catch {
        if ($source -ceq 'github') { throw }
        # Keep the exact version, architecture and digest authenticated by GitHub.
        $tag = 'v' + $item.Version
        if ((Read-MirrorRelease).tag_name -cne $tag) { throw 'Mirror has not synchronized' }
        $item.Url = "$mirror/releases/download/$tag/" + $item.Name
        Save-Update $item $cache
    }
    return $item
}

function Assert-Machine($path) {
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($path))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw 'Missing DOS header' }
        $reader.BaseStream.Position = 60
        $reader.BaseStream.Position = $reader.ReadUInt32()
        $machine = if ($arch -eq 'arm64') { 0xaa64 } else { 0x8664 }
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne $machine) {
            throw 'Wrong Windows architecture'
        }
    } finally { $reader.Dispose() }
}

function Install-Archive($archive, $hash, $base, $version) {
    # Keep the verified file read-locked through extraction. Move old files on
    # the same volume so a locked DLL or write failure can be rolled back.
    # Windows PowerShell 5.1 loads these as two different assemblies.
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $stage = Join-Path $base ('.zplayer-' + [guid]::NewGuid().ToString('N'))
    $backup = Join-Path $stage 'previous'
    $undo = [Collections.Stack]::new()
    $keep = $false
    $unchanged = $null
    try {
        $stream = [IO.File]::OpenRead($archive)
        try {
            if ((Get-StreamDigest $stream) -ne $hash) { throw 'SHA-256 mismatch' }
            $stream.Position = 0
            $zip = [IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Read,$true)
            try {
                $root = Join-Path $stage 'zPlayer'
                [void][IO.Directory]::CreateDirectory($root)
                $expected = @('zPlayer.exe','libmpv-2.dll','source.zip','licenses.zip','README.md')
                if ($zip.Entries.Count -ne $expected.Count) { throw 'Unexpected package contents' }
                foreach ($name in $expected) {
                    $entry = $zip.GetEntry('zPlayer/' + $name)
                    if (!$entry -or !$entry.Length -or $entry.Length -gt 128MB) { throw "Invalid package member $name" }
                    # Compare the verified archive entry with the installed DLL
                    # before writing anything. Keep a shared read lock until commit.
                    $old = Join-Path $base $name
                    if ($name -eq 'libmpv-2.dll' -and [IO.File]::Exists($old)) {
                        if ([IO.File]::GetAttributes($old) -band [IO.FileAttributes]::ReparsePoint) { throw 'Linked decoder' }
                        $unchanged = [IO.File]::OpenRead($old)
                        if ($unchanged.Length -eq $entry.Length) {
                            $packed = $entry.Open()
                            try { $same = (Get-StreamDigest $packed) -eq (Get-StreamDigest $unchanged) }
                            finally { $packed.Dispose() }
                            if ($same) { continue }
                        }
                        $unchanged.Dispose()
                        $unchanged = $null
                    }
                    [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,(Join-Path $root $name))
                }
            } finally { $zip.Dispose() }
        } finally { $stream.Dispose() }
        $root = Join-Path $stage 'zPlayer'
        $root = [IO.Path]::GetFullPath($root)
        foreach ($file in @('zPlayer.exe','libmpv-2.dll')) {
            if ($unchanged -and $file -eq 'libmpv-2.dll') { Assert-Machine (Join-Path $base $file) }
            else { Assert-Machine (Join-Path $root $file) }
        }
        $exe = Join-Path $root 'zPlayer.exe'
        if ([Diagnostics.FileVersionInfo]::GetVersionInfo($exe).ProductVersion -ne $version) { throw 'Wrong executable version' }
        $files = @(Get-ChildItem -LiteralPath $root -Recurse -File -Force)
        if ($files.Count -lt 4) { throw 'Missing application files' }
        foreach ($file in $files) {
            $relative = $file.FullName.Substring($root.Length + 1)
            $dest = Join-Path $base $relative
            $saved = Join-Path $backup $relative
            $dir = [IO.Path]::GetDirectoryName($dest)
            for ($check = $dir; $check.Length -gt $base.Length; $check = [IO.Path]::GetDirectoryName($check)) {
                if ([IO.Directory]::Exists($check) -and ([IO.File]::GetAttributes($check) -band [IO.FileAttributes]::ReparsePoint)) {
                    throw 'Refusing to write through a directory link'
                }
            }
            [void][IO.Directory]::CreateDirectory($dir)
            if ([IO.File]::Exists($dest)) {
                # Rename may succeed even while an old executable is open.
                # Require exclusive access before modifying the installation.
                $probe = [IO.File]::Open($dest,[IO.FileMode]::Open,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
                $probe.Dispose()
                [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($saved))
                [IO.File]::Move($dest,$saved)
            }
            $undo.Push(@($dest,$saved))
            [IO.File]::Move($file.FullName,$dest)
        }
    } catch {
        while ($undo.Count) {
            $pair = $undo.Pop()
            try {
                [IO.File]::Delete($pair[0])
                if ([IO.File]::Exists($pair[1])) { [IO.File]::Move($pair[1],$pair[0]) }
            } catch { $keep = $true }
        }
        throw
    } finally {
        if ($unchanged) { $unchanged.Dispose() }
        if (!$keep -and [IO.Directory]::Exists($stage)) { Remove-Item -LiteralPath $stage -Force -Recurse -ErrorAction SilentlyContinue }
    }
}

# This path only runs if installation failed after the player was closed.
# Use system controls for text selection, keyboard navigation and DPI scaling.
function New-UpdateErrorWindow([string]$detail) {
    Add-Type -AssemblyName System.Windows.Forms
    [Windows.Forms.Application]::EnableVisualStyles()
    $form = [Windows.Forms.Form]::new()
    $form.Text = 'zPlayer'
    $form.StartPosition = 'CenterScreen'
    $form.Font = [Drawing.Font]::new('Segoe UI', 10)
    $form.AutoScaleDimensions = [Drawing.SizeF]::new(96,96)
    $form.AutoScaleMode = 'Dpi'
    $form.ClientSize = [Drawing.Size]::new(460,220)
    $form.MinimizeBox = $false
    $form.MaximizeBox = $false
    $form.FormBorderStyle = 'FixedDialog'
    $title = [Windows.Forms.Label]::new()
    $title.SetBounds(22,18,416,32)
    $title.Text = $env:ZP_ERROR
    $title.Font = [Drawing.Font]::new('Segoe UI', 14, [Drawing.FontStyle]::Bold)
    $message = [Windows.Forms.TextBox]::new()
    $message.Multiline = $true
    $message.ReadOnly = $true
    $message.BorderStyle = 'None'
    $message.ScrollBars = 'Vertical'
    $message.SetBounds(24,60,412,88)
    $message.Text = $detail
    $close = [Windows.Forms.Button]::new()
    $close.SetBounds(324,164,112,36)
    $close.Text = $env:ZP_CLOSE
    $close.DialogResult = 'Cancel'
    if (![Windows.Forms.SystemInformation]::HighContrast -and $env:ZP_BG) {
        $form.BackColor = [Drawing.ColorTranslator]::FromHtml($env:ZP_BG)
        $title.ForeColor = [Drawing.ColorTranslator]::FromHtml($env:ZP_FG)
        $message.BackColor = $form.BackColor
        $message.ForeColor = [Drawing.ColorTranslator]::FromHtml($env:ZP_MUTED)
        $close.FlatStyle = 'Flat'
        $close.FlatAppearance.BorderSize = 0
        $close.BackColor = [Drawing.ColorTranslator]::FromHtml($env:ZP_ACCENT)
        $close.ForeColor = [Drawing.ColorTranslator]::FromHtml($env:ZP_ON_ACCENT)
    }
    $form.Controls.AddRange(@($title,$message,$close))
    $form.AcceptButton = $close
    $form.CancelButton = $close
    $form.ActiveControl = $close
    return $form
}

function Invoke-ZPlayerUpdate {
    $profileDir = if ($env:ZP_PREVIEW -eq '1') { 'zPlayer-Dev' } else { 'zPlayer' }
    $cache = Join-Path $env:LOCALAPPDATA "$profileDir\updates"
    $script:privateRepo = $false
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    if ($env:ZP_MODE -eq 'fetch') {
        $source = if ($env:ZP_SOURCE) { $env:ZP_SOURCE } else { 'auto' }
        try {
            $item = Get-VerifiedUpdate $env:ZP_CURRENT $cache $source
        } catch {
            # The app treats this final line as a retryable failure.
            # Keep a non-zero exit for callers outside the progress protocol.
            if ($source -cne 'github' -and $env:ZP_PROGRESS -eq '1') {
                Write-UpdateProgress 'M'
                return
            }
            throw
        }
        if ($item) {
            [Console]::WriteLine($item.Version + ' ' + $item.Hash)
        }
        return
    }
    if ($env:ZP_MODE -ne 'install') { throw 'Invalid mode' }
    try {
        $parent = Get-Process -Id ([int]$env:ZP_PARENT) -ErrorAction SilentlyContinue
        if ($parent -and !$parent.WaitForExit(20000)) { throw 'The player is still open' }
        $archive = Join-Path $cache ($env:ZP_HASH + '.zip')
        Install-Archive $archive $env:ZP_HASH $env:ZP_HOME $env:ZP_VERSION
        # Only refresh an installation owned by this exact path.
        $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\zPlayer'
        if ((Get-ItemProperty -LiteralPath $key -ErrorAction SilentlyContinue).InstallLocation -eq $env:ZP_HOME) {
            Set-ItemProperty -LiteralPath $key -Name DisplayVersion -Value $env:ZP_VERSION -ErrorAction SilentlyContinue
        }
        Start-Process -FilePath (Join-Path $env:ZP_HOME 'zPlayer.exe') -WorkingDirectory $env:ZP_HOME
        Remove-Item -LiteralPath $archive -ErrorAction SilentlyContinue
    } catch {
        if ($env:ZP_TEST_INSTALL -eq '1') { throw }
        $failure = New-UpdateErrorWindow $_.Exception.Message
        try { [void]$failure.ShowDialog() } finally { $failure.Dispose() }
        throw
    }
}
