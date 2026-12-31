; 윈도우 설치 파일. tools/build_windows.sh 가 -DVERSION, -DFILES, -DOUT 을 넘겨 부른다.
; 관리자 권한 없이 지금 사용자에게만 설치한다.
Unicode true
!include MUI2.nsh
!include LogicLib.nsh
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\sarangbang-gostop"

Name "사랑방 고스톱"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\sarangbang-gostop"
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
SetCompressor /SOLID lzma

!define MUI_ICON "sarangbang-gostop.ico"
!define MUI_UNICON "sarangbang-gostop.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\sarangbang-gostop.exe"
!define MUI_COMPONENTSPAGE_NODESC
; 게임이 받아 띄운 업데이트면 1. 진행 창만 보이고 아무것도 묻지 않은 채 설치한 뒤 게임을 다시 켠다
Var Update
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipOnUpdate
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipOnUpdate
!insertmacro MUI_PAGE_COMPONENTS
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipOnUpdate
!insertmacro MUI_PAGE_DIRECTORY
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowProgress
!insertmacro MUI_PAGE_INSTFILES
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipOnUpdate
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Korean"

Section "사랑방 고스톱 (필수)"
  SectionIn RO
  ${If} $Update = 1
    SetAutoClose true
    ; 게임이 다 꺼져 파일을 쓸 수 있을 때까지 길게는 10초 기다린다
    ${If} ${FileExists} "$INSTDIR\sarangbang-gostop.exe"
      ${For} $1 1 50
        ClearErrors
        FileOpen $0 "$INSTDIR\sarangbang-gostop.exe" a
        ${IfNot} ${Errors}
          FileClose $0
          ${Break}
        ${EndIf}
        Sleep 200
      ${Next}
    ${EndIf}
  ${EndIf}
  SetOutPath "$INSTDIR"
  File "${FILES}/sarangbang-gostop.exe"
  File "${FILES}/SDL2.dll"
  File "${FILES}/LICENSE-SDL2.txt"
  File "${FILES}/LICENSE-FreeType.txt"
  File "${FILES}/CREDITS.txt"
  File "sarangbang-gostop.ico"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\사랑방 고스톱.lnk" "$INSTDIR\sarangbang-gostop.exe" "" "$INSTDIR\sarangbang-gostop.ico"
  CreateShortcut "$DESKTOP\사랑방 고스톱.lnk" "$INSTDIR\sarangbang-gostop.exe" "" "$INSTDIR\sarangbang-gostop.ico"
  WriteRegStr HKCU "${KEY}" "DisplayName" "사랑방 고스톱"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\sarangbang-gostop.ico"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  ; 다시 설치하면서 선택을 껐으면 지워진 채로 남는다
  Delete "$SMSTARTUP\사랑방 고스톱.lnk"
  ; 탐색기가 기억해 둔 예전 아이콘을 버리고 새로 읽게 한다 (SHCNE_ASSOCCHANGED, SHCNF_FLUSH).
  ; 안 그러면 업데이트해도 작업표시줄에 예전 그림이 남는다
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
SectionEnd

Section /o "시작프로그램에 포함 (윈도우를 켜면 자동 실행)" STARTUP
  CreateShortcut "$SMSTARTUP\사랑방 고스톱.lnk" "$INSTDIR\sarangbang-gostop.exe" "" "$INSTDIR\sarangbang-gostop.ico"
SectionEnd

; 금세 끝나므로 안내를 읽을 틈을 준다
Section "-notice"
  ${If} $Update = 1
    Sleep 2000
  ${EndIf}
SectionEnd

Function SkipOnUpdate
  ${If} $Update = 1
    Abort
  ${EndIf}
FunctionEnd

Function ShowProgress
  ${If} $Update = 1
    !insertmacro MUI_HEADER_TEXT "새 버전을 설치하는 중입니다" "잠시만 기다려 주세요. 끝나면 게임이 저절로 다시 켜집니다."
    BringToFront
  ${EndIf}
FunctionEnd

Function .onInstSuccess
  ${If} $Update = 1
    Exec '"$INSTDIR\sarangbang-gostop.exe"'
  ${EndIf}
FunctionEnd

; 기본은 꺼짐. 이미 시작프로그램에 있으면 켜 두어 업데이트해도 유지되게 한다.
Function .onInit
  ; src/update.rs 의 folder() 에서 실행됐는지로 가린다. 그래서 이미 배포한 버전에서 올릴 때도 통한다
  StrCpy $Update 0
  ${If} $EXEDIR == "$LOCALAPPDATA\sarangbang-gostop\update"
    StrCpy $Update 1
  ${EndIf}
  IfFileExists "$SMSTARTUP\사랑방 고스톱.lnk" 0 done
    !insertmacro SelectSection ${STARTUP}
  done:
FunctionEnd

Section "Uninstall"
  ; 사용자가 고른 폴더일 수 있으므로 설치한 파일만 지운다
  Delete "$INSTDIR\sarangbang-gostop.exe"
  Delete "$INSTDIR\SDL2.dll"
  Delete "$INSTDIR\LICENSE-SDL2.txt"
  Delete "$INSTDIR\LICENSE-FreeType.txt"
  Delete "$INSTDIR\CREDITS.txt"
  Delete "$INSTDIR\sarangbang-gostop.ico"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\사랑방 고스톱.lnk"
  Delete "$DESKTOP\사랑방 고스톱.lnk"
  Delete "$SMSTARTUP\사랑방 고스톱.lnk"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
