param(
    [Parameter(Mandatory = $true)][string]$Executable,
    [string]$OutputDirectory = '',
    [ValidateRange(15, 120)][int]$StartupTimeoutSeconds = 90
)

# Deterministic live desktop E2E smoke test for WordStrike (`wordstrike.exe`):
# launches the real binary with isolated APPDATA/LOCALAPPDATA + loopback --control channel,
# exercises create/type/format/table/save/reopen/PDF-export/dark-mode/Help-dialog/clean-exit.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$privateRoot = Join-Path ([IO.Path]::GetTempPath()) ('wordstrike-e2e-' + [Guid]::NewGuid().ToString('N'))
$roamingPath = Join-Path $privateRoot 'roaming'
$localPath = Join-Path $privateRoot 'local'
$null = New-Item -ItemType Directory -Path $roamingPath, $localPath

if ($OutputDirectory -ne '') {
    $null = New-Item -ItemType Directory -Force -Path $OutputDirectory
}

$appProcess = $null
$controlKey = $null
try {
    $listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $controlPort = $listener.LocalEndpoint.Port
    $listener.Stop()

    $keyPath = Join-Path $roamingPath "WordStrike\control-key.local-$controlPort"
    $startInfo = [Diagnostics.ProcessStartInfo]::new($executablePath)
    $startInfo.UseShellExecute = $false
    $startInfo.WorkingDirectory = $privateRoot
    $startInfo.Environment['APPDATA'] = $roamingPath
    $startInfo.Environment['LOCALAPPDATA'] = $localPath
    $startInfo.Environment['WORDCRAFT_NO_PREFS'] = '1'
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    $startInfo.Arguments = "--control $controlPort"

    $appProcess = [Diagnostics.Process]::Start($startInfo)
    $stdoutTask = $appProcess.StandardOutput.ReadToEndAsync()
    $stderrTask = $appProcess.StandardError.ReadToEndAsync()

    $deadline = [DateTime]::UtcNow.AddSeconds($StartupTimeoutSeconds)
    do {
        if ($appProcess.HasExited) {
            throw "WordStrike exited prematurely (code $($appProcess.ExitCode)): $($stderrTask.Result)"
        }
        if (Test-Path -LiteralPath $keyPath) {
            $controlKey = [IO.File]::ReadAllText($keyPath).Trim()
            if ($controlKey -match '^[0-9a-f]{64}$') { break }
        }
        Start-Sleep -Milliseconds 200
    } while ([DateTime]::UtcNow -lt $deadline)

    if (-not $controlKey -or $controlKey -notmatch '^[0-9a-f]{64}$') {
        throw 'WordStrike did not publish its isolated control channel key.'
    }

    function Invoke-Control([string]$Method, [hashtable]$Parameters = @{}) {
        $client = [Net.Sockets.TcpClient]::new()
        try {
            if (-not $client.ConnectAsync([Net.IPAddress]::Loopback, $controlPort).Wait(5000)) {
                throw "Connection timed out on $Method"
            }
            $stream = $client.GetStream()
            $stream.ReadTimeout = 20000
            $stream.WriteTimeout = 5000
            $writer = [IO.StreamWriter]::new($stream, [Text.UTF8Encoding]::new($false), 4096, $true)
            $reader = [IO.StreamReader]::new($stream, [Text.UTF8Encoding]::new($false), $false, 4096, $true)
            try {
                # Authenticate once per connection (`craft::automation::server` protocol).
                $authReq = @{ id = 1; method = 'auth'; params = @{ token = $controlKey } }
                $writer.WriteLine(($authReq | ConvertTo-Json -Compress -Depth 5))
                $writer.Flush()
                $authLine = $reader.ReadLine()
                if (-not $authLine) { throw "WordStrike closed connection during auth for $Method" }
                $authReply = $authLine | ConvertFrom-Json
                if (-not $authReply.ok) { throw "Control authentication failed: $($authReply.error)" }

                $request = @{ id = 2; method = $Method; params = $Parameters }
                $writer.WriteLine(($request | ConvertTo-Json -Compress -Depth 10))
                $writer.Flush()
                $line = $reader.ReadLine()
                if (-not $line) { throw "No reply for $Method" }
                $reply = $line | ConvertFrom-Json
                if (-not $reply.ok) {
                    throw "Command $Method failed: $($reply.error)"
                }
                return $reply.result
            } finally {
                $reader.Dispose()
                $writer.Dispose()
            }
        } finally { $client.Dispose() }
    }

    # 1. Create formatted document: Title, Heading 1, bold text, bullet, and table.
    $null = Invoke-Control 'text.insert' @{ text = 'WordStrike Live Smoke Test' }
    $null = Invoke-Control 'para.style' @{ style = 'Title' }
    $null = Invoke-Control 'text.newParagraph'
    $null = Invoke-Control 'text.insert' @{ text = 'Executive Summary' }
    $null = Invoke-Control 'para.style' @{ style = 'Heading1' }
    $null = Invoke-Control 'text.newParagraph'
    $null = Invoke-Control 'para.style' @{ style = 'Normal' }
    $null = Invoke-Control 'text.insert' @{ text = 'Verified live create, edit, save, reopen, and PDF export.' }
    $null = Invoke-Control 'select.text' @{ text = 'Verified live' }
    $null = Invoke-Control 'format.bold' @{ value = $true }
    $null = Invoke-Control 'caret.docEnd'
    $null = Invoke-Control 'text.newParagraph'
    $null = Invoke-Control 'insert.table' @{ rows = 2; cols = 2 }
    $null = Invoke-Control 'text.insert' @{ text = 'Status' }

    # 2. Save As .docx, verify clean state, reopen, and verify round-trip text.
    $savedDocx = Join-Path $privateRoot 'live-smoke.docx'
    $null = Invoke-Control 'file.saveAs' @{ path = $savedDocx }
    if (-not (Test-Path -LiteralPath $savedDocx)) { throw 'Saved .docx file was not created.' }

    $uiClean = Invoke-Control 'ui.inspect'
    if ($uiClean.dirty) { throw 'Document remained dirty after file.saveAs.' }

    $null = Invoke-Control 'file.close'
    Start-Sleep -Milliseconds 150
    $null = Invoke-Control 'file.open' @{ path = $savedDocx }
    Start-Sleep -Milliseconds 250
    $doc = Invoke-Control 'document.inspect' @{ text = $true }
    $allText = ($doc.blocks | ForEach-Object { if ($_.PSObject.Properties['text']) { $_.text } }) -join "`n"
    if ($allText -notmatch 'WordStrike Live Smoke Test' -or $allText -notmatch 'Verified live create') {
        throw "Round-trip reopen lost expected text. blocks=$($doc | ConvertTo-Json -Compress -Depth 6)"
    }

    # 3. Export valid PDF and check header + non-empty bytes.
    $exportedPdf = Join-Path $privateRoot 'live-smoke.pdf'
    $null = Invoke-Control 'file.exportPdf' @{ path = $exportedPdf }
    if (-not (Test-Path -LiteralPath $exportedPdf)) { throw 'Exported PDF was not created.' }
    $pdfBytes = [IO.File]::ReadAllBytes($exportedPdf)
    if ($pdfBytes.Length -lt 500) { throw "Exported PDF too small ($($pdfBytes.Length) bytes)." }
    $pdfHeader = [Text.Encoding]::ASCII.GetString($pdfBytes, 0, 5)
    if ($pdfHeader -ne '%PDF-') { throw "Invalid PDF header: $pdfHeader" }

    # 4. Exercise Help dialog, Dark theme, Light theme, and optional screenshot capture.
    $null = Invoke-Control 'ui.dialog' @{ name = 'help' }
    Start-Sleep -Milliseconds 150
    $uiHelp = Invoke-Control 'ui.inspect'
    $helpEntry = @($uiHelp.dialogs | Where-Object { $_.PSObject.Properties['key'] -and $_.key -eq 'help' }) | Select-Object -First 1
    if ($null -eq $helpEntry) { throw "Expected 'help' dialog to open, got: $($uiHelp.dialogs | ConvertTo-Json -Compress -Depth 5)" }
    $null = Invoke-Control 'ui.theme' @{ value = 'dark' }
    if ($OutputDirectory -ne '') {
        $null = Invoke-Control 'ui.screenshot' @{ path = (Join-Path $OutputDirectory 'live-smoke-dark-help.png') }
    }
    $null = Invoke-Control 'ui.theme' @{ value = 'light' }
    $null = Invoke-Control 'ui.dialog.cancel' @{ dialog = $helpEntry.id }
    Start-Sleep -Milliseconds 150

    # 5. Clean exit.
    $null = Invoke-Control 'app.quit'
    if (-not $appProcess.WaitForExit(15000) -or $appProcess.ExitCode -ne 0) {
        throw "WordStrike did not exit cleanly (exit code $($appProcess.ExitCode))."
    }

    Write-Output "PASS: Live WordStrike E2E smoke test succeeded (docx=$($savedDocx.Length)ch, pdf=$($pdfBytes.Length) bytes, Help dialog + Light/Dark themes + clean exit)."
} finally {
    if ($null -ne $appProcess -and -not $appProcess.HasExited) {
        $appProcess.Kill()
        $null = $appProcess.WaitForExit(5000)
    }
    if ($null -ne $appProcess) { $appProcess.Dispose() }
    if (Test-Path -LiteralPath $privateRoot) {
        Remove-Item -LiteralPath $privateRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
