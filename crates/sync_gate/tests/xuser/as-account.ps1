# Run by tests/xuser_second_account.rs as the OWNER: starts `powershell -File <Script> <Rest..>` as
# local account <Account> (CreateProcessWithLogonW, through .NET; no elevation needed), relays its
# stdout line by line as it comes, then its stderr, and exits with its exit code.
# The password is read from <SecretFile>; it is never printed or passed on a command line.
# EnvironmentVariables is never touched, so the child gets the environment of <Account>'s own
# profile (USERNAME included), not the owner's: the test checks that it did.
param(
  [Parameter(Mandatory)][string]$Account,
  [Parameter(Mandatory)][string]$SecretFile,
  [Parameter(Mandatory)][string]$Script,
  [Parameter(ValueFromRemainingArguments)][string[]]$Rest = @()
)
$ErrorActionPreference = 'Stop'
$pw = New-Object System.Security.SecureString
foreach ($c in [System.IO.File]::ReadAllText($SecretFile).Trim().ToCharArray()) { $pw.AppendChar($c) }
$pw.MakeReadOnly()
$quoted = @($Script) + $Rest | ForEach-Object { '"' + ($_ -replace '"', '\"') + '"' }
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
$psi.Arguments = "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File " + ($quoted -join ' ')
$psi.UserName = $Account
$psi.Domain = $env:COMPUTERNAME
$psi.Password = $pw
$psi.LoadUserProfile = $true
$psi.UseShellExecute = $false
$psi.CreateNoWindow = $true
$psi.WorkingDirectory = Split-Path -Parent $Script
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$p = [System.Diagnostics.Process]::Start($psi)
$err = $p.StandardError.ReadToEndAsync()
while ($null -ne ($line = $p.StandardOutput.ReadLine())) { [Console]::Out.WriteLine($line); [Console]::Out.Flush() }
$p.WaitForExit()
[Console]::Error.Write($err.Result)
exit $p.ExitCode
