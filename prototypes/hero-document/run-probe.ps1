param(
    [Parameter(Mandatory=$true)][string]$Typst,
    [Parameter(Mandatory=$true)][string]$WebViewSdk,
    [Parameter(Mandatory=$true)][string]$Python,
    [Parameter(Mandatory=$true)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
$prototype = $PSScriptRoot
$repo = (Resolve-Path -LiteralPath (Join-Path $prototype '../..')).Path
$output = [IO.Path]::GetFullPath($OutputDirectory)
$pins = Get-Content -LiteralPath (Join-Path $prototype 'tools.json') -Raw | ConvertFrom-Json
if ((Get-FileHash -LiteralPath $Typst -Algorithm SHA256).Hash.ToLowerInvariant() -ne $pins.typst.sha256) { throw 'Typst binary differs from the reviewed 0.15.1 pin.' }
$core = Join-Path $WebViewSdk 'lib/net462/Microsoft.Web.WebView2.Core.dll'
$forms = Join-Path $WebViewSdk 'lib/net462/Microsoft.Web.WebView2.WinForms.dll'
$loader = Join-Path $WebViewSdk 'runtimes/win-x64/native/WebView2Loader.dll'
foreach($pair in @(@($core,$pins.webview.core_sha256),@($forms,$pins.webview.forms_sha256),@($loader,$pins.webview.loader_sha256))) {
    if ((Get-FileHash -LiteralPath $pair[0] -Algorithm SHA256).Hash.ToLowerInvariant() -ne $pair[1]) { throw 'WebView2 SDK differs from the reviewed pin.' }
}
New-Item -ItemType Directory -Path $output -Force | Out-Null
$helper = Join-Path $output 'webview-helper'
New-Item -ItemType Directory -Path $helper -Force | Out-Null
Copy-Item -LiteralPath $core,$forms,$loader -Destination $helper
& node (Join-Path $prototype 'check-input.mjs') --input-only
if ($LASTEXITCODE -ne 0) { throw 'Input check failed.' }
$fixture = Join-Path $prototype 'fixture.json'
& node (Join-Path $prototype 'render-html.mjs') $fixture (Join-Path $output 'webview.html')
if ($LASTEXITCODE -ne 0) { throw 'HTML generation failed.' }
$exe = Join-Path $helper 'WebViewProbe.exe'
$rsp = Join-Path $helper 'compile.rsp'
@(
    '/nologo','/target:exe','/platform:x64','/codepage:65001',
    "/out:`"$exe`"",'/reference:System.Windows.Forms.dll','/reference:System.Drawing.dll',
    "/reference:`"$(Join-Path $helper 'Microsoft.Web.WebView2.Core.dll')`"",
    "/reference:`"$(Join-Path $helper 'Microsoft.Web.WebView2.WinForms.dll')`"",
    "`"$(Join-Path $prototype 'WebViewProbe.cs')`""
) | Set-Content -LiteralPath $rsp -Encoding utf8
& "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" "@$rsp"
if ($LASTEXITCODE -ne 0) { throw 'WebView helper compilation failed.' }
foreach($suffix in @('','-repeat')) {
    & $Typst compile --ignore-system-fonts --creation-timestamp 0 --root $prototype --font-path (Join-Path $prototype 'fonts') --input fixture=fixture.json (Join-Path $prototype 'template.typ') (Join-Path $output "typst$suffix.pdf")
    if ($LASTEXITCODE -ne 0) { throw 'Typst compilation failed.' }
    $arguments = @(
        "`"$(Join-Path $output 'webview.html')`"",
        "`"$(Join-Path $output "webview$suffix.pdf")`"",
        "`"$(Join-Path $output "webview-home$suffix")`""
    )
    $process = Start-Process -FilePath $exe -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw 'WebView2 PrintToPdf failed.' }
}
foreach($renderer in @('typst','webview')) {
    & $Python -X utf8 (Join-Path $prototype 'check-pdfs.py') $fixture (Join-Path $output "$renderer.pdf") (Join-Path $output "$renderer-repeat.pdf") (Join-Path $output "$renderer-report.json")
    if ($LASTEXITCODE -ne 0) { throw "$renderer artifact check failed." }
}
Push-Location $repo
try {
    & cargo run --locked -p heldenprogramm --example document_renderer_probe -- $Typst (Join-Path $output 'tauri.pdf') $exe
    if ($LASTEXITCODE -ne 0) { throw 'Desktop integration probe failed.' }
} finally { Pop-Location }
if ((Get-FileHash -LiteralPath (Join-Path $output 'tauri.pdf')).Hash -ne (Get-FileHash -LiteralPath (Join-Path $output 'typst.pdf')).Hash) { throw 'Desktop output differs from direct output.' }
& $Python -X utf8 (Join-Path $prototype 'check-pdfs.py') $fixture (Join-Path $output 'webview.pdf') (Join-Path $output 'tauri-webview.pdf') (Join-Path $output 'tauri-webview-report.json')
if ($LASTEXITCODE -ne 0) { throw 'Desktop WebView output differs from direct output.' }
Write-Output 'Technical checks passed. Render every PDF page and record visual review separately.'
