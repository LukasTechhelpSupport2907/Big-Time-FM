Unicode true
!define NAME "BigTimeFM"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\BigTimeFM"
!include FileFunc.nsh
Name "${NAME}"
OutFile "..\out\windows\BigTimeFM-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\BigTimeFM"
RequestExecutionLevel user
Icon "..\assets\icon\bigtimefm.ico"
UninstallIcon "..\assets\icon\bigtimefm.ico"
SetCompressor /SOLID lzma

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

LoadLanguageFile "${NSISDIR}\Contrib\Language files\German.nlf"

Section
  ; laufende App beenden, sonst sind die Dateien gesperrt
  nsExec::Exec 'taskkill /IM bigtimefm.exe /F'
  nsExec::Exec 'taskkill /IM bigtimefm-twitch.exe /F'
  SetOutPath "$INSTDIR"
  File "..\target\release\bigtimefm.exe"
  File "..\twitch\target\release\bigtimefm-twitch.exe"
  File "..\assets\icon\bigtimefm.ico"
  File "..\assets\icon\bigtimefm.png"
  WriteUninstaller "$INSTDIR\Deinstallieren.exe"
  CreateShortcut "$SMPROGRAMS\BigTimeFM.lnk" "$INSTDIR\bigtimefm.exe"
  CreateShortcut "$DESKTOP\BigTimeFM.lnk" "$INSTDIR\bigtimefm.exe"
  ; Name und Symbol der Windows-Benachrichtigungen
  WriteRegStr HKCU "Software\Classes\AppUserModelId\de.bigtimefm.app" "DisplayName" "${NAME}"
  WriteRegStr HKCU "Software\Classes\AppUserModelId\de.bigtimefm.app" "IconUri" "$INSTDIR\bigtimefm.png"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\bigtimefm.ico"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "Publisher" "BigTimeFM App"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Deinstallieren.exe"'
SectionEnd

; Update aus der App heraus (/S /RUN): danach neu starten
Function .onInstSuccess
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RUN" $1
  IfErrors +2
  Exec '"$INSTDIR\bigtimefm.exe"'
FunctionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM bigtimefm.exe /F'
  nsExec::Exec 'taskkill /IM bigtimefm-twitch.exe /F'
  Delete "$INSTDIR\bigtimefm.exe"
  Delete "$INSTDIR\bigtimefm-twitch.exe"
  Delete "$INSTDIR\bigtimefm.ico"
  Delete "$INSTDIR\bigtimefm.png"
  Delete "$INSTDIR\Deinstallieren.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\BigTimeFM.lnk"
  Delete "$DESKTOP\BigTimeFM.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "BigTimeFM"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\de.bigtimefm.app"
  DeleteRegKey HKCU "${UNINST}"
SectionEnd
