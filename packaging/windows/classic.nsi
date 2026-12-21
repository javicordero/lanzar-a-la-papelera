; Build on Linux: makensis packaging/windows/classic.nsi
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!define VERSION "0.1.0"
!define BIN "../../target/x86_64-pc-windows-gnu/release"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ThrowToTrash"
Name "Throw to Trash"
OutFile "../out/ThrowToTrash-${VERSION}-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\lanzar-a-la-papelera"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "throw-trash.ico"
!define MUI_UNICON "throw-trash.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\throw-trash.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "--demo"
!define MUI_FINISHPAGE_RUN_TEXT "$(TryDemo)"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
LangString TryDemo ${LANG_ENGLISH} "Try a throw without moving any files"
LangString TryDemo ${LANG_SPANISH} "Probar un lanzamiento sin mover archivos"
LangString RegError ${LANG_ENGLISH} "Explorer registration failed. Check your Windows settings."
LangString RegError ${LANG_SPANISH} "No se pudo registrar la extensión del Explorador. Revisa la configuración de Windows."
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Windows x64 required."
    Abort
  ${EndIf}
  !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd
Section
  SetRegView 64
  SetOutPath "$INSTDIR"
  File "${BIN}/throw-trash.exe"
  File /oname=throw-trash-shell.dll "${BIN}/throw_trash_shell.dll"
  File "../../LICENSE"
  File "../out/THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Throw to Trash"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "Publisher" "Javier Cordero"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\throw-trash.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  StrCpy $0 1
  ExecWait '"$WINDIR\Sysnative\regsvr32.exe" /s "$INSTDIR\throw-trash-shell.dll"' $0
  ${If} ${Errors}
  ${OrIf} $0 != 0
    MessageBox MB_ICONSTOP "$(RegError)"
    Abort
  ${EndIf}
  CreateShortcut "$SMPROGRAMS\Throw to Trash (Demo).lnk" "$INSTDIR\throw-trash.exe" "--demo"
SectionEnd
Section "Uninstall"
  SetRegView 64
  ExecWait '"$WINDIR\Sysnative\regsvr32.exe" /s /u "$INSTDIR\throw-trash-shell.dll"' $0
  ${If} ${Errors}
  ${OrIf} $0 != 0
    MessageBox MB_ICONSTOP "$(RegError)"
    Abort
  ${EndIf}
  DeleteRegKey HKCU "${KEY}"
  Delete "$SMPROGRAMS\Throw to Trash (Demo).lnk"
  Delete "$INSTDIR\throw-trash.exe"
  Delete "$INSTDIR\throw-trash-shell.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
