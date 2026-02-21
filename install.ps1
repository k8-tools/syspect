# Script d'installation pour Windows PowerShell

$ErrorActionPreference = "Stop"

Write-Host "🔧 Installation de syspect..." -ForegroundColor Cyan

# Vérifier si Rust est installé
try {
    $rustVersion = rustc --version 2>$null
    Write-Host "✓ Rust version: $rustVersion" -ForegroundColor Green
} catch {
    Write-Host "⚠️  Rust n'est pas installé." -ForegroundColor Yellow
    Write-Host "   Téléchargez et installez Rust depuis: https://rustup.rs/" -ForegroundColor Yellow
    exit 1
}

# Vérifier si nous sommes dans le bon répertoire
if (-not (Test-Path "Cargo.toml")) {
    Write-Host "📦 Clonage du repository..." -ForegroundColor Yellow
    $tempDir = Join-Path $env:TEMP "syspect"
    if (Test-Path $tempDir) {
        Remove-Item -Recurse -Force $tempDir
    }
    git clone https://github.com/syspect/syspect.git $tempDir
    Set-Location $tempDir
}

# Compiler le projet
Write-Host "🔨 Compilation de syspect..." -ForegroundColor Cyan
cargo build --release

# Créer le répertoire d'installation
$installDir = Join-Path $env:LOCALAPPDATA "syspect\bin"
if (-not (Test-Path $installDir)) {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
}

# Copier le binaire
$sourcePath = Join-Path "target\release" "syspect.exe"
$destPath = Join-Path $installDir "syspect.exe"
Copy-Item -Path $sourcePath -Destination $destPath -Force

# Ajouter au PATH si nécessaire
$currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($currentPath -notlike "*$installDir*") {
    Write-Host "⚠️  Ajout de $installDir au PATH utilisateur..." -ForegroundColor Yellow
    [Environment]::SetEnvironmentVariable("Path", "$currentPath;$installDir", "User")
    Write-Host "   Redémarrez votre terminal pour que les changements prennent effet." -ForegroundColor Yellow
}

# Créer le répertoire de configuration
$configDir = Join-Path $env:APPDATA "syspect"
if (-not (Test-Path $configDir)) {
    New-Item -ItemType Directory -Path $configDir -Force | Out-Null
}

Write-Host "✅ syspect installé avec succès!" -ForegroundColor Green
Write-Host "📍 Emplacement: $destPath" -ForegroundColor Cyan
Write-Host "🚀 Utilisation: syspect --help" -ForegroundColor Cyan

# Vérifier l'installation
try {
    $version = & syspect --version 2>$null
    Write-Host "✓ syspect est disponible: $version" -ForegroundColor Green
} catch {
    Write-Host "⚠️  syspect n'est pas encore dans le PATH" -ForegroundColor Yellow
    Write-Host "   Redémarrez votre terminal ou exécutez:" -ForegroundColor Yellow
    Write-Host "   `$env:Path += `";$installDir`"" -ForegroundColor Green
}
