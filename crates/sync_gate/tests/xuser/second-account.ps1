# #42: run tests/xuser_second_account.rs with a real second local account, `sgtest2`. Build it
# unelevated (`cargo test -p sync_gate --test xuser_second_account --no-run`), then from an
# ADMINISTRATOR PowerShell:
#
#   & "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass `
#     -File crates\sync_gate\tests\xuser\second-account.ps1 -TestExe <xuser_second_account-*.exe> -Log <file>
#
# 1. Copies the test binary, sync_gate.exe and the two helper scripts into a NEW folder
#    %ProgramData%\sync_gate-x42-<guid> (administrators and SYSTEM only; `b\` also readable by the
#    account) and runs everything from there, never from the build tree.
# 2. Creates `sgtest2` (Users only, marked by its comment) with a random 32-character password that
#    is never shown, written only after the ACL of its NEW folder (owner only) is checked.
# 3. Runs the test, then ALWAYS: stops the account's processes (by SID) and waits for them, removes
#    its profile (by SID), and only then deletes the account; deletes the password file and the
#    folders. `CLEANUP:` says gone=True only for what it checked.
# The state (SID, folders) lives in the administrators-only folder, so `-CleanupOnly` can finish an
# interrupted run; it only ever deletes an account that carries the test's mark.
param(
  [string]$TestExe = '',
  [string]$Log = (Join-Path $env:TEMP 'sync_gate-x42.log'),
  [switch]$CleanupOnly
)
$ErrorActionPreference = 'Stop'
$Account = 'sgtest2'
$Mark = 'sync_gate-x42 test account (second-account.ps1)'
# New-LocalUser limits: Name <= 20, Description <= 48 characters.
if ($Account.Length -gt 20 -or $Mark.Length -gt 48) { throw 'account name or mark too long for New-LocalUser' }
$me = [Security.Principal.WindowsIdentity]::GetCurrent()
if (-not ([Security.Principal.WindowsPrincipal]$me).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
  throw 'run this from an administrator PowerShell'
}
$mySid = $me.User.Value
$BA = 'S-1-5-32-544'; $SY = 'S-1-5-18'
$guidRe = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'

function Invoke-Icacls {
  & "$env:SystemRoot\System32\icacls.exe" @args | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "icacls $($args -join ' ') failed ($LASTEXITCODE)" }
}

# True when $path is a real folder (no link), its DACL is protected and owner and every ACE are in $sids.
function Test-OnlyAcl([string]$path, [string[]]$sids) {
  $i = Get-Item -LiteralPath $path -Force
  if (-not $i.PSIsContainer -or ($i.Attributes -band [IO.FileAttributes]::ReparsePoint)) { return $false }
  $acl = Get-Acl -LiteralPath $path
  $sid = [Security.Principal.SecurityIdentifier]
  if (-not $acl.AreAccessRulesProtected) { return $false }
  if ($sids -notcontains $acl.GetOwner($sid).Value) { return $false }
  foreach ($r in $acl.GetAccessRules($true, $true, $sid)) { if ($sids -notcontains $r.IdentityReference.Value) { return $false } }
  $true
}

# Owner $owner and full control for $sids only, no inheritance, then checked.
function Protect-Dir([string]$path, [string]$owner, [string[]]$sids) {
  Invoke-Icacls $path /setowner "*$owner"
  $grants = @(foreach ($s in $sids) { "*${s}:(OI)(CI)F" })   # @(): one grant must not splat as chars
  Invoke-Icacls $path /inheritance:r /grant:r @grants
  if (-not (Test-OnlyAcl $path $sids)) { throw "ACL of $path is not what was set" }
}

function Get-MarkedAccount {
  $u = Get-LocalUser -Name $Account -ErrorAction SilentlyContinue
  if ($u -and $u.Description -ne $Mark) { throw "$Account exists and is not the test's account: not touching it" }
  $u
}

function Stop-AccountProcesses([string]$sid) {
  $deadline = (Get-Date).AddSeconds(60)
  do {
    # Each owner name is turned back into its SID and compared with $sid (GetOwnerSid per process
    # takes over a minute for a few hundred processes).
    # Fails closed: a process list that cannot be read, or an owner name that cannot be turned
    # into a SID, means "not confirmed gone". A process with no owner name at all is a protected
    # system one (an administrator cannot read its token), never the account's.
    try { $all = @(Get-Process -IncludeUserName -ErrorAction Stop) } catch { "cannot list processes: $_" | Write-Host; return $false }
    $map = @{}
    $left = @($all | Where-Object {
      $n = $_.UserName
      if (-not $n) { return $false }
      if (-not $map.ContainsKey($n)) {
        $map[$n] = try { ([Security.Principal.NTAccount]$n).Translate([Security.Principal.SecurityIdentifier]).Value } catch { $null }
      }
      $map[$n] -eq $sid
    })
    $left | Stop-Process -Force -ErrorAction SilentlyContinue
    if ($map.Values -contains $null) {
      "owner names without a SID: $(($map.Keys | Where-Object { $null -eq $map[$_] }) -join ', ')" | Write-Host
    } elseif ($left.Count -eq 0) { return $true }
    Start-Sleep -Seconds 2
  } while ((Get-Date) -lt $deadline)
  $false
}

