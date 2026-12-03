param(
  [Parameter(Mandatory = $true)]
  [ValidateSet('Download', 'Install')]
  [string]$Action,
  [Parameter(Mandatory = $true)]
  [string]$StageDirectory,
  [string]$InstallDirectory
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$gradleVersion = '9.9.3'
$mavenVersion = '3.10.2'
$jdkDirectory = 'temurin-25.0.5'
$distributions = @(
  @{
    Name = "gradle-$gradleVersion"
    Url = "https://downloads.gradle.org/distributions/gradle-$gradleVersion-bin.zip"
    Hash = '4f2135b741f272acc88c168a52202a0a63fceee0cd61ee753da79694cd2b1e4b'
    Algorithm = 'SHA256'
    Launcher = 'bin\gradle.bat'
  },
  @{
    Name = "apache-maven-$mavenVersion"
    Url = "https://dlcdn.apache.org/maven/maven-3/$mavenVersion/binaries/apache-maven-$mavenVersion-bin.zip"
    Hash = 'a24007fbf26eb885de8ba07c54fa05bb12e97082d16bfcd37283708b9db60232768435a0165ef0ed7c1309af843c11bf797f9959b9ca0a7343b055a165d8761c'
    Algorithm = 'SHA512'
    Launcher = 'bin\mvn.cmd'
  },
  @{
    Name = $jdkDirectory
    Url = 'https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk_x64_windows_hotspot_25.0.5.1_2.zip'
    Hash = '849d380ab0a64d9098e7d3a2de28beb73841c3b255c8284f019ccd8748c5eb5b'
    Algorithm = 'SHA256'
    Launcher = 'bin\java.exe'
    Jdk = $true
  }
)

function Get-VerifiedDistribution($Distribution, $Destination) {
  for ($attempt = 1; $attempt -le 3; $attempt++) {
    try {
      Invoke-WebRequest -Uri $Distribution.Url -OutFile $Destination -UseBasicParsing -TimeoutSec 1800
      $actualHash = (Get-FileHash -LiteralPath $Destination -Algorithm $Distribution.Algorithm).Hash.ToLowerInvariant()
      if ($actualHash -ne $Distribution.Hash) {
        throw "Checksum $($Distribution.Algorithm) incorrecto para $($Distribution.Name)."
      }
      return
    } catch {
      Remove-Item -LiteralPath $Destination -Force -ErrorAction SilentlyContinue
      if ($attempt -eq 3) {
        throw "No se pudo descargar y verificar $($Distribution.Name): $($_.Exception.Message)"
      }
      Write-Output "Reintentando descarga de $($Distribution.Name) ($attempt/3)..."
      Start-Sleep -Seconds 2
    }
  }
}

if ($Action -eq 'Download') {
  if (Test-Path -LiteralPath $StageDirectory) {
    Remove-Item -LiteralPath $StageDirectory -Recurse -Force
  }
  New-Item -ItemType Directory -Path $StageDirectory -Force | Out-Null

  foreach ($distribution in $distributions) {
    $archive = Join-Path $StageDirectory "$($distribution.Name).zip"
    Write-Output "Descargando $($distribution.Name) desde su sitio oficial..."
    Get-VerifiedDistribution $distribution $archive
    Expand-Archive -LiteralPath $archive -DestinationPath $StageDirectory -Force
    Remove-Item -LiteralPath $archive -Force

    if ($distribution.Jdk) {
      $javaExecutables = @(
        Get-ChildItem -LiteralPath $StageDirectory -Filter 'java.exe' -File -Recurse |
          Where-Object {
            (Test-Path -LiteralPath (Join-Path $_.DirectoryName 'javac.exe') -PathType Leaf) -and
            (Test-Path -LiteralPath (Join-Path $_.DirectoryName 'jar.exe') -PathType Leaf)
          }
      )
      if ($javaExecutables.Count -ne 1) {
        throw "La distribución de $($distribution.Name) no contiene un JDK x64 identificable."
      }

      $jdkRoot = Split-Path (Split-Path $javaExecutables[0].FullName -Parent) -Parent
      $normalizedJdkRoot = Join-Path $StageDirectory $distribution.Name
      if ($jdkRoot -ne $normalizedJdkRoot) {
        if (Test-Path -LiteralPath $normalizedJdkRoot) {
          Remove-Item -LiteralPath $normalizedJdkRoot -Recurse -Force
        }
        Move-Item -LiteralPath $jdkRoot -Destination $normalizedJdkRoot
      }
    }

    $launcher = Join-Path (Join-Path $StageDirectory $distribution.Name) $distribution.Launcher
    if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
      throw "La distribución de $($distribution.Name) no contiene su lanzador esperado."
    }
  }

  Write-Output 'Gradle, Maven y Java descargados y verificados.'
  exit 0
}

if ([string]::IsNullOrWhiteSpace($InstallDirectory)) {
  throw 'Falta la carpeta de instalación de las herramientas.'
}

New-Item -ItemType Directory -Path $InstallDirectory -Force | Out-Null
foreach ($distribution in $distributions) {
  $source = Join-Path $StageDirectory $distribution.Name
  $launcher = Join-Path $source $distribution.Launcher
  if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "No se encontró la distribución verificada de $($distribution.Name)."
  }

  $destination = Join-Path $InstallDirectory $distribution.Name
  if (Test-Path -LiteralPath $destination) {
    Remove-Item -LiteralPath $destination -Recurse -Force
  }
  Copy-Item -LiteralPath $source -Destination $InstallDirectory -Recurse -Force
}

Write-Output 'Gradle, Maven y Java instalados para VibeMC.'
