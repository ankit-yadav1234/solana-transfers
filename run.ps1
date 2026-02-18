$ErrorActionPreference = "Stop"

# 1. Check for API Token
if (-not $env:SUBSTREAMS_API_TOKEN) {
    Write-Host "❌ Error: SUBSTREAMS_API_TOKEN is missing!" -ForegroundColor Red
    Write-Host "   You need a free API key to run this." -ForegroundColor Yellow
    Write-Host "   1. Go to https://app.pinax.network"
    Write-Host "   2. Get your key (starts with 'server_')"
    Write-Host "   3. Run this command in PowerShell:" -ForegroundColor Cyan
    Write-Host "      `$env:SUBSTREAMS_API_TOKEN = 'server_replace_this_with_your_key'"
    exit 1
} else {
    Write-Host "✅ API Token found." -ForegroundColor Green
}

# 2. Check for SPKG file
$spkg = "solana-transfers-v0.1.0.spkg"
if (-not (Test-Path $spkg)) {
    # Check if built with underscores
    $spkg_alt = "solana_transfers-v0.1.0.spkg"
    if (Test-Path $spkg_alt) {
        $spkg = $spkg_alt
    } else {
        Write-Host "⚠️  SPKG file not found. Rebuilding..." -ForegroundColor Yellow
        cargo build --target wasm32-unknown-unknown --release
        substreams pack substreams.yaml
    }
}

# 3. Run Substreams
Write-Host "🚀 Running Substreams for blocks 385870151-385870156..." -ForegroundColor Cyan

# Use slightly different endpoint if Pinax fails
$endpoint = "solana.substreams.pinax.network:443"

try {
    substreams run -e $endpoint `
      substreams.yaml `
      map_transfers `
      --start-block 385870151 `
      --stop-block 385870157 `
      -o json
} catch {
    Write-Host "❌ Run failed. Common issues:" -ForegroundColor Red
    Write-Host "   - Invalid API Token? (Check if it starts with 'server_')"
    Write-Host "   - Connection blocked? (Try a different network)"
    Write-Host "   - See error details above."
}
