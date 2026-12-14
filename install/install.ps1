param(
    [string]$Prefix = "$env:ProgramFiles\Certael",
    [string]$Version = "0.5.0-alpha.1",
    [string]$Registration,
    [string]$PublisherTrustStore,
    [string]$UpdateRoot,
    [string]$GameRoot,
    [string]$AgentUpdateRoot,
    [string]$AgentUpdatePqKey,
    [ValidatePattern('^[0-9a-fA-F]{64}$')]
    [string]$PublisherCertificateSha256
)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$') {
    throw 'The install version is invalid.'
}
$registrationValues = @($Registration, $PublisherTrustStore, $UpdateRoot, $GameRoot)
$provided = @($registrationValues | Where-Object { -not [string]::IsNullOrWhiteSpace($_) }).Count
if ($provided -ne 0 -and $provided -ne 4) {
    throw 'Registration, PublisherTrustStore, UpdateRoot, and GameRoot must be supplied together.'
}
foreach ($path in @($Registration, $PublisherTrustStore, $UpdateRoot) | Where-Object { $_ }) {
    $item = Get-Item -LiteralPath $path -Force
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "$path must be a regular, non-reparse-point file."
    }
}
if ($provided -eq 4 -and -not (Test-Path -LiteralPath $GameRoot -PathType Container)) {
    throw 'GameRoot must be an existing directory.'
}
$source = Split-Path -Parent $PSScriptRoot
    $agent = Join-Path $source 'certael-agent.exe'
    $launcher = Join-Path $source 'certael-agent-launcher.exe'
    if (-not (Test-Path -LiteralPath $agent -PathType Leaf)) {
        throw 'certael-agent.exe is missing from the extracted release directory.'
    }
    if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
        throw 'certael-agent-launcher.exe is missing from the extracted release directory.'
    }
    $versions = Join-Path $Prefix 'versions'
    $destination = Join-Path $versions $Version
    if (Test-Path -LiteralPath $destination) { throw "Certael Agent $Version is already installed." }
    New-Item -ItemType Directory -Force -Path $versions | Out-Null
    $temporary = Join-Path $versions ('.install.' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $temporary | Out-Null
    try {
        Copy-Item -LiteralPath $agent -Destination $temporary
        foreach ($name in @('certael_agent_probe.dll', 'certael_agent_probe.h',
                'compatibility-v1.json', 'LICENSE', 'README.md')) {
            $candidate = Join-Path $source $name
            if (Test-Path -LiteralPath $candidate -PathType Leaf) {
                Copy-Item -LiteralPath $candidate -Destination $temporary
            }
        }
        Copy-Item -LiteralPath $launcher -Destination $temporary
        if ($PublisherCertificateSha256) {
            foreach ($name in @('certael-agent.exe','certael-agent-launcher.exe','certael_agent_probe.dll')) {
                $signature = Get-AuthenticodeSignature -LiteralPath (Join-Path $temporary $name)
                if ($signature.Status -ne 'Valid') { throw "Signature verification failed for $name." }
                $hash = [System.Security.Cryptography.SHA256]::Create()
                try {
                    $digest = [BitConverter]::ToString($hash.ComputeHash($signature.SignerCertificate.RawData)).Replace('-','')
                    if ($digest -ne $PublisherCertificateSha256) { throw "Unexpected publisher for $name." }
                } finally { $hash.Dispose() }
            }
        }
        $stagedAgent = Join-Path $temporary 'certael-agent.exe'
        & $stagedAgent --help | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'Agent readiness check failed.' }
        & $stagedAgent update-status --install-root $Prefix --require-no-pending | Out-Null
        if ($LASTEXITCODE -ne 0) { throw 'Resolve the existing activation state before installing.' }
        $pin = Join-Path $Prefix 'agent-update-ml-dsa-65.pem'
        if ($AgentUpdatePqKey) {
            $key = Get-Item -LiteralPath $AgentUpdatePqKey -Force
            if ($key.PSIsContainer -or ($key.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
                $key.Length -gt 8192 -or (Test-Path -LiteralPath $pin)) {
                throw 'Expected a new regular Agent public key. Omit -AgentUpdatePqKey on upgrades.'
            }
            $stagedPin = Join-Path $temporary 'update-pin.pem'
            Copy-Item -LiteralPath $key.FullName -Destination $stagedPin
            & $stagedAgent check-update-pin $stagedPin
            if ($LASTEXITCODE -ne 0) { throw 'Invalid Agent update key.' }
        } elseif (Test-Path -LiteralPath $pin) {
            & $stagedAgent check-update-pin $pin
            if ($LASTEXITCODE -ne 0) { throw 'Invalid installed Agent update key.' }
        }
        if ($AgentUpdateRoot) {
            $publicRoot = Get-Item -LiteralPath $AgentUpdateRoot -Force
            if ($publicRoot.PSIsContainer -or ($publicRoot.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
                $publicRoot.Length -lt 1 -or $publicRoot.Length -gt 1MB) {
                throw 'Expected a regular Agent public root file up to 1 MiB.'
            }
            $anchor = Join-Path $Prefix 'agent-update-root.json'
            if (Test-Path -LiteralPath $anchor) {
                throw 'An Agent root already exists. Omit -AgentUpdateRoot on upgrades.'
            }
            $stagedRoot = Join-Path $temporary 'agent-update-root.json'
            Copy-Item -LiteralPath $publicRoot.FullName -Destination $stagedRoot
            [IO.File]::Move($stagedRoot, $anchor)
        }
        if ($AgentUpdatePqKey) { [IO.File]::Move($stagedPin, $pin) }
        Move-Item -LiteralPath $temporary -Destination $destination
    }
    finally { if (Test-Path -LiteralPath $temporary) { Remove-Item -Recurse -Force $temporary } }

    & (Join-Path $destination 'certael-agent.exe') register-installed-version `
        --install-root $Prefix --version $Version --installed-name certael-agent.exe --activate

    if ($LASTEXITCODE -ne 0) { throw 'Agent registration failed.' }
    Copy-Item -LiteralPath (Join-Path $destination 'certael-agent-launcher.exe') `
        -Destination (Join-Path $Prefix 'certael-agent.exe.new') -Force
    Move-Item -LiteralPath (Join-Path $Prefix 'certael-agent.exe.new') `
        -Destination (Join-Path $Prefix 'certael-agent.exe') -Force

    if ($provided -eq 4) {
        & (Join-Path $Prefix 'certael-agent.exe') register-game `
            --registration $Registration --publisher-trust-store $PublisherTrustStore `
            --update-root $UpdateRoot --game-root $GameRoot
        if ($LASTEXITCODE -ne 0) { throw 'Game registration failed.' }
    }
Write-Host "Installed Certael Agent $Version at $Prefix"
