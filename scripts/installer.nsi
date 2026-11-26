; Terver NSIS Installer Script
; Build with: makensis installer.nsi

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "WinMessages.nsh"

; ============================================================================
; Basic Information
; ============================================================================
Name "Terver"
OutFile "terver_installer_win64.exe"
InstallDir "$PROGRAMFILES\Terver"
InstallDirRegKey HKCU "Software\Terver" ""
RequestExecutionLevel admin
ShowInstDetails show

; Version
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "Terver"
VIAddVersionKey "CompanyName" "Nypr Studioz"
VIAddVersionKey "LegalCopyright" "Nypr copyright 2026 all rights reserved"
VIAddVersionKey "FileDescription" "Minecraft Server Hosting Manager"
VIAddVersionKey "FileVersion" "1.0.0"

; ============================================================================
; MUI Settings
; ============================================================================
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; Welcome page
!insertmacro MUI_PAGE_WELCOME

; License page (Terms & Conditions)
!insertmacro MUI_PAGE_LICENSE "${NSISDIR}\Docs\License.txt"

; Custom Terms & Conditions page with explicit acceptance
Page custom ShowTOCPage LeaveTOCPage

; Directory page
!insertmacro MUI_PAGE_DIRECTORY

; Install options page
Page custom ShowOptionsPage LeaveOptionsPage

; Install page
!insertmacro MUI_PAGE_INSTFILES

; Finish page
!define MUI_FINISHPAGE_RUN "terver.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

; ============================================================================
; Variables
; ============================================================================
Var TOC_ACCEPTED
Var STARTMENU_CHECKBOX
Var DESKTOP_CHECKBOX
Var PATH_CHECKBOX
Var AUTO_START_CHECKBOX

; ============================================================================
; Terms & Conditions Page
; ============================================================================
Function ShowTOCPage
    !insertmacro MUI_HEADER_TEXT "Terms and Conditions" "Please read and accept the Terms and Conditions to continue."
    
    nsDialogs::Create 1018
    Pop $0
    
    ; License text display (read from file)
    ${NSD_CreateText} 0 0 100% 60% ""
    Pop $LICENSE_TEXT_CONTROL
    
    ; Load license text from embedded file
    ${NSD_SetText} $LICENSE_TEXT_CONTROL "$(LICENSE_FULL_TEXT)"
    ${NSD_SetStyle} $LICENSE_TEXT_CONTROL ${WS_VSCROLL} ${WS_VSCROLL} ${WS_HSCROLL}
    ${NSD_SetStyle} $LICENSE_TEXT_CONTROL ${ES_READONLY} ${ES_READONLY} ${ES_READONLY}
    
    ; Checkbox for acceptance - requires typing 'y'
    ${NSD_CreateCheckbox} 0 65% 100% 12u "I have read and accept the Terms and Conditions (type 'y' in the box below to enable)"
    Pop $TOC_CHECKBOX
    ${NSD_OnClick} $TOC_CHECKBOX OnTOCCheckbox
    
    ; Text input for explicit 'y' confirmation
    ${NSD_CreateLabel} 0 72% 100% 12u "Type 'y' here to confirm acceptance:"
    Pop $LABEL_CONFIRM
    ${NSD_CreateText} 0 78% 20% 12u ""
    Pop $CONFIRM_INPUT
    ${NSD_OnChange} $CONFIRM_INPUT OnConfirmInputChange
    
    ; Accept button (initially disabled)
    ${NSD_CreateButton} 30% 88% 40% 12u "Accept & Continue"
    Pop $ACCEPT_BUTTON
    ${NSD_Disable} $ACCEPT_BUTTON
    ${NSD_OnClick} $ACCEPT_BUTTON OnAcceptClick
    
    ; Decline button
    ${NSD_CreateButton} 70% 88% 30% 12u "Decline & Exit"
    Pop $DECLINE_BUTTON
    ${NSD_OnClick} $DECLINE_BUTTON OnDeclineClick
    
    nsDialogs::Show
FunctionEnd

