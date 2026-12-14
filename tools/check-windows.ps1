# From the repository root in an offline x64 developer PowerShell.
# No installers, job creation, profile changes, or sandbox activation.
$ErrorActionPreference = 'Stop'
if ([Environment]::OSVersion.Platform -ne 'Win32NT' -or
    [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'Windows x64 required'
}
function Invoke-VerifiedTool {
    param([string] $Tool, [string[]] $ToolArguments)
    & $Tool @ToolArguments
    if ($LASTEXITCODE -ne 0) { throw "$Tool failed with exit code $LASTEXITCODE" }
}
$target = 'x86_64-pc-windows-msvc'
Invoke-VerifiedTool 'rustc' @('-vV')
Invoke-VerifiedTool 'cargo' @('metadata','--format-version','1','--no-deps','--frozen')
Invoke-VerifiedTool 'cargo' @('fmt','--all','--','--check')
Invoke-VerifiedTool 'cargo' @('clippy','--workspace','--all-targets','--target',$target,'--frozen','--','-D','warnings')
Invoke-VerifiedTool 'cargo' @('test','--workspace','--all-targets','--target',$target,'--frozen')
Invoke-VerifiedTool 'cargo' @('build','--workspace','--release','--target',$target,'--frozen')
Invoke-VerifiedTool 'cargo' @('run','--example','system_probe','--release','--target',$target,'--frozen')
New-Item -ItemType Directory -Force -Path 'target/iv-lab' | Out-Null
foreach ($unit in @('profile','probe')) {
    Invoke-VerifiedTool 'cl.exe' @('/nologo','/std:c++20','/W4','/WX','/c',"/Fotarget/iv-lab/$unit.obj","experiments/windows/$unit.cpp")
}
