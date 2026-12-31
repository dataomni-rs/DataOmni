# Windows PE32/PE32+ 导入表审计门禁（零外部工具依赖，兼容 Windows PowerShell 5.1 与 PowerShell 7+）。
#
# 用途：
#   1. 拦截主程序（dataomni.exe）或测试二进制对外部 MSVC 运行库（MSVCP140*.dll / VCRUNTIME140*.dll /
#      CONCRT140*.dll / UCRTBASED.dll 等）及非 Windows 10/11 系统自带 DLL 的静默依赖；
#   2. 同时扫描标准导入表（DataDirectory[1]）与延迟加载导入表（DataDirectory[13]）；
#   3. 支持 `-SelfTest` 构造合成 PE32+ 样本做反向验证（红例必红、绿例必绿）。
#
# 用法：
#   pwsh -NoProfile -File scripts/check-windows-pe-imports.ps1 -SelfTest
#   pwsh -NoProfile -File scripts/check-windows-pe-imports.ps1 -Path path\to\dataomni.exe
param(
  [string]$Path,
  [switch]$SelfTest
)

$ErrorActionPreference = 'Stop'

# 严禁出现在主程序导入表中的运行库与第三方动态库（忽略大小写）
$script:ForbiddenDllPattern = '^(msvcp\d+|vcruntime\d+|concrt\d+|vcomp\d+|vccorlib\d+|msvcr\d+|mfc\d+|atl\d+|ucrtbased|libstdc\+\+|libgcc_s|libwinpthread|oci|webview2loader).*\.dll$'

# Windows 10 / 11 系统自带 API Set 虚拟 DLL（Universal CRT 与系统核心 API Set）
$script:AllowedApiSetPattern = '^(api-ms-win-(core|crt|security|synch|shcore|ntuser|service|downlevel|eventing|devices|mm|power|ro|rtcore)-|ext-ms-win-).+\.dll$'

# Windows 10 / 11 干净镜像系统目录（System32）内置 DLL 白名单
$script:AllowedInboxDlls = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
foreach ($name in @(
  'advapi32.dll',
  'authz.dll',
  'bcrypt.dll',
  'bcryptprimitives.dll',
  'cabinet.dll',
  'cfgmgr32.dll',
  'combase.dll',
  'comctl32.dll',
  'comdlg32.dll',
  'credui.dll',
  'crypt32.dll',
  'cryptbase.dll',
  'cryptnet.dll',
  'cryptui.dll',
  'd2d1.dll',
  'd3d11.dll',
  'dbghelp.dll',
  'dnsapi.dll',
  'dpapi.dll',
  'dwmapi.dll',
  'dwrite.dll',
  'dxgi.dll',
  'gdi32.dll',
  'gdiplus.dll',
  'hid.dll',
  'httpapi.dll',
  'imm32.dll',
  'iphlpapi.dll',
  'kernel32.dll',
  'kernelbase.dll',
  'mpr.dll',
  'msimg32.dll',
  'msvcrt.dll',
  'mswsock.dll',
  'ncrypt.dll',
  'netapi32.dll',
  'normaliz.dll',
  'ntdll.dll',
  'ole32.dll',
  'oleaut32.dll',
  'opengl32.dll',
  'pdh.dll',
  'powrprof.dll',
  'propsys.dll',
  'psapi.dll',
  'rpcrt4.dll',
  'rstrtmgr.dll',
  'secur32.dll',
  'setupapi.dll',
  'shcore.dll',
  'shell32.dll',
  'shfolder.dll',
  'shlwapi.dll',
  'sspicli.dll',
  'ucrtbase.dll',
  'uiautomationcore.dll',
  'urlmon.dll',
  'user32.dll',
  'userenv.dll',
  'usp10.dll',
  'uxtheme.dll',
  'version.dll',
  'winhttp.dll',
  'wininet.dll',
  'winmm.dll',
  'winscard.dll',
  'winspool.drv',
  'winsta.dll',
  'wintrust.dll',
  'wldap32.dll',
  'ws2_32.dll',
  'wtsapi32.dll'
)) {
  [void]$script:AllowedInboxDlls.Add($name)
}

