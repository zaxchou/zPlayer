# Compare the renderer selected by mpv with the requested DXGI adapter.
param([Parameter(Mandatory)][string]$LogPath, [Parameter(Mandatory)][string]$Expected)
$ErrorActionPreference = 'Stop'
$names = @(foreach ($line in [IO.File]::ReadLines($LogPath)) {
    if ($line -match '^\[[^\]]+\]\[v\]\[vo/gpu/d3d11\] Device Name: (.+)$') {
        $Matches[1].Trim()
    }
})
if (!$names.Count -or @($names | Where-Object { $_ -ne $Expected }).Count) {
    throw 'D3D11 adapter missing, changed or different from the requested device'
}
$names[0]
