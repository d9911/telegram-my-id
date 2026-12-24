param(
    [ValidateSet('help','doctor','setup','dev','all','build','local','run','start','cli','check','test','lint','fmt','fmt-check')]
    [string]$Action = 'help',
    [string]$PythonExe = 'python'
)
$ErrorActionPreference = 'Stop'
& $PythonExe (Join-Path $PSScriptRoot 'project.py') $Action
exit $LASTEXITCODE
