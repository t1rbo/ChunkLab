Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"

!define VERSION "0.5.0"
!define WEBVIEW "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!ifdef SMOKE
  OutFile "build\Setup-test.exe"
  !define KEY "Software\ChunkLab-Installer-Test-43f8a"
  !define STARTLINK "$INSTDIR\TestStart.lnk"
  !define DESKLINK "$INSTDIR\TestDesktop.lnk"
!else
  OutFile "ChunkLab-Setup-x64.exe"
  !define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChunkLab"
  !define STARTLINK "$SMPROGRAMS\ChunkLab.lnk"
  !define DESKLINK "$DESKTOP\ChunkLab.lnk"
!endif
Name "ChunkLab"
BrandingText "ChunkLab  ${VERSION}   •   Windows x64"
InstallDir "$LOCALAPPDATA\Programs\ChunkLab"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
ShowInstDetails nevershow
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "ChunkLab"
VIAddVersionKey "FileDescription" "Установка ChunkLab Launcher"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "ChunkLab"

!define MUI_ICON "hub\icons\icon.ico"
!define MUI_UNICON "hub\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEFINISHPAGE_BITMAP "build\wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "build\wizard.bmp"
!define MUI_WELCOMEPAGE_TITLE "Установка ChunkLab"
!define MUI_WELCOMEPAGE_TEXT "Лаунчер установится для текущего пользователя в папку$\r$\n$INSTDIR$\r$\n$\r$\nЗакройте ChunkLab перед обновлением.$\r$\n$\r$\nПри необходимости мастер загрузит Microsoft Edge WebView2. При необходимости лаунчер автоматически скачает Java 8 x64."
!insertmacro MUI_PAGE_WELCOME
!define MUI_COMPONENTSPAGE_TEXT_TOP "Выберите ярлыки для запуска ChunkLab."
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "ChunkLab установлен"
!define MUI_FINISHPAGE_TEXT "Откройте лаунчер, выберите сборку и нажмите «Установить», чтобы загрузить Minecraft."
!define MUI_FINISHPAGE_RUN "$INSTDIR\ChunkLab.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить ChunkLab"
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Удалить лаунчер и его ярлыки? Сборки Minecraft, миры, настройки и сохранённые аккаунты останутся на компьютере."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "Russian"

Function .onInit
  ${Unless} ${RunningX64}
    MessageBox MB_ICONSTOP "Для ChunkLab требуется 64-разрядная Windows." /SD IDOK
    Abort
  ${EndUnless}
  SetShellVarContext current
FunctionEnd

Section "ChunkLab Launcher" Core
  SectionIn RO
  SetRegView 32
  ReadRegStr $0 HKLM "${WEBVIEW}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "${WEBVIEW}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    !ifndef SMOKE
      InitPluginsDir
      SetOutPath "$PLUGINSDIR"
      File "build\MicrosoftEdgeWebview2Setup.exe"
      DetailPrint "Установка Microsoft Edge WebView2"
      ExecWait '"$PLUGINSDIR\MicrosoftEdgeWebview2Setup.exe" /silent /install' $1
      ${If} $1 != 0
        MessageBox MB_ICONSTOP "Не удалось установить WebView2. Проверьте подключение к интернету и повторите установку." /SD IDOK
        Abort
      ${EndIf}
    !endif
  ${EndIf}
  SetRegView 64
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "ChunkLab-Installer\ChunkLab.exe"
  !ifndef STATIC_LOADER
  File "ChunkLab-Installer\WebView2Loader.dll"
  !endif
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "ChunkLab Launcher"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "Publisher" "ChunkLab"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\ChunkLab.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
SectionEnd
Section "Ярлык в меню «Пуск»" Start
  CreateShortCut "${STARTLINK}" "$INSTDIR\ChunkLab.exe"
SectionEnd
Section "Ярлык на рабочем столе" Desktop
  CreateShortCut "${DESKLINK}" "$INSTDIR\ChunkLab.exe"
SectionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  ClearErrors
  Delete "$INSTDIR\ChunkLab.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "Закройте ChunkLab и повторите удаление." /SD IDOK
    Abort
  ${EndIf}
  Delete "${STARTLINK}"
  Delete "${DESKLINK}"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
