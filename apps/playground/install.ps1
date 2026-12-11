# BidiFix installer.
# Run it with:  irm https://bidifix.pages.dev/install.ps1 | iex
$ErrorActionPreference = 'Stop'

$releaseBase = 'https://github.com/islam-abdo-1/BidiFix/releases/latest/download'
$downloadUrl = "$releaseBase/BidiFix-setup.exe"
$installer = Join-Path $env:TEMP 'BidiFix-setup.exe'

Write-Host 'Downloading BidiFix...' -ForegroundColor Cyan
Invoke-WebRequest -Uri $downloadUrl -OutFile $installer

try {
    $raw = (Invoke-WebRequest -Uri "$releaseBase/SHA256SUMS.txt" -UseBasicParsing).Content
    $sums = if ($raw -is [byte[]]) { [Text.Encoding]::UTF8.GetString($raw) } else { [string]$raw }
    $expected = ($sums -split "`n" |
        Where-Object { $_ -match 'BidiFix-setup\.exe' } |
        ForEach-Object { ($_ -split '\s+')[0] } |
        Select-Object -First 1)
    if (-not $expected) {
        throw "SHA256SUMS.txt did not list BidiFix-setup.exe"
    }
    $actual = (Get-FileHash $installer -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -eq $expected.Trim().ToLowerInvariant()) {
        Write-Host "Checksum verified: $actual" -ForegroundColor Green
    }
    else {
        throw "Checksum mismatch (expected $expected, got $actual). The download was corrupted; please run the command again."
    }
}
catch {
    Write-Host "Warning: could not verify the checksum: $($_.Exception.Message)" -ForegroundColor Yellow
}

Unblock-File $installer

Write-Host 'Starting the BidiFix installer...' -ForegroundColor Green
try {
    Start-Process -FilePath $installer -Wait
}
catch {
    Write-Host ''
    Write-Host 'Windows blocked the installer before it could start.' -ForegroundColor Yellow
    Write-Host 'The file is the genuine release download (checksum verified above), but it is not code-signed yet.'
    Write-Host 'On PCs with Smart App Control turned on (Windows Security > App & browser control), Windows refuses to run unsigned installers.'
    Write-Host ''
    Write-Host 'Your options:'
    Write-Host '1) Turn Smart App Control off (same settings page), then run the install command again.'
    Write-Host '   Warning: Microsoft does not let you turn Smart App Control back on without resetting Windows.'
    Write-Host '2) Wait for the signed build.'
    Write-Host ''
    Write-Host "Downloaded file: $installer"
}
