!include MUI2.nsh
!include nsDialogs.nsh

!macro customUnInstall
  ${IfNot} ${isUpdated}
    RMDir /r "$INSTDIR\resources\tools"
  ${EndIf}
!macroend

!ifndef BUILD_UNINSTALLER
Var maintenanceChoice
Var maintenanceRepair
Var maintenanceReinstall
Var installedBeforeSetup

!macro customInstallMode
  StrCpy $isForceCurrentInstall "1"
!macroend

!macro customInstall
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\install-toolchains.ps1" -Action Install -StageDirectory "$PLUGINSDIR\toolchains" -InstallDirectory "$INSTDIR\resources\tools"'
  Pop $0
  ${If} $0 != 0
    MessageBox MB_ICONSTOP "No se pudieron instalar Java, Gradle y Maven. Reintenta la instalación."
    Abort
  ${EndIf}
!macroend

!macro customInit
  StrCpy $installedBeforeSetup "0"
  ${If} $hasPerUserInstallation == "1"
  ${OrIf} $hasPerMachineInstallation == "1"
    StrCpy $installedBeforeSetup "1"
  ${EndIf}
!macroend

!macro customWelcomePage
  !insertmacro MUI_PAGE_INIT
  Page custom VibeMCMaintenancePageCreate VibeMCMaintenancePageLeave
!macroend

Function VibeMCMaintenancePageCreate
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}

  ${If} $installedBeforeSetup == "0"
    !insertmacro MUI_HEADER_TEXT "Instalar VibeMC" "Configura VibeMC en este equipo."
    StrCpy $maintenanceChoice "install"
    ${NSD_CreateLabel} 0 0 100% 32u "Se instalará VibeMC para este usuario. No se modificará ningún archivo de proyecto."
    Pop $1
    ${NSD_CreateLabel} 0 48u 100% 42u "El instalador descargará Java, Gradle y Maven oficiales y verificará sus checksums. Se requiere conexión a internet."
    Pop $1
  ${Else}
    !insertmacro MUI_HEADER_TEXT "Reparar o reinstalar VibeMC" "Elige cómo volver a instalar la aplicación."
    StrCpy $maintenanceChoice "repair"
    ${NSD_CreateLabel} 0 0 100% 32u "Ambas opciones reemplazan los archivos de VibeMC y conservan tu configuración y tus proyectos generados."
    Pop $1

    ${NSD_CreateRadioButton} 0 48u 100% 20u "Reparar la instalación existente"
    Pop $maintenanceRepair
    ${NSD_Check} $maintenanceRepair

    ${NSD_CreateLabel} 18u 68u 100% 28u "Restablece los archivos de la aplicación sin borrar datos."
    Pop $1

    ${NSD_CreateRadioButton} 0 108u 100% 20u "Reinstalar VibeMC desde este instalador"
    Pop $maintenanceReinstall

    ${NSD_CreateLabel} 18u 128u 100% 28u "Vuelve a instalar la versión incluida, conservando configuración y proyectos."
    Pop $1

    ${NSD_CreateLabel} 0 168u 100% 42u "Se descargarán Java, Gradle y Maven oficiales y se verificarán sus checksums. Se requiere conexión a internet."
    Pop $1
  ${EndIf}

  File /oname=$PLUGINSDIR\install-toolchains.ps1 "${BUILD_RESOURCES_DIR}\install-toolchains.ps1"
  nsDialogs::Show
FunctionEnd

Function VibeMCMaintenancePageLeave
  ${If} $installedBeforeSetup == "1"
    ${NSD_GetState} $maintenanceReinstall $0
    ${If} $0 == ${BST_CHECKED}
      StrCpy $maintenanceChoice "reinstall"
    ${Else}
      StrCpy $maintenanceChoice "repair"
    ${EndIf}
  ${EndIf}

  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\install-toolchains.ps1" -Action Download -StageDirectory "$PLUGINSDIR\toolchains"'
  Pop $0
  ${If} $0 != 0
    MessageBox MB_ICONSTOP "No se pudieron descargar Java, Gradle y Maven. Comprueba tu conexión e inténtalo de nuevo."
    Abort
  ${EndIf}
FunctionEnd
!endif
