; UI Builder のインストーラー。installer\build.ps1 からビルドする。
Unicode true
!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!define APP "UI Builder"
!define EXE "UI_Builder.exe"
!define MENU "$SMPROGRAMS\UI_BUILDER"
!define PROGID "UIBuilder.Project"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\UIBuilder"

Name "${APP}"
OutFile "..\dist\UI_Builder_Setup_${VERSION}.exe"
; 管理者権限なしで、使っているユーザーだけにインストールする
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\UI Builder"
InstallDirRegKey HKCU "Software\UIBuilder" "InstallDir"
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=0 "ProductName" "${APP}"
VIAddVersionKey /LANG=0 "FileDescription" "${APP} セットアップ"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "LegalCopyright" "Copyright (c) 2026, fu3nori"

!include "MUI2.nsh"
!include "FileFunc.nsh"
!define MUI_ICON "..\src\icon.ico"
!define MUI_UNICON "..\src\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Japanese"

; 起動中の exe は書き換えられないので、終了してもらう
!macro WAIT_CLOSED
  ClearErrors
  ${If} ${FileExists} "$INSTDIR\${EXE}"
    ${Do}
      ClearErrors
      FileOpen $0 "$INSTDIR\${EXE}" a
      ${IfNot} ${Errors}
        FileClose $0
        ${Break}
      ${EndIf}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP} が起動中です。終了してから「再試行」を押してください。" /SD IDCANCEL IDRETRY +3
      SetErrorLevel 2
      Quit
    ${Loop}
  ${EndIf}
!macroend

!macro REFRESH_ICONS
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

Section "Install"
  !insertmacro WAIT_CLOSED
  SetOutPath "$INSTDIR"
  File "..\dist\${EXE}"
  File "..\readme.txt"
  File "..\LICENSE.txt"
  File "..\THIRD_PARTY_LICENSES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}"
  CreateDirectory "${MENU}"
  CreateShortcut "${MENU}\${APP}.lnk" "$INSTDIR\${EXE}"
  CreateShortcut "${MENU}\readme.lnk" "$INSTDIR\readme.txt"
  ; 0.1.0 がスタートメニュー直下に作ったショートカットを片付ける
  Delete "$SMPROGRAMS\${APP}.lnk"

  ; .wbb の関連付け
  WriteRegStr HKCU "Software\Classes\${PROGID}" "" "UI Builder プロジェクト"
  WriteRegStr HKCU "Software\Classes\${PROGID}\DefaultIcon" "" "$INSTDIR\${EXE},0"
  WriteRegStr HKCU "Software\Classes\${PROGID}\shell\open\command" "" '"$INSTDIR\${EXE}" "%1"'
  WriteRegStr HKCU "Software\Classes\.wbb" "" "${PROGID}"
  WriteRegNone HKCU "Software\Classes\.wbb\OpenWithProgids" "${PROGID}"
  WriteRegStr HKCU "Software\Classes\Applications\${EXE}\shell\open\command" "" '"$INSTDIR\${EXE}" "%1"'

  ; 「アプリと機能」への登録
  WriteRegStr HKCU "Software\UIBuilder" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "fu3nori"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNKEY}" "EstimatedSize" $0
  !insertmacro REFRESH_ICONS
SectionEnd

Section "Uninstall"
  !insertmacro WAIT_CLOSED
  ; 自分が入れたファイルだけを消す。利用者のファイルがあればフォルダーは残る
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\readme.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD_PARTY_LICENSES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$DESKTOP\${APP}.lnk"
  Delete "${MENU}\${APP}.lnk"
  Delete "${MENU}\readme.lnk"
  RMDir "${MENU}"

  ReadRegStr $0 HKCU "Software\Classes\.wbb" ""
  ${If} $0 == "${PROGID}"
    DeleteRegValue HKCU "Software\Classes\.wbb" ""
  ${EndIf}
  DeleteRegValue HKCU "Software\Classes\.wbb\OpenWithProgids" "${PROGID}"
  DeleteRegKey /ifempty HKCU "Software\Classes\.wbb\OpenWithProgids"
  DeleteRegKey /ifempty HKCU "Software\Classes\.wbb"
  DeleteRegKey HKCU "Software\Classes\${PROGID}"
  DeleteRegKey HKCU "Software\Classes\Applications\${EXE}"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "Software\UIBuilder"
  !insertmacro REFRESH_ICONS
SectionEnd