Function OnTOCCheckbox
    Pop $0
    ${NSD_GetState} $0 $1
    ${If} $1 == ${BST_CHECKED}
        StrCpy $TOC_ACCEPTED 1
    ${Else}
        StrCpy $TOC_ACCEPTED 0
    ${EndIf}
    ${If} $TOC_ACCEPTED == 1
        ${If} $CONFIRM_ACCEPTED == 1
            ${NSD_Enable} $ACCEPT_BUTTON
        ${EndIf}
    ${Else}
        ${NSD_Disable} $ACCEPT_BUTTON
    ${EndIf}
FunctionEnd

Var CONFIRM_ACCEPTED
Function OnConfirmInputChange
    Pop $0
    ${NSD_GetText} $0 $1
    ${If} $1 == "y" .or. $1 == "Y"
        StrCpy $CONFIRM_ACCEPTED 1
        ${If} $TOC_ACCEPTED == 1
            ${NSD_Enable} $ACCEPT_BUTTON
        ${EndIf}
    ${Else}
        StrCpy $CONFIRM_ACCEPTED 0
        ${NSD_Disable} $ACCEPT_BUTTON
    ${EndIf}
FunctionEnd

Function OnAcceptClick
    ${If} $TOC_ACCEPTED == 1 .and. $CONFIRM_ACCEPTED == 1
        Abort
    ${Else}
        MessageBox MB_ICONWARNING "You must check the box AND type 'y' to accept the Terms and Conditions."
    ${EndIf}
FunctionEnd

Function OnDeclineClick
    MessageBox MB_YESNO|MB_ICONQUESTION "Are you sure you want to cancel the installation?" IDYES +2
    Abort
    Quit
FunctionEnd

Function LeaveTOCPage
    ${If} $TOC_ACCEPTED != 1 .or. $CONFIRM_ACCEPTED != 1
        Abort
    ${EndIf}
FunctionEnd

; ============================================================================
; Install Options Page
; ============================================================================
Function ShowOptionsPage
    !insertmacro MUI_HEADER_TEXT "Installation Options" "Choose additional installation options."
    
    nsDialogs::Create 1018
    Pop $0
    
    ${NSD_CreateCheckbox} 10% 10% 80% 12u "Create Start Menu shortcuts"
    Pop $STARTMENU_CHECKBOX
    ${NSD_Check} $STARTMENU_CHECKBOX
    
    ${NSD_CreateCheckbox} 10% 25% 80% 12u "Create Desktop shortcut"
    Pop $DESKTOP_CHECKBOX
    ${NSD_Check} $DESKTOP_CHECKBOX
    
    ${NSD_CreateCheckbox} 10% 40% 80% 12u "Add Terver to system PATH (requires admin, affects all users)"
    Pop $PATH_CHECKBOX
    ${NSD_Check} $PATH_CHECKBOX
    
    ${NSD_CreateCheckbox} 10% 55% 80% 12u "Start Terver after installation"
    Pop $AUTO_START_CHECKBOX
    
    nsDialogs::Show
FunctionEnd

Function LeaveOptionsPage
    ${NSD_GetState} $STARTMENU_CHECKBOX $0
    StrCpy $STARTMENU_CHECKBOX $0
    ${NSD_GetState} $DESKTOP_CHECKBOX $0
    StrCpy $DESKTOP_CHECKBOX $0
    ${NSD_GetState} $PATH_CHECKBOX $0
    StrCpy $PATH_CHECKBOX $0
    ${NSD_GetState} $AUTO_START_CHECKBOX $0
    StrCpy $AUTO_START_CHECKBOX $0
FunctionEnd

; ============================================================================
; Sections
; ============================================================================
Section "MainSection" SEC_MAIN
    SetOutPath $INSTDIR
    File "terver.exe"
    File "README.md"
    File "LICENSE"
    File "config.example.toml"
    
    ; Create uninstaller
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    ; Registry
    WriteRegStr HKCU "Software\Terver" "" $INSTDIR
    WriteRegStr HKCU "Software\Terver" "Version" "1.0.0"
    WriteRegStr HKCU "Software\Terver" "InstallDate" "$(GetDate)"
SectionEnd

