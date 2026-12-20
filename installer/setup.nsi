Unicode true
Target amd64-unicode
!include "MUI2.nsh"
!include "LogicLib.nsh"
!define VERSION "1.0.20.12.26.4.beta"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\NATI.Archiver"
!define CLASS "Software\Classes\NATI.Archive"
!define EXT "Software\Classes\.nati"
Name "NATI"
OutFile "NATI-Setup-${VERSION}-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\NATI"
InstallDirRegKey HKCU "${ARP}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
CRCCheck on
ManifestDPIAware true
BrandingText "NATI   /   ${VERSION}"
VIProductVersion "1.0.13716.4"
VIAddVersionKey /LANG=1049 "ProductName" "NATI"
VIAddVersionKey /LANG=1049 "CompanyName" "SlavTim998"
VIAddVersionKey /LANG=1049 "FileDescription" "Установка NATI для Windows x64"
VIAddVersionKey /LANG=1049 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1049 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1049 "LegalCopyright" "NATI • 2026"
!define MUI_ICON "NATI.ico"
!define MUI_UNICON "NATI.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "wizard.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "wizard.bmp"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Установка NATI"
!define MUI_WELCOMEPAGE_TEXT "Архиватор для Windows 10 и 11 x64$\r$\nВерсия ${VERSION}$\r$\n$\r$\nМастер установит NATI для текущего пользователя. Вы сможете выбрать папку, создать ярлык и настроить открытие файлов .nati.$\r$\n$\r$\nПеред обновлением закройте NATI."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\NATI.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить NATI"
!define MUI_FINISHPAGE_LINK "Страница проекта на GitHub"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/SlavTim998/NATI"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "Russian"

Section "NATI и ярлык в меню «Пуск»" Core
  SectionIn RO
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  ${If} $0 != ""
  ${AndIf} $0 != "$INSTDIR"
    MessageBox MB_OK|MB_ICONSTOP "Для смены папки удалите предыдущую установку NATI через параметры Windows." /SD IDOK
    Abort
  ${EndIf}
  ${If} $0 == ""
    IfFileExists "$INSTDIR\NATI.exe" conflict
    IfFileExists "$INSTDIR\Uninstall-NATI.exe" conflict
    IfFileExists "$INSTDIR\NATI-Help.txt" conflict
    IfFileExists "$INSTDIR\NATI-Licenses.txt" conflict
    Goto install
    conflict:
    MessageBox MB_OK|MB_ICONSTOP "В этой папке уже есть файлы с такими именами. Выберите другую папку." /SD IDOK
    Abort
  ${EndIf}
  install:
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "NATI.exe"
  File "NATI-Help.txt"
  File /oname=NATI-Licenses.txt "THIRD-PARTY.txt"
  WriteUninstaller "$INSTDIR\Uninstall-NATI.exe"
  WriteRegStr HKCU "${ARP}" "DisplayName" "NATI — архиватор (x64)"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ARP}" "Publisher" "SlavTim998"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "URLInfoAbout" "https://github.com/SlavTim998/NATI"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\NATI.exe,0"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall-NATI.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  CreateDirectory "$SMPROGRAMS\NATI"
  CreateShortcut "$SMPROGRAMS\NATI\NATI.lnk" "$INSTDIR\NATI.exe"
  CreateShortcut "$SMPROGRAMS\NATI\Справка NATI.lnk" "$INSTDIR\NATI-Help.txt"
SectionEnd
Section "Ярлык на рабочем столе" Desktop
  CreateShortcut "$DESKTOP\NATI.lnk" "$INSTDIR\NATI.exe"
  WriteRegDWORD HKCU "${ARP}" "DesktopShortcut" 1
SectionEnd
Section "Открывать архивы .nati в NATI" Associate
  WriteRegStr HKCU "${CLASS}" "" "Архив NATI"
  WriteRegStr HKCU "${CLASS}\DefaultIcon" "" '"$INSTDIR\NATI.exe",0'
  WriteRegStr HKCU "${CLASS}\shell\open\command" "" '"$INSTDIR\NATI.exe" "%1"'
  WriteRegStr HKCU "${EXT}\OpenWithProgids" "NATI.Archive" ""
  ReadRegStr $1 HKCR ".nati" ""
  ${If} $1 == ""
    WriteRegStr HKCU "${EXT}" "" "NATI.Archive"
  ${EndIf}
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
!insertmacro MUI_DESCRIPTION_TEXT ${Core} "Программа, справка и лицензии зависимостей."
!insertmacro MUI_DESCRIPTION_TEXT ${Desktop} "Запуск NATI с рабочего стола."
!insertmacro MUI_DESCRIPTION_TEXT ${Associate} "Добавить NATI в меню «Открыть с помощью». Если приложение ещё не назначено, предложить NATI для открытия .nati."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  StrCmp $0 "$INSTDIR" +2
  Abort
  ClearErrors
  Delete "$INSTDIR\NATI.exe"
  IfFileExists "$INSTDIR\NATI.exe" 0 removed
  MessageBox MB_OK|MB_ICONSTOP "Закройте NATI и повторите удаление." /SD IDOK
  Abort
  removed:
  ReadRegDWORD $0 HKCU "${ARP}" "DesktopShortcut"
  StrCmp $0 1 0 +2
  Delete "$DESKTOP\NATI.lnk"
  Delete "$SMPROGRAMS\NATI\NATI.lnk"
  Delete "$SMPROGRAMS\NATI\Справка NATI.lnk"
  RMDir "$SMPROGRAMS\NATI"
  ReadRegStr $0 HKCU "${CLASS}\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\NATI.exe" "%1"'
    ReadRegStr $1 HKCU "${EXT}" ""
    StrCmp $1 "NATI.Archive" 0 +2
    DeleteRegValue HKCU "${EXT}" ""
    DeleteRegValue HKCU "${EXT}\OpenWithProgids" "NATI.Archive"
    DeleteRegKey /ifempty HKCU "${EXT}\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "${EXT}"
    DeleteRegKey HKCU "${CLASS}"
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  ${EndIf}
  DeleteRegKey HKCU "${ARP}"
  Delete "$INSTDIR\NATI-Help.txt"
  Delete "$INSTDIR\NATI-Licenses.txt"
  Delete "$INSTDIR\Uninstall-NATI.exe"
  RMDir "$INSTDIR"
SectionEnd
