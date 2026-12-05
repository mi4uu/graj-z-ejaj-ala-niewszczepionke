# Graj z AI: installer for Windows.
#   irm https://raw.githubusercontent.com/mi4uu/graj-z-ejaj-ala-niewszczepionke/main/install.ps1 | iex
$ErrorActionPreference = "Stop"
$repo = "mi4uu/graj-z-ejaj-ala-niewszczepionke"
$tmp = Join-Path $env:TEMP "graj-mcp-setup.exe"
Write-Host "Pobieram / downloading graj-mcp ..."
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Invoke-WebRequest -UseBasicParsing -Uri "https://github.com/$repo/releases/latest/download/graj-mcp-windows-x64.exe" -OutFile $tmp
& $tmp install
Remove-Item $tmp -ErrorAction SilentlyContinue
