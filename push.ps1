# Pushes this repo with the GitHub login stored in Windows Credential Manager.
# The password is read by Git Credential Manager and is not printed.
param(
    [string]$RemoteUrl = "https://github.com/bojanstrkovski-21/kasa-td.git",
    [string]$Branch = "main",
    [string]$Message = "Update blagajna"
)

$ErrorActionPreference = "Stop"
$PSNativeCommandUseErrorActionPreference = $false
Set-Location -LiteralPath $PSScriptRoot

function Get-WindowsGitHubCredential {
    $payload = "protocol=https`nhost=github.com`n`n"
    $lines = $payload | & git credential fill
    $user = $null
    $secret = $null
    foreach ($line in @($lines)) {
        if ($line.StartsWith("username=")) { $user = $line.Substring(9) }
        elseif ($line.StartsWith("password=")) { $secret = $line.Substring(9) }
    }
    if ([string]::IsNullOrWhiteSpace($secret)) {
        throw "Windows Credential Manager has no password for git:https://github.com."
    }
    [pscustomobject]@{ User = $user; Secret = $secret }
}

function Invoke-GitHub {
    param(
        [string]$Method = "GET",
        [string]$Uri,
        [string]$Body,
        $Headers
    )
    try {
        $params = @{
            Method  = $Method
            Uri     = $Uri
            Headers = $Headers
        }
        if ($Body) {
            $params.Body = $Body
            $params.ContentType = "application/json"
        }
        return Invoke-RestMethod @params
    }
    catch {
        $code = $_.Exception.Response.StatusCode.value__
        if (-not $code) { $code = 0 }
        $errorRecord = [System.Management.Automation.ErrorRecord]::new(
            [System.Exception]::new("GitHub API returned HTTP $code for $Method $Uri"),
            "GitHubApi",
            [System.Management.Automation.ErrorCategory]::InvalidOperation,
            $Uri
        )
        throw $errorRecord
    }
}

git config --local credential.helper manager | Out-Null
$cred = Get-WindowsGitHubCredential
Write-Host "Using Windows credential for $($cred.User)."

$headers = @{
    Authorization          = "Bearer $($cred.Secret)"
    Accept                 = "application/vnd.github+json"
    "User-Agent"           = "kasa-td-push"
    "X-GitHub-Api-Version" = "2022-11-28"
}

$repoApi = "https://api.github.com/repos/bojanstrkovski-21/kasa-td"
try {
    Invoke-GitHub -Uri $repoApi -Headers $headers | Out-Null
    Write-Host "Repository is already on GitHub."
}
catch {
    if ($_.Exception.Message -like "*HTTP 404*") {
        Write-Host "Creating repository kasa-td."
        $body = @{
            name        = "kasa-td"
            private     = $true
            description = "Blagajna desktop app"
        } | ConvertTo-Json
        Invoke-GitHub -Method POST -Uri "https://api.github.com/user/repos" -Headers $headers -Body $body | Out-Null
    }
    elseif ($_.Exception.Message -like "*HTTP 401*") {
        throw "Windows Credential Manager rejected the GitHub login. Update the git:https://github.com entry, then run push.ps1 again."
    }
    else {
        throw
    }
}

$current = git remote get-url origin 2>$null
if ($LASTEXITCODE -ne 0 -or -not $current) {
    git remote add origin $RemoteUrl
    if ($LASTEXITCODE -ne 0) { throw "Could not add origin." }
}
elseif ($current -ne $RemoteUrl) {
    git remote set-url origin $RemoteUrl
    if ($LASTEXITCODE -ne 0) { throw "Could not set origin." }
}

git rev-parse --verify HEAD 2>$null | Out-Null
if ($LASTEXITCODE -ne 0) {
    git symbolic-ref HEAD "refs/heads/$Branch"
    if ($LASTEXITCODE -ne 0) { throw "Could not create branch $Branch." }
}

git add -A
$pending = git status --porcelain
if ($pending) {
    git commit -m $Message
    if ($LASTEXITCODE -ne 0) { throw "Commit failed." }
}
else {
    Write-Host "Nothing new to commit."
}

$env:GIT_TERMINAL_PROMPT = "0"
git push -u origin "HEAD:${Branch}"
if ($LASTEXITCODE -ne 0) { throw "Push failed. The Windows credential was not accepted." }
Write-Host "Pushed to $RemoteUrl ($Branch)."
