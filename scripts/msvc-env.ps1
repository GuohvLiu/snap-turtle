# 把 VS Build Tools 的编译器、头文件、库路径写进用户环境变量
# 编译 Rust 的 C++ 依赖时找不到 cl.exe，跑这一条就好
# 用法：  pwsh -File scripts\msvc-env.ps1           写入
#         pwsh -File scripts\msvc-env.ps1 -Check    只检查，不写

param([switch]$Check)

$ErrorActionPreference = 'Stop'

function Find-BuildTools {
    $vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path -LiteralPath $vswhere) {
        $found = & $vswhere -latest -products * -property installationPath
        if ($found) {
            $found = $found.Trim()
            if (Test-Path -LiteralPath (Join-Path $found 'VC\Tools\MSVC')) { return $found }
        }
    }

    $roots = Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Root -match '^[A-Z]:\\$' }
    foreach ($root in $roots) {
        foreach ($edition in 'BuildTools', 'Community', 'Professional', 'Enterprise') {
            foreach ($year in '2022', '2019') {
                foreach ($base in 'Program Files', 'Program Files (x86)') {
                    $dir = Join-Path $root.Root "$base\Microsoft Visual Studio\$year\$edition"
                    if (Test-Path -LiteralPath (Join-Path $dir 'VC\Tools\MSVC')) { return $dir }
                }
            }
        }
    }

    throw '没有找到 VS Build Tools，先装「使用 C++ 的桌面开发」负载'
}

function Find-KitsRoot {
    $key = 'HKLM:\SOFTWARE\Microsoft\Windows Kits\Installed Roots'
    if (Test-Path -LiteralPath $key) {
        $root = (Get-ItemProperty -LiteralPath $key -Name KitsRoot10 -ErrorAction SilentlyContinue).KitsRoot10
        if ($root -and (Test-Path -LiteralPath $root)) { return $root }
    }
    $fallback = 'C:\Program Files (x86)\Windows Kits\10'
    if (Test-Path -LiteralPath $fallback) { return $fallback }
    throw '没有找到 Windows SDK 10，Build Tools 里勾上 Windows 10/11 SDK'
}

$vs = Find-BuildTools
$toolsets = Get-ChildItem -LiteralPath (Join-Path $vs 'VC\Tools\MSVC') -Directory | Sort-Object Name
$msvc = $toolsets[-1].FullName

$kitsRoot = Find-KitsRoot
$sdkVer = Get-ChildItem -LiteralPath (Join-Path $kitsRoot 'Include') -Directory |
    Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
    Sort-Object Name |
    Select-Object -Last 1
if (-not $sdkVer) { throw 'Windows SDK 的 Include 目录是空的，重装 SDK' }

$bin = Join-Path $msvc 'bin\Hostx64\x64'
$include = @(
    (Join-Path $msvc 'include'),
    (Join-Path $vs 'VC\Auxiliary\VS\include'),
    (Join-Path $kitsRoot "Include\$($sdkVer.Name)\ucrt"),
    (Join-Path $kitsRoot "Include\$($sdkVer.Name)\um"),
    (Join-Path $kitsRoot "Include\$($sdkVer.Name)\shared"),
    (Join-Path $kitsRoot "Include\$($sdkVer.Name)\winrt"),
    (Join-Path $kitsRoot "Include\$($sdkVer.Name)\cppwinrt")
) -join ';'
$lib = @(
    (Join-Path $msvc 'lib\x64'),
    (Join-Path $kitsRoot "Lib\$($sdkVer.Name)\ucrt\x64"),
    (Join-Path $kitsRoot "Lib\$($sdkVer.Name)\um\x64")
) -join ';'

$oldPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$rest = ($oldPath -split ';' | Where-Object { $_ -and $_ -notmatch '\\VC\\Tools\\MSVC\\[^\\]+\\bin\\Hostx64\\x64$' }) -join ';'
$newPath = "$bin;$rest"

$oldInclude = [Environment]::GetEnvironmentVariable('INCLUDE', 'User')
$oldLib = [Environment]::GetEnvironmentVariable('LIB', 'User')

if (($oldInclude -eq $include) -and ($oldLib -eq $lib) -and ($oldPath -eq $newPath)) {
    "工具集 $($toolsets[-1].Name)，SDK $($sdkVer.Name)，环境变量已经是磁盘上的这一套"
    exit 0
}

if ($Check) {
    "工具集 $($toolsets[-1].Name)，SDK $($sdkVer.Name)，环境变量和磁盘上的不一致"
    "去掉 -Check 跑一次就写回"
    exit 1
}

[Environment]::SetEnvironmentVariable('INCLUDE', $include, 'User')
[Environment]::SetEnvironmentVariable('LIB', $lib, 'User')
[Environment]::SetEnvironmentVariable('Path', $newPath, 'User')

Add-Type -Namespace MsvcEnv -Name Native -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
'@
$result = [UIntPtr]::Zero
[void][MsvcEnv.Native]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$result)

"工具集 $($toolsets[-1].Name)，SDK $($sdkVer.Name)，已写回用户环境变量"
"已经开着的终端要重开才认"