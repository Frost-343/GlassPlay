$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

$sdk = Join-Path $env:LOCALAPPDATA 'Android\Sdk'
$bt = Join-Path $sdk 'build-tools\35.0.0'
$androidJar = Join-Path $sdk 'platforms\android-34\android.jar'
$aapt2 = Join-Path $bt 'aapt2.exe'
$d8 = Join-Path $bt 'd8.bat'
$zipalign = Join-Path $bt 'zipalign.exe'
$apksigner = Join-Path $bt 'apksigner.bat'

if (-not (Test-Path $androidJar)) { throw "android.jar no encontrado en $androidJar" }
if (-not (Test-Path $aapt2)) { throw "aapt2.exe no encontrado en $aapt2" }

# Clean previous build outputs (keep signing keystore)
$buildDir = Join-Path $root 'build'
$genDir = Join-Path $buildDir 'gen'
$clsDir = Join-Path $buildDir 'classes'
$dexDir = Join-Path $buildDir 'dex'
$distDir = Join-Path $root 'dist'
New-Item -ItemType Directory -Force -Path $buildDir, $genDir, $clsDir, $dexDir, $distDir | Out-Null
Remove-Item "$genDir\*","$clsDir\*","$dexDir\*" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "$buildDir\res.zip","$buildDir\unaligned.apk","$buildDir\aligned.apk" -Force -ErrorAction SilentlyContinue

Write-Host "[1/6] aapt2 compile..." -ForegroundColor Cyan
& $aapt2 compile --dir "$root\res" -o "$buildDir\res.zip"
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile fallo" }

Write-Host "[2/6] aapt2 link..." -ForegroundColor Cyan
& $aapt2 link -I $androidJar --manifest "$root\AndroidManifest.xml" --java $genDir -o "$buildDir\unaligned.apk" "$buildDir\res.zip" --auto-add-overlay
if ($LASTEXITCODE -ne 0) { throw "aapt2 link fallo" }

Write-Host "[3/6] javac (--release 11)..." -ForegroundColor Cyan
$javaFiles = @(
    Get-ChildItem "$root\src" -Recurse -Filter '*.java' | ForEach-Object { $_.FullName }
    Get-ChildItem $genDir -Recurse -Filter '*.java' | ForEach-Object { $_.FullName }
)
& javac --release 11 -encoding UTF-8 -classpath $androidJar -d $clsDir @javaFiles
if ($LASTEXITCODE -ne 0) { throw "javac fallo" }

Write-Host "[4/6] d8 dex..." -ForegroundColor Cyan
$classFiles = @(Get-ChildItem $clsDir -Recurse -Filter '*.class' | ForEach-Object { $_.FullName })
& $d8 --min-api 26 --lib $androidJar --output $dexDir @classFiles
if ($LASTEXITCODE -ne 0) { throw "d8 fallo" }

Write-Host "[5/6] Empaquetando classes.dex + zipalign..." -ForegroundColor Cyan
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open("$buildDir\unaligned.apk", [System.IO.Compression.ZipArchiveMode]::Update)
try {
    Get-ChildItem $dexDir -Filter '*.dex' | ForEach-Object {
        $existing = $zip.GetEntry($_.Name)
        if ($existing) { $existing.Delete() }
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $_.FullName, $_.Name, [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
    }
} finally {
    $zip.Dispose()
}

& $zipalign -f -p 4 "$buildDir\unaligned.apk" "$buildDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "zipalign fallo" }

Write-Host "[6/6] Firmando y verificando APK..." -ForegroundColor Cyan
$ks = Join-Path $buildDir 'frost343.jks'
$ksPassFile = Join-Path $buildDir 'keystore.pass'
$ksPass = $env:GLASSPLAY_KEYSTORE_PASS
if ([string]::IsNullOrWhiteSpace($ksPass) -and (Test-Path $ksPassFile)) {
    $ksPass = (Get-Content -Raw $ksPassFile).Trim()
}
if ([string]::IsNullOrWhiteSpace($ksPass)) {
    if (Test-Path $ks) {
        throw "Define GLASSPLAY_KEYSTORE_PASS o guarda la clave local en $ksPassFile (ignorado por Git)."
    }
    $ksPass = [Guid]::NewGuid().ToString('N')
    Set-Content -Path $ksPassFile -Value $ksPass -NoNewline
}
if (-not (Test-Path $ks)) {
    & keytool -genkeypair -keystore $ks -storepass $ksPass -keypass $ksPass -alias frost343 -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Frost_343, O=GlassPlay, C=US"
    if ($LASTEXITCODE -ne 0) { throw "keytool fallo" }
}

$outApk = Join-Path $distDir 'GlassPlay-v1.8.1.apk'
& $apksigner sign --ks $ks --ks-pass "pass:$ksPass" --key-pass "pass:$ksPass" --out $outApk "$buildDir\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "apksigner sign fallo" }

& $apksigner verify --verbose $outApk
if ($LASTEXITCODE -ne 0) { throw "apksigner verify fallo" }

$sizeKB = [math]::Round((Get-Item $outApk).Length / 1KB, 1)
Write-Host "`nOK! APK generado: $outApk ($sizeKB KB)" -ForegroundColor Green
