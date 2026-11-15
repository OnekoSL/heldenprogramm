param(
    [Parameter(Mandatory)]
    [ValidateSet('heldenprogramm', 'regelwerk')]
    [string]$Repository,
    [string]$RunnerRoot = 'J:\gh-runners'
)

$ErrorActionPreference = 'Stop'
$runnerDirectory = Join-Path $RunnerRoot $Repository
$toolsDirectory = Join-Path $RunnerRoot 'tools'
$cacheDirectory = Join-Path (Join-Path $RunnerRoot 'cache') $Repository
$python = Join-Path $toolsDirectory "python-$Repository\Scripts\python.exe"
$powershellDirectory = Join-Path $toolsDirectory 'powershell'

foreach ($required in @(
    (Join-Path $runnerDirectory 'run.cmd'),
    (Join-Path $powershellDirectory 'pwsh.exe'),
    $python
)) {
    if (-not (Test-Path -LiteralPath $required -PathType Leaf)) {
        throw "Runner-Voraussetzung fehlt: $required"
    }
}

# Keine lokalen Regelpakete oder Entwicklungsoptionen in CI-Jobs übernehmen.
Get-ChildItem Env: | Where-Object {
    $_.Name -like 'HELDENPROGRAMM_*' -or
    $_.Name -in @('CARGO_TARGET_DIR', 'PYTHONPATH', 'PYTHONHOME', 'NODE_OPTIONS', 'RUST_LOG')
} | ForEach-Object { Remove-Item -LiteralPath ('Env:' + $_.Name) }

$env:HELDENPROGRAMM_CI_CACHE_ROOT = $cacheDirectory
$env:HELDENPROGRAMM_PDF_PYTHON = $python
$env:AGENT_TOOLSDIRECTORY = Join-Path $toolsDirectory "$Repository-toolcache"
$env:PNPM_CONFIG_STORE_DIR = Join-Path $cacheDirectory 'pnpm-store'
$env:Path = @(
    $powershellDirectory
    (Join-Path $env:USERPROFILE '.cargo\bin')
    'C:\Program Files\Git\cmd'
    'C:\Program Files\nodejs'
    $env:Path
) -join ';'

New-Item -ItemType Directory -Path $cacheDirectory,$env:AGENT_TOOLSDIRECTORY -Force | Out-Null
Set-Location -LiteralPath $runnerDirectory
& .\run.cmd *>> (Join-Path $runnerDirectory 'listener.log')
exit $LASTEXITCODE
