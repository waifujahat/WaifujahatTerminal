<# 
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Inline PowerShell bridge
 * Purpose : Session-local authoritative PSReadLine input snapshots and explicit acceptance.
#>
$global:WInlinePipe = $env:WAIFUJAHAT_INLINE_PIPE
$global:WInlineToken = $env:WAIFUJAHAT_INLINE_TOKEN
Remove-Item Env:WAIFUJAHAT_INLINE_PIPE,Env:WAIFUJAHAT_INLINE_TOKEN -ErrorAction SilentlyContinue
$global:WInlineRevision = 0
$global:WInlinePromptCount = 0
$global:WInlineRoots=@('arp','aws','az','bazel','black','bun','cargo','certutil','choco','cl','clang','clang++','clang-cl','clang-format','clang-tidy','clangd','clear-host','cmake','code','code-insiders','compare-object','csc','ctest','curl.exe','deno','docker','dotnet','driverquery','dumpbin','eslint','fc.exe','find-module','findstr','foreach-object','format-list','format-table','fsutil','g++','gcc','gcloud','gdb','get-alias','get-authenticodesignature','get-childitem','get-ciminstance','get-command','get-computerinfo','get-content','get-culture','get-date','get-disk','get-dnsclientserveraddress','get-eventlog','get-executionpolicy','get-filehash','get-help','get-history','get-host','get-installedmodule','get-item','get-itemproperty','get-itempropertyvalue','get-localgroup','get-localuser','get-location','get-member','get-module','get-netadapter','get-netipaddress','get-netipconfiguration','get-netroute','get-nettcpconnection','get-netudpendpoint','get-package','get-packageprovider','get-partition','get-process','get-psdrive','get-psreadlinekeyhandler','get-psreadlineoption','get-random','get-scheduledtask','get-service','get-timezone','get-uiculture','get-variable','get-volume','get-winevent','getmac','gh','git','go','gradle','group-object','helm','hostname','hx','ipconfig','java','javac','join-path','kubectl','lib','link','lld','lld-link','lldb','llvm-ar','llvm-cov','llvm-nm','llvm-objdump','llvm-profdata','llvm-readobj','lua','luac','make','measure-object','meson','mongosh','msbuild','mvn','mypy','mysql','mysqldump','netstat','ninja','nmake','node','npm','npx','nslookup','nvidia-smi','nvim','openssl','out-string','pathping','pg_dump','pg_isready','ping','pip','pnpm','podman','poetry','pop-location','powercfg','prettier','psql','push-location','py','pytest','python','rc','redis-cli','resolve-dnsname','resolve-path','robocopy','route','ruff','rust-analyzer','rustc','rustfmt','rustup','sc.exe','schtasks','scoop','select-object','select-string','set-location','sort-object','split-path','sqlcmd','sqlite3','ssh','systeminfo','tasklist','terraform','test-connection','test-netconnection','test-path','tracert','tsc','uv','vim','where-object','where.exe','whoami','winget','wsl','xcopy','xmake','yarn','zed','zig')
$global:WInlineProjectRoots=@('gmake','mingw32-make','just')
$global:WInlineDiscoveryRoots=@('cargo-nextest','cargo-audit','cargo-deny','cargo-expand','cargo-outdated','cargo-watch','cargo-binstall','cargo-dist','cargo-machete','cargo-llvm-cov','rust-script','vcpkg','conan','ccache','sccache','cmake-gui','cmake-format','clang-repl','dotnet-ef','dotnet-format','dotnet-script','nuget','csharpier','ilspycmd','just','rg','fd','bat','delta','jq','yq','fzf','watchexec','hyperfine','protoc','buf','uvx')
$global:WInlineCmdletRoots=@('Get-Job','Get-PSSession','Get-PSSnapin','Get-PSProvider','Get-PSCallStack','Get-PSBreakpoint','Get-PSHostProcessInfo','Get-TraceSource','Get-TypeData','Get-FormatData','Get-EventSubscriber','Get-Event','Get-Acl','Get-HotFix','Get-Counter','Get-WmiObject','Get-Certificate','Get-PfxCertificate','Get-WSManInstance','Get-NetFirewallProfile','Get-NetFirewallRule','Get-NetTCPSetting','Get-NetOffloadGlobalSetting','Get-NetAdapterAdvancedProperty','Get-PnpDevice','Get-PnpDeviceProperty','Get-PhysicalDisk','Get-StoragePool','Get-StorageReliabilityCounter','Get-SmbConnection','Get-SmbShare','Get-BitsTransfer','Get-WindowsOptionalFeature','Get-WindowsCapability','Get-WindowsPackage','Get-PSRepository','Get-Runspace')
$global:WInlineCmdletReady=$false
$global:WInlineRootTypos=@('cmaek','cmkae','crago','dokcer','doker','dotent','gti','kubect','kubetcl','nmp','pnmp','pyhton','pythno','rustpu','wngiet')
function global:WInlineBuffer {
    [string]$line='';[int]$cursor=0;[int]$start=-1;[int]$length=0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line,[ref]$cursor)
    [Microsoft.PowerShell.PSConsoleReadLine]::GetSelectionState([ref]$start,[ref]$length)
    [pscustomobject]@{line=$line;cursor=$cursor;selection=($start -ge 0 -and $length -gt 0)}
}
function global:WInlineQuery([string]$operation,$state) {
    if ($state.line.Length -gt 256 -or $state.line -match '[^\x20-\x7E\n]') {return 'N'}
    if ($state.selection -or $state.cursor -ne $state.line.Length) {return 'N'}
    if ($state.line -match '[^a-zA-Z0-9 _./?+`\n-]' -and $state.line -cnotmatch '^(?:npm (?:run|run-script)|(?:pnpm|yarn|bun) run) [A-Za-z0-9][A-Za-z0-9_.:-]{0,63}$') {return 'N'}
    $root=($state.line -split ' |\n',2)[0]
    if (-not $root) {return 'N'}
    if ($root -notin $global:WInlineRoots -and $root -notin $global:WInlineProjectRoots -and $root -notin $global:WInlineRootTypos) {
        if ($state.line.Length -ne $root.Length) {return 'N'}
        $matched=$false
        foreach ($command in ($global:WInlineRoots + $global:WInlineDiscoveryRoots + $global:WInlineCmdletRoots)) {
            if ($command.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) {$matched=$true;break}
        }
        if (-not $matched) {return 'N'}
    }
    $hex=[BitConverter]::ToString([Text.Encoding]::UTF8.GetBytes($state.line)).Replace('-','').ToLowerInvariant()
    $selected=0;if ($state.selection) {$selected=1}
    $frame=('{0}|1|{1}|{2}|{3}|{4}|{5}|{6}' -f $global:WInlineToken,$global:WInlinePromptCount,$global:WInlineRevision,$operation,$state.cursor,$selected,$hex)+"`n"
    WInlineExchange $frame
}
function global:WInlineExchange([string]$frame) {
    $pipe=$null;$priorErrors=@($Error)
    try {
        $pipe=[IO.Pipes.NamedPipeClientStream]::new('.',$global:WInlinePipe,[IO.Pipes.PipeDirection]::InOut,[IO.Pipes.PipeOptions]::Asynchronous)
        $pipe.Connect(90)
        $bytes=[Text.Encoding]::UTF8.GetBytes($frame)
        $write=$pipe.WriteAsync($bytes,0,$bytes.Length)
        if (-not $write.Wait(90)) {throw 'Pipe write timed out'}
        $output=[System.Collections.Generic.List[byte]]::new()
        $readBuffer=[byte[]]::new(128)
        while ($output.Count -lt 640) {
            $task=$pipe.ReadAsync($readBuffer,0,$readBuffer.Length)
            if (-not $task.Wait(90)) {throw 'Pipe read timed out'}
            if ($task.Result -eq 0) {throw 'Pipe disconnected'}
            for ($i=0;$i -lt $task.Result;$i++) {
                if ($readBuffer[$i] -eq 10) {return [Text.Encoding]::ASCII.GetString($output.ToArray())}
                $output.Add($readBuffer[$i])
                if ($output.Count -ge 640) {throw 'Oversize response'}
            }
        }
        throw 'Invalid response'
    }
    catch {return 'N'}
    finally {
        try {if ($null -ne $pipe) {$pipe.Dispose()}} catch {}
        finally {
            while ($Error.Count -gt 0 -and ($priorErrors.Count -eq 0 -or
                -not [object]::ReferenceEquals($Error[0],$priorErrors[0]))) {$Error.RemoveAt(0)}
            for ($i=$Error.Count;$i -lt $priorErrors.Count;$i++) {$null=$Error.Add($priorErrors[$i])}
        }
    }
}
function global:WInlinePublishProject {
    param([switch]$Combined)
    $priorErrors=@($Error);$priorExit=$global:LASTEXITCODE
    try {
        if (-not $global:WInlineCmdletReady -or $global:WInlinePromptCount -le 0) {return}
        $hex=''
        $location=$ExecutionContext.SessionState.Path.CurrentLocation
        if ($location.Provider.Name -eq 'FileSystem') {
            $path=[string]$location.ProviderPath
            if ($path -match '^[A-Za-z]:\\') {
                $bytes=[Text.Encoding]::UTF8.GetBytes($path)
                if ($bytes.Length -le 256) {$hex=[BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()}
            }
        }
        if ($Combined) {
            $mask=WInlinePublishCmdlets -SnapshotOnly
            $maskText='-';if ($null -ne $mask) {$maskText=[string]$mask}
            $frame=('{0}|1|{1}|C|{2}|{3}' -f $global:WInlineToken,$global:WInlinePromptCount,$maskText,$hex)+"`n"
        }
        else {$frame=('{0}|1|{1}|P|{2}' -f $global:WInlineToken,$global:WInlinePromptCount,$hex)+"`n"}
        $null=WInlineExchange $frame
    }
    catch {}
    finally {
        $global:LASTEXITCODE=$priorExit
        while ($Error.Count -gt 0 -and ($priorErrors.Count -eq 0 -or
            -not [object]::ReferenceEquals($Error[0],$priorErrors[0]))) {$Error.RemoveAt(0)}
        for ($i=$Error.Count;$i -lt $priorErrors.Count;$i++) {$null=$Error.Add($priorErrors[$i])}
    }
}
function global:WInlinePublishCmdlets {
    param([switch]$SnapshotOnly)
    $priorErrors=@($Error);$priorExit=$global:LASTEXITCODE
    $PSModuleAutoLoadingPreference='None'
    try {
        if (-not $global:WInlineCmdletReady -or $global:WInlinePromptCount -le 0) {return}
        $timer=[System.Diagnostics.Stopwatch]::StartNew()
        $cmdlets=@{};$other=@{}
        foreach ($name in $global:WInlineCmdletRoots) {$cmdlets[$name]=0;$other[$name]=0}
        $commands=@(Microsoft.PowerShell.Core\Get-Command -ListImported -All -CommandType Cmdlet,Alias,Function,Filter -ErrorAction Stop)
        if ($commands.Count -gt 4096 -or $timer.ElapsedMilliseconds -gt 250) {return}
        foreach ($command in $commands) {
            $name=$command.Name
            if ($cmdlets.ContainsKey($name)) {
                if ($command.CommandType -eq [System.Management.Automation.CommandTypes]::Cmdlet) {$cmdlets[$name]++}
                else {$other[$name]++}
            }
        }
        [uint64]$mask=0
        for ($i=0;$i -lt $global:WInlineCmdletRoots.Count;$i++) {
            $name=$global:WInlineCmdletRoots[$i]
            if ($cmdlets[$name] -eq 1 -and $other[$name] -eq 0) {$mask=$mask -bor ([uint64]1 -shl $i)}
        }
        if ($timer.ElapsedMilliseconds -gt 250) {return}
        if ($SnapshotOnly) {return $mask}
        $frame=('{0}|1|{1}|D|{2}' -f $global:WInlineToken,$global:WInlinePromptCount,$mask)+ "`n"
        $null=WInlineExchange $frame
    }
    catch {}
    finally {
        while ($Error.Count -gt 0 -and ($priorErrors.Count -eq 0 -or
            -not [object]::ReferenceEquals($Error[0],$priorErrors[0]))) {$Error.RemoveAt(0)}
        for ($i=$Error.Count;$i -lt $priorErrors.Count;$i++) {$null=$Error.Add($priorErrors[$i])}
        if ($global:LASTEXITCODE -ne $priorExit) {$global:LASTEXITCODE=$priorExit}
    }
}
function global:WInlineDecode([string]$value) {
    if ($value.Length -gt 512 -or $value.Length%2 -ne 0 -or $value -notmatch '^[0-9a-f]+$') {return $null}
    $bytes=New-Object byte[] ($value.Length/2)
    for ($i=0;$i -lt $bytes.Length;$i++) {$bytes[$i]=[Convert]::ToByte($value.Substring($i*2,2),16)}
    [Text.Encoding]::UTF8.GetString($bytes)
}

try {
    if (-not $global:WInlinePipe -or -not $global:WInlineToken) {throw 'Inline bridge unavailable'}
    Import-Module -Name PSReadLine -ErrorAction Stop
    $m=Get-Module -Name PSReadLine | Select-Object -First 1
    if ($m.Version.ToString() -ne '2.0.0') {throw 'Unsupported PSReadLine version'}
    $bound=@(Get-PSReadLineKeyHandler -Bound)
    $tab=@($bound | Where-Object {$_.Key -eq 'Tab'})
    if ($tab.Count -ne 1 -or $tab[0].Function -notin @('TabCompleteNext','Complete','MenuComplete')) {throw 'Unrecognized Tab binding'}
    $global:WInlineOriginalTab=$tab[0].Function
    $letters=@('a','b','c','d','e','f','g','h','i','j','k','l','m','n','o','p','q','r','s','t','u','v','w','x','y','z')
    $keys=$letters + @($letters | ForEach-Object {$_.ToUpperInvariant()}) + @('Spacebar')
    $keys=@($keys | Where-Object {
        $key=$_;$shifted=$key.StartsWith('Shift+',[StringComparison]::Ordinal)
        $alias=$key;if ($shifted) {$alias=$key.Substring(6).ToUpperInvariant()}
        $upper=$key -cmatch '^[A-Z]$';$shiftAlias='Shift+'+$key.ToLowerInvariant()
        $mapping=@($bound | Where-Object {$_.Key -ceq $alias -or ($shifted -and $_.Key -ieq $key) -or ($upper -and $_.Key -ieq $shiftAlias)})
        $mapping.Count -eq 0 -or ($mapping.Count -eq 1 -and $mapping[0].Function -eq 'SelfInsert')
    })
    $insert = {
        param($key,$arg)
        [Microsoft.PowerShell.PSConsoleReadLine]::SelfInsert($key,$arg)
        $global:WInlineRevision++
        $line=WInlineBuffer
        if ($line.line.Length -ge 2 -and $line.line.Length -le 256 -and -not $line.selection) {
            $null=WInlineQuery 'S' $line
        }
    }
    if ($keys.Count -gt 0) {
        Set-PSReadLineKeyHandler -Chord $keys -BriefDescription 'WaifujahatInlineSelfInsert' -ScriptBlock $insert
    }
    foreach ($refKey in @('0','1','2','3','4','5','6','7','8','9','/','.','-')) {
        $mapping=@($bound | Where-Object {$_.Key -ceq $refKey})
        if ($mapping.Count -eq 0 -or ($mapping.Count -eq 1 -and $mapping[0].Function -eq 'SelfInsert')) {
            try {Set-PSReadLineKeyHandler -Chord $refKey -BriefDescription 'WaifujahatInlineRefCharacter' -ScriptBlock $insert -ErrorAction Stop}
            catch {}
        }
    }
    $colon=@($bound | Where-Object {$_.Key -ceq ':' -or $_.Key -ieq 'Shift+;'})
    if ($colon.Count -eq 0 -or ($colon.Count -eq 1 -and $colon[0].Function -eq 'SelfInsert')) {
        try {Set-PSReadLineKeyHandler -Chord ':' -BriefDescription 'WaifujahatInlineProjectColon' -ScriptBlock $insert -ErrorAction Stop}
        catch {}
    }
    $continuation=@($bound | Where-Object {$_.Key -ceq '`'})
    if ($continuation.Count -eq 0 -or ($continuation.Count -eq 1 -and $continuation[0].Function -eq 'SelfInsert')) {
        try {Set-PSReadLineKeyHandler -Chord '`' -BriefDescription 'WaifujahatInlineContinuation' -ScriptBlock $insert -ErrorAction Stop}
        catch {}
    }
    Set-PSReadLineKeyHandler -Chord Tab -BriefDescription 'WaifujahatInlineTab' -ScriptBlock {
        param($key,$arg)
        $line=WInlineBuffer
        $answer=WInlineQuery 'A' $line
        if ($answer -match '^A\|([0-9a-f]+)$') {
            $replacement=WInlineDecode $Matches[1]
            $now=WInlineBuffer
            if ($null -ne $replacement -and $now.line -ceq $line.line -and $now.cursor -eq $line.cursor -and -not $now.selection) {
                [Microsoft.PowerShell.PSConsoleReadLine]::Replace(0,$line.line.Length,$replacement,$null,$null)
                [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($replacement.Length)
                $global:WInlineRevision++
                return
            }
        }
        switch ($global:WInlineOriginalTab) {
            'TabCompleteNext' {[Microsoft.PowerShell.PSConsoleReadLine]::TabCompleteNext($key,$arg)}
            'Complete' {[Microsoft.PowerShell.PSConsoleReadLine]::Complete($key,$arg)}
            'MenuComplete' {[Microsoft.PowerShell.PSConsoleReadLine]::MenuComplete($key,$arg)}
        }
    }
    $global:WInlineCmdletReady=$true
}
catch {}
