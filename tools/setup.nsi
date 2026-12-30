Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "x64.nsh"
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\zPlayer"
Name "zPlayer ${VERSION} (${ARCH})"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\zPlayer"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "zPlayer"
VIAddVersionKey "FileDescription" "zPlayer ${ARCH} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "zPlayer Contributors"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\zPlayer.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"

Function .onInit
!if "${ARCH}" == "arm64"
  ${Unless} ${IsNativeARM64}
!else
  ${Unless} ${IsNativeAMD64}
!endif
    MessageBox MB_ICONSTOP "This package requires Windows ${ARCH}." /SD IDOK
    Abort
  ${EndUnless}
FunctionEnd

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${STAGE}\zPlayer.exe"
  File "${STAGE}\libmpv-2.dll"
  File "${STAGE}\README.md"
  File "${STAGE}\source.zip"
  File "${STAGE}\licenses.zip"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\zPlayer.lnk" "$INSTDIR\zPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "zPlayer (${ARCH})"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\zPlayer.exe"
  WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${APPKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ReadRegStr $0 HKCU "Software\Classes\zplayer.Video\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\zPlayer.exe" "%1"'
    ExecWait '"$INSTDIR\zPlayer.exe" --unregister'
  ${EndIf}
  ClearErrors
  Delete "$INSTDIR\zPlayer.exe"
  IfErrors 0 +3
    MessageBox MB_ICONSTOP "Close zPlayer before uninstalling." /SD IDOK
    Abort
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\source.zip"
  Delete "$INSTDIR\licenses.zip"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\zPlayer.lnk"
  DeleteRegKey HKCU "${APPKEY}"
  RMDir "$INSTDIR"
SectionEnd
