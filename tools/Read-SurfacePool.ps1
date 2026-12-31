# Optional diagnostic. Only count allocations emitted by the decoder.
param([Parameter(Mandatory)][string]$LogPath)
$ErrorActionPreference = 'Stop'
$count = 0
$largest = $null
foreach ($line in [IO.File]::ReadLines($LogPath)) {
    if ($line -cmatch '^\[\s*\d+\.\d+\]\[v\]\[vd(?:/[^]]+)?\] Allocated a fixed pool of ([1-9]\d{0,5}) hw surfaces\.$') {
        $size = [int]$Matches[1]
        if ($size -gt $largest) { $largest = $size }
        $count++
    }
}
# A missing message can also mean an old decoder, or a dynamic pool.
[pscustomobject]@{FixedPoolEvents=$count; LargestFixedPool=$largest}
