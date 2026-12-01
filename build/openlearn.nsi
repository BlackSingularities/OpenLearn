; Open Learn – instalator Windows (NSIS 3, Unicode). Plik zapisany jako UTF-8 z BOM.
; makensis /DVERSION=2.0.0 /DEXE=..\target\release\OpenLearn.exe /DOUT=..\release\OpenLearn-Setup-2.0.0.exe build\openlearn.nsi
;
; Instalacja dla wszystkich użytkowników (Program Files, okno UAC), skróty w menu Start i na pulpicie,
; deinstalacja z Ustawień systemu. Tryb cichy: /S.

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel admin

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef EXE
  !define EXE "..\target\release\OpenLearn.exe"
!endif
!ifndef OUT
  !define OUT "..\release\OpenLearn-Setup-${VERSION}.exe"
!endif

!define NAME "Open Learn"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\OpenLearn"

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"

Name "${NAME}"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\${NAME}"
InstallDirRegKey HKLM "${UNKEY}" "InstallLocation"
BrandingText "Open Learn ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1045 "ProductName" "${NAME}"
VIAddVersionKey /LANG=1045 "FileDescription" "Open Learn – jak to działa (instalator)"
VIAddVersionKey /LANG=1045 "CompanyName" "BlackSingularities"
VIAddVersionKey /LANG=1045 "LegalCopyright" "© 2026 Adam Rędzikowski"
VIAddVersionKey /LANG=1045 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1045 "ProductVersion" "${VERSION}"

!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\OpenLearn.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Uruchom Open Learn"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Polish"

Function .onInit
  ${If} ${RunningX64}
    SetRegView 64
  ${Else}
    MessageBox MB_ICONSTOP "Open Learn wymaga 64-bitowego systemu Windows 10 lub nowszego."
    Abort
  ${EndIf}
FunctionEnd

Section "Open Learn"
  SetShellVarContext all
  ; zamknięcie działającej kopii przed podmianą pliku
  nsExec::Exec 'taskkill /IM OpenLearn.exe /F'
  SetOutPath "$INSTDIR"
  File "/oname=OpenLearn.exe" "${EXE}"
  WriteUninstaller "$INSTDIR\Odinstaluj.exe"
  CreateShortCut "$SMPROGRAMS\Open Learn.lnk" "$INSTDIR\OpenLearn.exe"
  CreateShortCut "$DESKTOP\Open Learn.lnk" "$INSTDIR\OpenLearn.exe"
  WriteRegStr HKLM "${UNKEY}" "DisplayName" "${NAME}"
  WriteRegStr HKLM "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNKEY}" "Publisher" "BlackSingularities"
  WriteRegStr HKLM "${UNKEY}" "DisplayIcon" "$INSTDIR\OpenLearn.exe"
  WriteRegStr HKLM "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNKEY}" "UninstallString" '"$INSTDIR\Odinstaluj.exe"'
  WriteRegStr HKLM "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Odinstaluj.exe" /S'
  WriteRegDWORD HKLM "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKLM "${UNKEY}" "EstimatedSize" $0
SectionEnd

Section "Uninstall"
  SetShellVarContext all
  SetRegView 64
  nsExec::Exec 'taskkill /IM OpenLearn.exe /F'
  Delete "$INSTDIR\OpenLearn.exe"
  Delete "$INSTDIR\Odinstaluj.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Open Learn.lnk"
  Delete "$DESKTOP\Open Learn.lnk"
  DeleteRegKey HKLM "${UNKEY}"
SectionEnd