Section "StartMenuShortcuts" SEC_STARTMENU
    ${If} $STARTMENU_CHECKBOX == ${BST_CHECKED}
        CreateDirectory "$SMPROGRAMS\Terver"
        CreateShortCut "$SMPROGRAMS\Terver\Terver.lnk" "$INSTDIR\terver.exe" "" "" 0
        CreateShortCut "$SMPROGRAMS\Terver\Uninstall.lnk" "$INSTDIR\uninstall.exe" "" "" 0
        CreateShortCut "$SMPROGRAMS\Terver\Config Folder.lnk" "$APPDATA\terver" "" "" 0
        CreateShortCut "$SMPROGRAMS\Terver\Servers Folder.lnk" "$INSTDIR\servers" "" "" 0
    ${EndIf}
SectionEnd

Section "DesktopShortcut" SEC_DESKTOP
    ${If} $DESKTOP_CHECKBOX == ${BST_CHECKED}
        CreateShortCut "$DESKTOP\Terver.lnk" "$INSTDIR\terver.exe" "" "" 0
    ${EndIf}
SectionEnd

Section "AddToPATH" SEC_PATH
    ${If} $PATH_CHECKBOX == ${BST_CHECKED}
        ; System PATH (requires admin)
        ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
        StrCpy $1 $INSTDIR
        ${IfNot} $0 $1 ""
            StrCpy $0 "$0;$1"
            WriteRegStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" $0
            SendMessage ${HWND_BROADCAST} ${WM_WININICHANGE} 0 "STR:Environment"
        ${EndIf}
    ${EndIf}
SectionEnd

Section -PostInstall
    ; Start Terver if requested
    ${If} $AUTO_START_CHECKBOX == ${BST_CHECKED}
        Exec '"$INSTDIR\terver.exe"'
    ${EndIf}
SectionEnd

; ============================================================================
; Uninstaller
; ============================================================================
Section Uninstall
    ; Remove from PATH
    ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path"
    StrCpy $1 $INSTDIR
    ${If} $0 $1 ""
        StrCpy $0 $0 $1 ""
        StrCpy $0 $0 ";" 0
        WriteRegStr HKLM "SYSTEM\CurrentControlSet\Control\Session Manager\Environment" "Path" $0
        SendMessage ${HWND_BROADCAST} ${WM_WININICHANGE} 0 "STR:Environment"
    ${EndIf}
    
    ; Remove shortcuts
    Delete "$SMPROGRAMS\Terver\*.*"
    RMDir "$SMPROGRAMS\Terver"
    Delete "$DESKTOP\Terver.lnk"
    
    ; Remove files (but keep user config and servers)
    Delete "$INSTDIR\terver.exe"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\config.example.toml"
    Delete "$INSTDIR\uninstall.exe"
    RMDir $INSTDIR
    
    ; Registry
    DeleteRegKey HKCU "Software\Terver"
SectionEnd

; ============================================================================
; Helper Functions
; ============================================================================
Function .onInit
    ; Load full license text for custom TOC page
    StrCpy $LICENSE_FULL_TEXT ""
    FileOpen $0 "$EXEDIR\LICENSE" r
    ${While} 1
        FileRead $0 $1
        ${If} $1 == ""
            Break
        ${EndIf}
        StrCpy $LICENSE_FULL_TEXT "$LICENSE_FULL_TEXT$1$\r$\n"
    ${EndWhile}
    FileClose $0
FunctionEnd

Function GetDate
    Push $0
    Push $1
    Push $2
    Push $3
    System::Call 'kernel32::GetLocalTime(sr0)'
    Pop $0
    StrCpy $1 $0 2 6   ; Year
    StrCpy $2 $0 2 0   ; Month
    StrCpy $3 $0 2 3   ; Day
    StrCpy $0 "$1-$2-$3"
    Pop $3
    Pop $2
    Pop $1
    Exch $0
FunctionEnd

; ============================================================================
; Languages
; ============================================================================
!insertmacro MUI_LANGUAGE "English"

; ============================================================================
; License Text (embedded for MUI_PAGE_LICENSE)
; ============================================================================
; Create a temporary license file for the standard license page
; The actual TOC is handled by our custom page