# Cleans what $state names; returns $true only when everything is checked gone.
function Remove-TestState($state) {
  $sid = $state.sid
  $u = Get-MarkedAccount
  if ($u -and $sid -and $u.SID.Value -ne $sid) { throw "$Account has SID $($u.SID.Value), the state says $($sid): not touching it" }
  if ($u -and -not $sid) {
    $sid = $u.SID.Value
    if ($state.root) { Add-Content -LiteralPath (Join-Path $state.root 'state.txt') -Value "sid=$sid" -Encoding ascii }
  }
  $procs = $true; $prof = $true; $account = -not $u
  # Every process of the account goes first, by SID: also those the test started through
  # as-account.ps1 (children of the secondary logon service, not of the test, so the test's own
  # kill reaches only as-account.ps1). Without that confirmed, the profile and the account stay.
  if ($sid) { $procs = Stop-AccountProcesses $sid }
  if ($sid -and $procs) {
    foreach ($i in 1..15) {
      $p = Get-CimInstance Win32_UserProfile | Where-Object SID -eq $sid
      if (-not $p) { break }
      try { $p | Remove-CimInstance -ErrorAction Stop } catch { Start-Sleep -Seconds 2 }
    }
    $prof = -not (Get-CimInstance Win32_UserProfile | Where-Object SID -eq $sid)
  } elseif ($sid) {
    $prof = -not (Get-CimInstance Win32_UserProfile | Where-Object SID -eq $sid)   # left as it is, said as it is
  }
  if ($u -and $prof -and $procs) {
    Remove-LocalUser -SID $sid
    $account = -not (Get-LocalUser -SID $sid -ErrorAction SilentlyContinue)
  }
  $secret = $true
  if ($state.priv -and (Test-Path -LiteralPath $state.priv)) {
    Remove-Item -LiteralPath $state.priv -Recurse -Force -ErrorAction SilentlyContinue
    $secret = -not (Test-Path -LiteralPath $state.priv)
  }
  $done = $procs -and $prof -and $account -and $secret
  if ($done -and $state.root) { Remove-Item -LiteralPath $state.root -Recurse -Force -ErrorAction SilentlyContinue }
  $copy = -not ($state.root -and (Test-Path -LiteralPath $state.root))
  "CLEANUP: processes gone=$procs profile gone=$prof account gone=$account password folder gone=$secret copy gone=$copy"
  $done -and $copy
}

function Read-State([string]$root) {
  $s = @{ root = $root }
  foreach ($l in Get-Content -LiteralPath (Join-Path $root 'state.txt') -ErrorAction SilentlyContinue) {
    $k, $v = $l -split '=', 2
    if ($k -eq 'sid' -and $v -match '^S-1-5-21-[0-9-]+$') { $s.sid = $v }
    if ($k -eq 'priv' -and $v -match ('^' + [regex]::Escape((Join-Path $env:LOCALAPPDATA 'sync_gate-x42-')) + $guidRe + '$')) { $s.priv = $v }
  }
  $s
}

if ($CleanupOnly) {
  $ok = $true
  # Only folders this script made: named by a GUID, administrators and SYSTEM only.
  $roots = @(Get-ChildItem -LiteralPath $env:ProgramData -Directory -Filter 'sync_gate-x42-*' |
    Where-Object { $_.Name -match "^sync_gate-x42-$guidRe$" -and (Test-OnlyAcl $_.FullName @($BA, $SY)) })
  foreach ($r in $roots) { $res = Remove-TestState (Read-State $r.FullName); $res | Select-Object -SkipLast 1; $ok = $ok -and ($res | Select-Object -Last 1) }
  if (-not $roots) { $res = Remove-TestState @{}; $res | Select-Object -SkipLast 1; $ok = $res | Select-Object -Last 1 }
  if ($ok) { exit 0 } else { exit 1 }
}

