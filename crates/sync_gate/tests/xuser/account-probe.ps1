# Run AS THE SECOND ACCOUNT by tests/xuser_second_account.rs (through as-account.ps1). One check
# per call; prints `label: value` lines on stdout, flushed one by one.
#   whoami                      who this process is
#   open  <pipe>                opens \\.\pipe\<pipe> read/write: connected | denied | notfound
#   dir   <folder>              lists <folder>, then writes a file in it: allowed | denied
#   cli   <pipe> <exe> status       runs `<exe> status` with SYNC_GATE_SOCKET=<pipe>
#   cli   <pipe> <exe> run <cmd..>  runs `<exe> run -- <cmd..>` (a `--` cannot cross powershell -File)
#   serve <pipe>                serves <pipe> (owner: this account, Everyone read/write), prints
#                               `ready`, waits 60 s for ONE client and says how many bytes it sent
param(
  [Parameter(Mandatory)][string]$Mode,
  [Parameter(ValueFromRemainingArguments)][string[]]$Rest = @()
)
$ErrorActionPreference = 'Stop'
function Say([string]$line) { [Console]::Out.WriteLine($line); [Console]::Out.Flush() }
$whoami = "$env:SystemRoot\System32\whoami.exe"
function Why($e) { $e.Exception.GetBaseException().GetType().Name }

switch ($Mode) {
  'whoami' {
    Say "user: $env:USERDOMAIN\$env:USERNAME"
    Say "token: $(& $whoami)"
    $groups = & $whoami /groups
    Say "integrity: $((($groups | Select-String 'Mandatory Label') -replace '\s+', ' ').Trim())"
    $admins = $groups | Select-String 'S-1-5-32-544'
    Say "administrators: $(if ($admins) { (($admins -replace '\s+', ' ').Trim()) } else { 'absent' })"
  }
  'open' {
    $c = New-Object System.IO.Pipes.NamedPipeClientStream('.', $Rest[0], [System.IO.Pipes.PipeDirection]::InOut)
    try { $c.Connect(3000); Say "open $($Rest[0]): connected" }
    catch {
      $w = Why $_
      $r = if ($w -eq 'UnauthorizedAccessException') { 'denied' } elseif ($w -eq 'TimeoutException') { 'notfound' } else { "error $w" }
      Say "open $($Rest[0]): $r"
    }
    finally { $c.Dispose() }
  }
  'dir' {
    $d = $Rest[0]
    try { Get-ChildItem -LiteralPath $d -Force -ErrorAction Stop | Out-Null; Say "list: allowed" }
    catch { Say "list: denied ($(Why $_))" }
    try { [System.IO.File]::WriteAllText((Join-Path $d 'x42-from-second-account'), 'x'); Say "write: allowed" }
    catch { Say "write: denied ($(Why $_))" }
  }
  'cli' {
    $env:SYNC_GATE_SOCKET = $Rest[0]
    $env:SYNC_GATE_FORCE_HEAVY = '1'
    $exe = $Rest[1]
    $args2 = @($Rest | Select-Object -Skip 2)
    if ($args2[0] -eq 'run') { $args2 = @('run', '--') + @($args2 | Select-Object -Skip 1) }
    $ErrorActionPreference = 'Continue'
    & $exe @args2 2>&1 | ForEach-Object { Say "out: $_" }
    Say "exit: $LASTEXITCODE"
  }
  'serve' {
    $sec = New-Object System.IO.Pipes.PipeSecurity
    $me = [System.Security.Principal.WindowsIdentity]::GetCurrent().User
    $everyone = New-Object System.Security.Principal.SecurityIdentifier('S-1-1-0')
    $sec.AddAccessRule((New-Object System.IO.Pipes.PipeAccessRule($me, 'FullControl', 'Allow')))
    $sec.AddAccessRule((New-Object System.IO.Pipes.PipeAccessRule($everyone, 'ReadWrite', 'Allow')))
    $p = New-Object System.IO.Pipes.NamedPipeServerStream($Rest[0], 'InOut', 1, 'Byte', 'Asynchronous', 0, 0, $sec)
    Say 'ready'
    if (-not $p.WaitForConnectionAsync().Wait(60000)) { Say 'serve: no client'; $p.Dispose(); exit 2 }
    $buf = New-Object byte[] 4096
    $bytes = 0
    try { $t = $p.ReadAsync($buf, 0, 4096); if ($t.Wait(15000)) { $bytes = $t.Result } else { $bytes = 'none in 15 s' } }
    catch { $bytes = "0 ($(Why $_))" }
    Say "serve: client connected, bytes=$bytes"
    $p.Dispose()
  }
  default { Say "unknown mode $Mode"; exit 2 }
}