function Read-AsciiZ([byte[]]$bytes, [int]$offset) {
  if ($offset -lt 0 -or $offset -ge $bytes.Length) {
    throw "PE string offset out of bounds: $offset"
  }
  $end = $offset
  while ($end -lt $bytes.Length -and $bytes[$end] -ne 0) {
    $end++
  }
  if ($end -eq $offset) { return '' }
  return [System.Text.Encoding]::ASCII.GetString($bytes, $offset, $end - $offset)
}

function Resolve-PeRva([object[]]$sections, [int64]$rva, [int]$fileLength) {
  foreach ($sec in $sections) {
    $span = [Math]::Max($sec.VirtualSize, $sec.SizeOfRawData)
    if ($rva -ge $sec.VirtualAddress -and $rva -lt ($sec.VirtualAddress + $span)) {
      $delta = $rva - $sec.VirtualAddress
      if ($delta -lt $sec.SizeOfRawData) {
        $fileOff = $sec.PointerToRawData + $delta
        if ($fileOff -ge 0 -and $fileOff -lt $fileLength) {
          return [int]$fileOff
        }
      }
      return -1
    }
  }
  return -1
}

function Get-PeImports([string]$PePath) {
  if (-not (Test-Path -LiteralPath $PePath -PathType Leaf)) {
    throw "PE file not found: $PePath"
  }
  $bytes = [System.IO.File]::ReadAllBytes($PePath)
  if ($bytes.Length -lt 0x40 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
    throw "Not a valid PE binary (missing MZ header): $PePath"
  }
  $peOff = [int][System.BitConverter]::ToUInt32($bytes, 0x3C)
  if ($peOff -lt 0 -or ($peOff + 24) -gt $bytes.Length) {
    throw "Invalid PE header offset ($peOff): $PePath"
  }
  if ($bytes[$peOff] -ne 0x50 -or $bytes[$peOff + 1] -ne 0x45 -or $bytes[$peOff + 2] -ne 0 -or $bytes[$peOff + 3] -ne 0) {
    throw "Missing PE signature at offset ${peOff}: $PePath"
  }

  $numSections = [int][System.BitConverter]::ToUInt16($bytes, $peOff + 6)
  $optSize = [int][System.BitConverter]::ToUInt16($bytes, $peOff + 20)
  $optOff = $peOff + 24
  if (($optOff + $optSize) -gt $bytes.Length) {
    throw "PE optional header extends past EOF: $PePath"
  }

  $magic = [System.BitConverter]::ToUInt16($bytes, $optOff)
  if ($magic -eq 0x020B) {
    # PE32+ (64-bit)
    $imageBase = [System.BitConverter]::ToUInt64($bytes, $optOff + 24)
    $numRvaAndSizes = [int][System.BitConverter]::ToUInt32($bytes, $optOff + 108)
    $ddOff = $optOff + 112
  } elseif ($magic -eq 0x010B) {
    # PE32 (32-bit)
    $imageBase = [uint64][System.BitConverter]::ToUInt32($bytes, $optOff + 28)
    $numRvaAndSizes = [int][System.BitConverter]::ToUInt32($bytes, $optOff + 92)
    $ddOff = $optOff + 96
  } else {
    throw "Unsupported PE optional header magic 0x$($magic.ToString('X')): $PePath"
  }

  $secOff = $optOff + $optSize
  if (($secOff + ($numSections * 40)) -gt $bytes.Length) {
    throw "PE section table extends past EOF: $PePath"
  }
  $sections = [System.Collections.Generic.List[object]]::new()
  for ($i = 0; $i -lt $numSections; $i++) {
    $s = $secOff + ($i * 40)
    $sections.Add([pscustomobject]@{
      VirtualSize = [int64][System.BitConverter]::ToUInt32($bytes, $s + 8)
      VirtualAddress = [int64][System.BitConverter]::ToUInt32($bytes, $s + 12)
      SizeOfRawData = [int64][System.BitConverter]::ToUInt32($bytes, $s + 16)
      PointerToRawData = [int64][System.BitConverter]::ToUInt32($bytes, $s + 20)
    })
  }
  $sectionArray = $sections.ToArray()

  $imports = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
  $delayImports = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)

  # DataDirectory[1]: Standard Import Table (20 bytes per IMAGE_IMPORT_DESCRIPTOR)
  if ($numRvaAndSizes -gt 1 -and ($ddOff + 16) -le $bytes.Length) {
    $impRva = [int64][System.BitConverter]::ToUInt32($bytes, $ddOff + 8)
    if ($impRva -gt 0) {
      $off = Resolve-PeRva $sectionArray $impRva $bytes.Length
      if ($off -lt 0) {
        throw "Could not map PE import directory RVA 0x$($impRva.ToString('X')): $PePath"
      }
      while (($off + 20) -le $bytes.Length) {
        $oft = [System.BitConverter]::ToUInt32($bytes, $off)
        $ts = [System.BitConverter]::ToUInt32($bytes, $off + 4)
        $fc = [System.BitConverter]::ToUInt32($bytes, $off + 8)
        $nameRva = [System.BitConverter]::ToUInt32($bytes, $off + 12)
        $ft = [System.BitConverter]::ToUInt32($bytes, $off + 16)
        if ($oft -eq 0 -and $ts -eq 0 -and $fc -eq 0 -and $nameRva -eq 0 -and $ft -eq 0) {
          break
        }
        if ($nameRva -ne 0) {
          $nameOff = Resolve-PeRva $sectionArray ([int64]$nameRva) $bytes.Length
          if ($nameOff -lt 0) {
            throw "Could not map PE import DLL name RVA 0x$($nameRva.ToString('X')): $PePath"
          }
          $dll = Read-AsciiZ $bytes $nameOff
          if ($dll) { [void]$imports.Add($dll) }
        }
        $off += 20
      }
    }
  }

  # DataDirectory[13]: Delay Import Descriptor (32 bytes per IMAGE_DELAYLOAD_DESCRIPTOR)
  if ($numRvaAndSizes -gt 13 -and ($ddOff + (13 * 8) + 8) -le $bytes.Length) {
    $delayRva = [int64][System.BitConverter]::ToUInt32($bytes, $ddOff + (13 * 8))
    if ($delayRva -gt 0) {
      $off = Resolve-PeRva $sectionArray $delayRva $bytes.Length
      if ($off -lt 0) {
        throw "Could not map PE delay-import directory RVA 0x$($delayRva.ToString('X')): $PePath"
      }
      while (($off + 32) -le $bytes.Length) {
        $allZero = $true
        for ($k = 0; $k -lt 32; $k += 4) {
          if ([System.BitConverter]::ToUInt32($bytes, $off + $k) -ne 0) {
            $allZero = $false
            break
          }
        }
        if ($allZero) { break }
        $attrs = [System.BitConverter]::ToUInt32($bytes, $off)
        $dllField = [System.BitConverter]::ToUInt32($bytes, $off + 4)
        if ($dllField -ne 0) {
          $nameRva = if (($attrs -band 1) -ne 0) {
            [int64]$dllField
          } else {
            [int64]([uint64]$dllField - $imageBase)
          }
          $nameOff = Resolve-PeRva $sectionArray $nameRva $bytes.Length
          if ($nameOff -lt 0) {
            throw "Could not map PE delay-import DLL name RVA 0x$($nameRva.ToString('X')): $PePath"
          }
          $dll = Read-AsciiZ $bytes $nameOff
          if ($dll) { [void]$delayImports.Add($dll) }
        }
        $off += 32
      }
    }
  }

  return [pscustomobject]@{
    Imports = @($imports | Sort-Object)
    DelayImports = @($delayImports | Sort-Object)
  }
}

