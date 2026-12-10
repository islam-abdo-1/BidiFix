# BidiFix installer.
# Run it with:  irm https://bidifix.pages.dev/install.ps1 | iex
$ErrorActionPreference = 'Stop'

$downloadUrl = 'https://github.com/islam-abdo-1/BidiFix/releases/latest/download/BidiFix-setup.exe'
$installer = Join-Path $env:TEMP 'BidiFix-setup.exe'

Write-Host 'Downloading BidiFix...' -ForegroundColor Cyan
Invoke-WebRequest -Uri $downloadUrl -OutFile $installer

Write-Host 'Starting the BidiFix installer...' -ForegroundColor Green
Start-Process -FilePath $installer -Wait
