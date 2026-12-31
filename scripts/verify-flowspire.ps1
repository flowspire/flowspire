param(
    [ValidateSet('doctor', 'launch')]
    [string]$Action = 'launch',
    [string]$Profile,
    [switch]$NoBuild
)

$ErrorActionPreference = 'Stop'
$repository = Split-Path $PSScriptRoot -Parent
$fixture = Join-Path $PSScriptRoot 'fixtures/catalog.json'
$markerName = '.flowspire-verification-profile'

Push-Location $repository
try {
    $catalog = Get-Content -Raw $fixture | ConvertFrom-Json
    if (-not $catalog.extensions -or $catalog.extensions.Count -lt 2) {
        throw 'The verification catalog must contain at least two entries.'
    }
    $metadataText = & cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed.' }
    $metadata = $metadataText | ConvertFrom-Json
    $binaryName = if ($IsWindows -or $env:OS -eq 'Windows_NT') { 'flowspire.exe' } else { 'flowspire' }
    $binary = Join-Path (Join-Path $metadata.target_directory 'debug') $binaryName

    if ($Profile) {
        $Profile = [IO.Path]::GetFullPath($Profile)
        if (-not (Test-Path -LiteralPath (Join-Path $Profile $markerName) -PathType Leaf)) {
            throw 'The supplied profile is not a Flowspire verification profile.'
        }
    }
    if ($Action -eq 'doctor') {
        Write-Output "Catalog fixture: $fixture"
        Write-Output "Binary: $binary"
        Write-Output "Binary built: $(Test-Path -LiteralPath $binary -PathType Leaf)"
        Write-Output 'Ready to launch. Native window support is checked at launch.'
        return
    }
    if (-not $NoBuild) {
        & cargo build -p flowspire
        if ($LASTEXITCODE -ne 0) { throw 'Flowspire build failed.' }
    }
    if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
        throw "Binary not found at $binary. Build it first."
    }
    if (-not $Profile) {
        $Profile = Join-Path ([IO.Path]::GetTempPath()) ("flowspire-verify-" + [guid]::NewGuid().ToString('N'))
        [IO.Directory]::CreateDirectory($Profile) | Out-Null
        [IO.File]::WriteAllText((Join-Path $Profile $markerName), 'Flowspire verification profile')
    }
    $data = Join-Path $Profile 'data'
    [IO.Directory]::CreateDirectory($data) | Out-Null
    $start = [Diagnostics.ProcessStartInfo]::new($binary)
    $start.UseShellExecute = $false
    $start.WorkingDirectory = $repository
    $start.EnvironmentVariables['APPDATA'] = $data
    $start.EnvironmentVariables['XDG_CONFIG_HOME'] = $data
    $start.EnvironmentVariables['XDG_DATA_HOME'] = $data
    $start.EnvironmentVariables['FLOWSPIRE_CATALOG_FIXTURE'] = $fixture
    Write-Output "Verification profile: $Profile"
    Write-Output 'Close Flowspire when the manual walkthrough is complete.'
    $process = [Diagnostics.Process]::Start($start)
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw "Flowspire exited with code $($process.ExitCode)." }
    Write-Output "Profile retained for relaunch and inspection: $Profile"
} finally {
    Pop-Location
}