function Test-PeRuntimeImports([string]$PePath, [switch]$Quiet) {
  $pe = Get-PeImports $PePath
  $imports = @($pe.Imports)
  $delayImports = @($pe.DelayImports)

  if ($imports.Count -eq 0 -or -not ($imports -contains 'kernel32.dll')) {
    throw "PE import audit sanity check failed for ${PePath}: expected non-empty import table containing kernel32.dll (got $($imports.Count) imports)"
  }

  if (-not $Quiet) {
    Write-Host "PE import audit: $PePath"
    Write-Host "  Imports ($($imports.Count)): $($imports -join ', ')"
    if ($delayImports.Count -gt 0) {
      Write-Host "  Delay-Imports ($($delayImports.Count)): $($delayImports -join ', ')"
    }
  }

  $problems = [System.Collections.Generic.List[string]]::new()
  foreach ($entry in @(
    @{ Kind = 'import'; List = $imports },
    @{ Kind = 'delay-import'; List = $delayImports }
  )) {
    foreach ($dll in $entry.List) {
      if ($dll -match $script:ForbiddenDllPattern) {
        $problems.Add("forbidden runtime/third-party DLL in $($entry.Kind) table: $dll")
      } elseif (-not $script:AllowedInboxDlls.Contains($dll) -and $dll -notmatch $script:AllowedApiSetPattern) {
        $problems.Add("non-inbox DLL in $($entry.Kind) table (not in Windows 10/11 allowlist): $dll")
      }
    }
  }

  if ($problems.Count -gt 0) {
    $detail = ($problems | ForEach-Object { "  - $_" }) -join "`n"
    throw "PE runtime import audit failed for ${PePath}:`n${detail}`nEnsure .cargo/config.toml links x86_64-pc-windows-msvc with +crt-static, or verify any new Windows 10/11 inbox DLL before allowlisting."
  }

  if (-not $Quiet) {
    Write-Host "ok   PE import audit passed: zero external VC++ runtime dependencies"
  }
}

