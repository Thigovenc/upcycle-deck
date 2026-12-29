# Signs the release APK, so that phones accept it and its updates.
#
#   cd android; ./gradlew assembleRelease
#   powershell -ExecutionPolicy Bypass -File tools/sign-apk.ps1
#
# The first time, it creates the key. Keep the key file and its password: without both,
# a new version can't be installed over the old one. Neither may go into the repository.
param(
    [string]$Key = "$HOME\upcycle-deck.jks",
    [string]$Out = "$PSScriptRoot\..\android\app\build\outputs\apk\release\upcycle-deck.apk"
)
$ErrorActionPreference = 'Stop'

$apk = "$PSScriptRoot\..\android\app\build\outputs\apk\release\app-release-unsigned.apk"
if (-not (Test-Path -LiteralPath $apk)) { throw 'Build the APK first: ./gradlew assembleRelease, in android/' }

if (-not $env:JAVA_HOME) { $env:JAVA_HOME = "$env:ProgramFiles\Android\Android Studio\jbr" }
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "$env:LOCALAPPDATA\Android\Sdk" }
$tools = Get-ChildItem "$sdk\build-tools" -Directory | Sort-Object { [version]$_.Name } | Select-Object -Last 1
$apksigner = Join-Path $tools.FullName 'apksigner.bat'

if (-not (Test-Path -LiteralPath $Key)) {
    Write-Host "Creating the key in $Key. Choose a password and keep it safe."
    & "$env:JAVA_HOME\bin\keytool.exe" -genkeypair -keystore $Key -alias upcycle-deck -keyalg RSA -keysize 4096 -validity 10000 -dname 'CN=Upcycle Deck'
    if ($LASTEXITCODE -ne 0) { throw 'The key was not created.' }
}

& $apksigner sign --ks $Key --ks-key-alias upcycle-deck --out $Out $apk
if ($LASTEXITCODE -ne 0) { throw 'The APK was not signed.' }
& $apksigner verify $Out
if ($LASTEXITCODE -ne 0) { throw 'The signature is not valid.' }
Write-Host "Signed: $((Resolve-Path -LiteralPath $Out).Path)"
