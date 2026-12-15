; Appmenu installer for Windows: installs for the current user only (no admin
; rights), like the earlier desktop app, into the same folder and with the same
; uninstall entry, so an update replaces the old WebView version.
;
; makensis -DVERSION=1.2.3 -DSRC=<folder with appmenu.exe, appmenu-cli.exe,
;          appmenu.ico> -DOUT=<setup.exe> packaging/windows/appmenu.nsi
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef SRC
  !error "SRC is required"
!endif
!ifndef OUT
  !define OUT "Appmenu_${VERSION}_x64-setup.exe"
!endif
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\Appmenu"

Name "Appmenu"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Appmenu"
InstallDirRegKey HKCU "Software\Appmenu" "InstallDir"
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Appmenu"
VIAddVersionKey "FileDescription" "Appmenu Setup"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Appmenu contributors"

!define MUI_ICON "${SRC}\appmenu.ico"
!define MUI_UNICON "${SRC}\appmenu.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\appmenu.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"

Section "Appmenu"
  SetOutPath "$INSTDIR"
  ; Left over from the WebView version: its native-beta binary.
  Delete "$INSTDIR\appmenu-native.exe"
  File "${SRC}\appmenu.exe"
  File "${SRC}\appmenu-cli.exe"
  File "${SRC}\appmenu.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Appmenu.lnk" "$INSTDIR\appmenu.exe" "" "$INSTDIR\appmenu.ico"
  WriteRegStr HKCU "Software\Appmenu" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "Appmenu"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "Publisher" "Appmenu"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\appmenu.ico"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINST}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\Appmenu.lnk"
  Delete "$INSTDIR\appmenu.exe"
  Delete "$INSTDIR\appmenu-cli.exe"
  Delete "$INSTDIR\appmenu-native.exe"
  Delete "$INSTDIR\appmenu.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINST}"
  DeleteRegKey HKCU "Software\Appmenu"
SectionEnd
