$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$exe = Join-Path $root 'target\release\glassplay.exe'
if (-not (Test-Path $exe)) {
    throw "No se encontró el ejecutable: $exe. Compila primero con 'cargo build --release'."
}

$signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
    Sort-Object FullName -Descending |
    Select-Object -First 1 -ExpandProperty FullName

if (-not $signtool) {
    throw "No se encontró signtool.exe en Windows Kits."
}

$subject = 'CN=Frost_343, O=GlassPlay, C=US'
$legacySubject = 'CN=Frost_343, O=SpotifyGlass, C=US'
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue |
    Where-Object { ($_.Subject -eq $subject -or $_.Subject -eq $legacySubject) -and $_.NotAfter -gt (Get-Date).AddDays(30) } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    Write-Host "[1/3] Creando certificado local de firma de código ($subject)..." -ForegroundColor Cyan
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $subject `
        -CertStoreLocation 'Cert:\CurrentUser\My' `
        -KeyAlgorithm RSA `
        -KeyLength 2048 `
        -HashAlgorithm SHA256 `
        -NotAfter (Get-Date).AddYears(5)
} else {
    Write-Host "[1/3] Reutilizando certificado existente: $($cert.Thumbprint)" -ForegroundColor Cyan
}

# Export public cert (no private key) so user can optionally trust it on this PC
$certDir = Join-Path $root 'build'
New-Item -ItemType Directory -Force -Path $certDir | Out-Null
$cerPath = Join-Path $certDir 'Frost_343.cer'
Export-Certificate -Cert $cert -FilePath $cerPath -Force | Out-Null

# Stop running process briefly if locking the exe
$wasRunning = [bool](Get-Process -Name 'glassplay','spotify-glass' -ErrorAction SilentlyContinue)
if ($wasRunning) {
    Stop-Process -Name 'glassplay','spotify-glass' -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 350
}

Write-Host "[2/3] Firmando $exe con signtool (SHA-256)..." -ForegroundColor Cyan
& $signtool sign /sha1 $cert.Thumbprint /fd SHA256 /d "GlassPlay" /tr http://timestamp.digicert.com /td SHA256 $exe
if ($LASTEXITCODE -ne 0) {
    Write-Host "  (Sin conexión al servidor de timestamp; firmando sin /tr...)" -ForegroundColor Yellow
    & $signtool sign /sha1 $cert.Thumbprint /fd SHA256 /d "GlassPlay" $exe
    if ($LASTEXITCODE -ne 0) {
        throw "signtool sign falló (código $LASTEXITCODE)."
    }
}

Write-Host "[3/3] Verificando firma..." -ForegroundColor Cyan
$sig = Get-AuthenticodeSignature $exe
Write-Host "  Estado: $($sig.Status)" -ForegroundColor Green
Write-Host "  Firmante: $($sig.SignerCertificate.Subject)"
Write-Host "  Certificado público exportado: $cerPath"

if ($wasRunning) {
    Start-Process -FilePath $exe
}