if (Get-MarkedAccount) { throw "$Account exists (an interrupted run?): rerun with -CleanupOnly first" }
if (-not $TestExe -or -not (Test-Path -LiteralPath $TestExe -PathType Leaf)) { throw "-TestExe: the built xuser_second_account-*.exe" }
$src = $PSScriptRoot
$sgExe = Join-Path (Split-Path -Parent $TestExe) '..\..\..\..\sync_gate.exe'   # target\debug\build\sync_gate\<h>\out
if (-not (Test-Path -LiteralPath $sgExe -PathType Leaf)) { $sgExe = Join-Path (Split-Path -Parent $TestExe) '..\sync_gate.exe' }  # target\debug\deps
if (-not (Test-Path -LiteralPath $sgExe -PathType Leaf)) { throw "sync_gate.exe not found next to the test binary's target folder" }

$state = @{}
$code = 1
try {
  # Each folder is NEW (New-Item without -Force fails on an existing one) and goes into the state
  # only once created, so a cleanup never deletes a folder this run did not make.
  $root = Join-Path $env:ProgramData ('sync_gate-x42-' + [guid]::NewGuid())
  New-Item -ItemType Directory -Path $root | Out-Null
  $state.root = $root
  Protect-Dir $root $BA @($BA, $SY)
  $stateFile = Join-Path $root 'state.txt'
  Copy-Item -LiteralPath $TestExe -Destination (Join-Path $root 'xuser_second_account.exe')
  Copy-Item -LiteralPath (Join-Path $src 'as-account.ps1') -Destination $root
  $b = Join-Path $root 'b'
  New-Item -ItemType Directory -Path $b | Out-Null

  $priv = Join-Path $env:LOCALAPPDATA ('sync_gate-x42-' + [guid]::NewGuid())
  New-Item -ItemType Directory -Path $priv | Out-Null
  $state.priv = $priv
  Set-Content -LiteralPath $stateFile -Value "priv=$priv" -Encoding ascii
  Protect-Dir $priv $mySid @($mySid)
  $secretFile = Join-Path $state.priv 'secret'
  try {
    # Password: 32 characters from a CSPRNG, with every class Windows' complexity rule asks for.
    $set = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!#%+-=?@^_'.ToCharArray()
    $rng = [Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes = New-Object byte[] 32
    do {
      $rng.GetBytes($bytes)
      $chars = foreach ($x in $bytes) { $set[$x % $set.Length] }
      $s = -join $chars
    } until ($s -cmatch '[A-Z]' -and $s -cmatch '[a-z]' -and $s -match '[0-9]' -and $s -match '[^A-Za-z0-9]')
    $secure = New-Object Security.SecureString
    foreach ($c in $chars) { $secure.AppendChar($c) }
    [IO.File]::WriteAllText($secretFile, $s)
    $s = $null; $chars = $null

    New-LocalUser -Name $Account -Password $secure -AccountNeverExpires -PasswordNeverExpires `
      -UserMayNotChangePassword -Description $Mark | Out-Null
    $state.sid = (Get-LocalUser -Name $Account).SID.Value
    Add-Content -LiteralPath $stateFile -Value "sid=$($state.sid)" -Encoding ascii
    Add-LocalGroupMember -SID 'S-1-5-32-545' -Member $state.sid
    Invoke-Icacls $b /grant "*$($state.sid):(OI)(CI)RX"
    Copy-Item -LiteralPath (Join-Path $src 'account-probe.ps1') -Destination $b
    Copy-Item -LiteralPath $sgExe -Destination (Join-Path $b 'sync_gate.exe')
    "created $Account (Users only); running the copy in $($state.root)"

    $env:SYNC_GATE_TEST_SECOND_ACCOUNT = $Account
    $env:SYNC_GATE_TEST_SECOND_ACCOUNT_SECRET = $secretFile
    $env:SYNC_GATE_TEST_SECOND_ACCOUNT_DIR = $state.root
    $env:SYNC_GATE_TEST_SECOND_ACCOUNT_WORK = $state.priv
    Push-Location -LiteralPath $state.root
    $ErrorActionPreference = 'Continue'
    & (Join-Path $state.root 'xuser_second_account.exe') --ignored --exact second_account_cannot_reach_the_owners_daemon --nocapture --test-threads=1 2>&1 |
      ForEach-Object { "$_" } | Tee-Object -FilePath $Log
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    Pop-Location
  } finally {
    Remove-Item -LiteralPath $secretFile -Force -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath $secretFile) { "PASSWORD FILE STILL THERE: $secretFile" | Tee-Object -FilePath $Log -Append; $code = 1 }
  }
} finally {
  Remove-Item Env:SYNC_GATE_TEST_SECOND_ACCOUNT* -ErrorAction SilentlyContinue
  $clean = Remove-TestState $state
  $clean | Select-Object -SkipLast 1 | Tee-Object -FilePath $Log -Append
  if (-not ($clean | Select-Object -Last 1)) { $code = 1; "rerun with -CleanupOnly to finish" | Tee-Object -FilePath $Log -Append }
}
"test exit code: $code" | Tee-Object -FilePath $Log -Append
exit $code
