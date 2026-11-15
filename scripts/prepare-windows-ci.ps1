param(
    [string[]]$WorkspaceRoot = @((Split-Path -Parent $PSScriptRoot))
)

$ErrorActionPreference = 'Stop'

if (-not $IsWindows) {
    throw 'Die lokale CI-Vorbereitung benötigt PowerShell 7 unter Windows.'
}
if ([string]::IsNullOrWhiteSpace($env:HELDENPROGRAMM_CI_CACHE_ROOT)) {
    throw 'HELDENPROGRAMM_CI_CACHE_ROOT fehlt in der Runner-Umgebung.'
}
if ([string]::IsNullOrWhiteSpace($env:HELDENPROGRAMM_PDF_PYTHON) -or
    -not (Test-Path -LiteralPath $env:HELDENPROGRAMM_PDF_PYTHON -PathType Leaf)) {
    throw 'HELDENPROGRAMM_PDF_PYTHON muss auf das Python der PDF-Abnahme zeigen.'
}
if ([string]::IsNullOrWhiteSpace($env:GITHUB_PATH)) {
    throw 'Die Vorbereitung muss in einem GitHub-Actions-Job laufen.'
}
if (-not [string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
    throw 'CARGO_TARGET_DIR darf die geprüften target-Pfade nicht überschreiben.'
}

& $env:HELDENPROGRAMM_PDF_PYTHON -c 'import sys; assert sys.version_info[:2] == (3, 12), sys.version; print(sys.version)'
if ($LASTEXITCODE -ne 0) {
    throw 'Für die PDF-Abnahme wird Python 3.12 benötigt.'
}
Split-Path -Parent $env:HELDENPROGRAMM_PDF_PYTHON |
    Out-File -LiteralPath $env:GITHUB_PATH -Encoding utf8 -Append

$cacheRoot = [IO.Path]::GetFullPath($env:HELDENPROGRAMM_CI_CACHE_ROOT)
foreach ($workspace in $WorkspaceRoot) {
    $root = (Resolve-Path -LiteralPath $workspace).Path
    if ($cacheRoot.Equals($root, [StringComparison]::OrdinalIgnoreCase) -or
        $cacheRoot.StartsWith($root.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Der Build-Cache muss außerhalb des Checkouts liegen.'
    }
    $target = Join-Path $root 'target'
    $cache = Join-Path $cacheRoot ((Split-Path -Leaf $root) + '-target')
    New-Item -ItemType Directory -Path $cache -Force | Out-Null

    if (Test-Path -LiteralPath $target) {
        $existing = Get-Item -LiteralPath $target
        if ($existing.LinkType -ne 'Junction' -or
            [IO.Path]::GetFullPath($existing.Target).TrimEnd('\') -ne $cache.TrimEnd('\')) {
            throw "Unerwartetes target-Verzeichnis: $target"
        }
    } else {
        New-Item -ItemType Junction -Path $target -Target $cache | Out-Null
    }
    Write-Output "Persistenter Rust-Build-Cache: $target -> $cache"
}