function Write-UInt16([byte[]]$buf, [int]$offset, [uint16]$value) {
  [System.Array]::Copy([System.BitConverter]::GetBytes($value), 0, $buf, $offset, 2)
}

function Write-UInt32([byte[]]$buf, [int]$offset, [uint32]$value) {
  [System.Array]::Copy([System.BitConverter]::GetBytes($value), 0, $buf, $offset, 4)
}

function Write-UInt64([byte[]]$buf, [int]$offset, [uint64]$value) {
  [System.Array]::Copy([System.BitConverter]::GetBytes($value), 0, $buf, $offset, 8)
}

function New-TestPeBinary([string]$OutPath, [string[]]$Imports, [string[]]$DelayImports = @()) {
  $buf = New-Object byte[] 0x600
  # DOS header
  $buf[0] = 0x4D # 'M'
  $buf[1] = 0x5A # 'Z'
  Write-UInt32 $buf 0x3C 0x80

  # PE signature + COFF header at 0x80
  $buf[0x80] = 0x50 # 'P'
  $buf[0x81] = 0x45 # 'E'
  Write-UInt16 $buf 0x84 0x8664 # Machine = AMD64
  Write-UInt16 $buf 0x86 1      # NumberOfSections = 1
  Write-UInt16 $buf 0x94 0xF0   # SizeOfOptionalHeader = 240 (PE32+ with 16 DataDirectories)

  # PE32+ Optional header at 0x98
  Write-UInt16 $buf 0x98 0x020B                  # Magic = PE32+
  Write-UInt64 $buf 0xB0 ([uint64]0x140000000)   # ImageBase
  Write-UInt32 $buf 0x104 16                     # NumberOfRvaAndSizes

  # Section #0 (.rdata) at 0x188: RVA 0x1000..0x13FF -> file 0x200..0x5FF
  $secName = [System.Text.Encoding]::ASCII.GetBytes('.rdata')
  [System.Array]::Copy($secName, 0, $buf, 0x188, $secName.Length)
  Write-UInt32 $buf 0x190 0x400  # VirtualSize
  Write-UInt32 $buf 0x194 0x1000 # VirtualAddress
  Write-UInt32 $buf 0x198 0x400  # SizeOfRawData
  Write-UInt32 $buf 0x19C 0x200  # PointerToRawData

  $strFileOff = 0x480
  $impOff = 0x200
  if ($Imports.Count -gt 0) {
    Write-UInt32 $buf 0x110 0x1000
    Write-UInt32 $buf 0x114 ([uint32](($Imports.Count + 1) * 20))
    foreach ($dll in $Imports) {
      $nameBytes = [System.Text.Encoding]::ASCII.GetBytes($dll)
      $nameRva = [uint32](0x1000 + ($strFileOff - 0x200))
      [System.Array]::Copy($nameBytes, 0, $buf, $strFileOff, $nameBytes.Length)
      $strFileOff += $nameBytes.Length + 1
      Write-UInt32 $buf ($impOff + 12) $nameRva
      $impOff += 20
    }
  }

  $delayOff = 0x300
  if ($DelayImports.Count -gt 0) {
    Write-UInt32 $buf 0x170 0x1100
    Write-UInt32 $buf 0x174 ([uint32](($DelayImports.Count + 1) * 32))
    foreach ($dll in $DelayImports) {
      $nameBytes = [System.Text.Encoding]::ASCII.GetBytes($dll)
      $nameRva = [uint32](0x1000 + ($strFileOff - 0x200))
      [System.Array]::Copy($nameBytes, 0, $buf, $strFileOff, $nameBytes.Length)
      $strFileOff += $nameBytes.Length + 1
      Write-UInt32 $buf $delayOff 1            # Attributes = dlattrRva
      Write-UInt32 $buf ($delayOff + 4) $nameRva
      $delayOff += 32
    }
  }

  [System.IO.File]::WriteAllBytes($OutPath, $buf)
}

