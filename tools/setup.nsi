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

LangString InUse ${LANG_ENGLISH} "Close zPlayer and check write access before continuing."
LangString InUse ${LANG_SIMPCHINESE} "请先关闭 zPlayer，并确认可以写入安装目录。"
LangString InUse ${LANG_TRADCHINESE} "請先關閉 zPlayer，並確認可以寫入安裝目錄。"

; Probe both binaries before overwriting or unregistering either one.
!macro CheckWritable NAME
  ${If} ${FileExists} "$INSTDIR\${NAME}"
    System::Call 'kernel32::CreateFileW(w "$INSTDIR\${NAME}", i 0xc0000000, i 0, p 0, i 3, i 0, p 0) p.r0'
    ${If} $0 == -1
      MessageBox MB_ICONSTOP "$(InUse)" /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r0)'
  ${EndIf}
!macroend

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
  !insertmacro CheckWritable "zPlayer.exe"
  !insertmacro CheckWritable "libmpv-2.dll"
  SetOutPath "$INSTDIR"
  File "${STAGE}\zPlayer.exe"
  File "${STAGE}\libmpv-2.dll"
  File "${STAGE}\README.md"
  File "${STAGE}\source.zip"
  File "${STAGE}\licenses.zip"
  ReadRegStr $0 HKCU "Software\Classes\zplayer.Video\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\zPlayer.exe" "%1"'
    ExecWait '"$INSTDIR\zPlayer.exe" --refresh-icons' $1
  ${EndIf}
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
  !insertmacro CheckWritable "zPlayer.exe"
  !insertmacro CheckWritable "libmpv-2.dll"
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