function Invoke-SelfTest {
  $tmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("dataomni-pe-audit-selftest-" + [guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null
  try {
    # 1. 绿例：仅依赖 Windows 10/11 系统自带 DLL 与 API Set
    $cleanPath = Join-Path $tmpDir 'clean.exe'
    New-TestPeBinary -OutPath $cleanPath -Imports @('KERNEL32.dll', 'USER32.dll', 'api-ms-win-core-synch-l1-2-0.dll')
    Test-PeRuntimeImports -PePath $cleanPath -Quiet

    # 2. 红例：标准导入表含 MSVCP140.dll 必须拦截
    $msvcpPath = Join-Path $tmpDir 'bad-msvcp.exe'
    New-TestPeBinary -OutPath $msvcpPath -Imports @('KERNEL32.dll', 'MSVCP140.dll')
    $failed = $false
    try {
      Test-PeRuntimeImports -PePath $msvcpPath -Quiet
    } catch {
      if ($_.Exception.Message -match 'MSVCP140\.dll') { $failed = $true }
    }
    if (-not $failed) { throw 'Self-test failed: expected MSVCP140.dll standard import to be rejected' }

    # 3. 红例：延迟加载导入表含 VCRUNTIME140.dll 必须拦截
    $delayPath = Join-Path $tmpDir 'bad-delay-vcruntime.exe'
    New-TestPeBinary -OutPath $delayPath -Imports @('KERNEL32.dll') -DelayImports @('VCRUNTIME140.dll')
    $failed = $false
    try {
      Test-PeRuntimeImports -PePath $delayPath -Quiet
    } catch {
      if ($_.Exception.Message -match 'VCRUNTIME140\.dll') { $failed = $true }
    }
    if (-not $failed) { throw 'Self-test failed: expected VCRUNTIME140.dll delay-import to be rejected' }

    # 4. 红例：未知第三方 DLL 必须拦截
    $unknownPath = Join-Path $tmpDir 'bad-unknown.exe'
    New-TestPeBinary -OutPath $unknownPath -Imports @('KERNEL32.dll', 'custom_vendor.dll')
    $failed = $false
    try {
      Test-PeRuntimeImports -PePath $unknownPath -Quiet
    } catch {
      if ($_.Exception.Message -match 'custom_vendor\.dll') { $failed = $true }
    }
    if (-not $failed) { throw 'Self-test failed: expected unknown non-inbox DLL to be rejected' }

    Write-Host 'ok   PE import audit self-test passed (1 green + 3 red cases verified)'
  } finally {
    Remove-Item -LiteralPath $tmpDir -Recurse -Force -ErrorAction SilentlyContinue
  }
}

if (-not $SelfTest -and -not $Path) {
  throw 'Usage: scripts/check-windows-pe-imports.ps1 -SelfTest | -Path <pe-file>'
}
if ($SelfTest) {
  Invoke-SelfTest
}
if ($Path) {
  Test-PeRuntimeImports -PePath $Path
}
