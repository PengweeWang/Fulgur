; Fulgur Viewer NSIS installer script
; ====================================
; Build with: makensis installer.nsi
; Requires NSIS from: C:\Program Files (x86)\NSIS
!include "MUI2.nsh"
!include "FileFunc.nsh"

; -----------------------------------------
; General settings
; -----------------------------------------

Name "Fulgur Viewer"
OutFile "Fulgur_Viewer_Setup.exe"
InstallDir "$PROGRAMFILES\Fulgur Viewer"
RequestExecutionLevel admin

; Get version info from the exe
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "Fulgur Viewer"
VIAddVersionKey "FileVersion" "1.0.0"
VIAddVersionKey "LegalCopyright" ""
VIAddVersionKey "FileDescription" "Fulgur Viewer Image Viewer"

; -----------------------------------------
; Interface settings
; -----------------------------------------

!define MUI_ABORTWARNING
!define MUI_ICON "logo.ico"
!define MUI_UNICON "logo.ico"
; Do NOT define MUI_WELCOMEFINISHPAGE_BITMAP / MUI_HEADERIMAGE_BITMAP
; when no image is available - empty values cause a compile error.

; -----------------------------------------
; Pages
; -----------------------------------------

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; -----------------------------------------
; Languages
; -----------------------------------------

!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

; -----------------------------------------
; Install section
; -----------------------------------------

Section "Install" SecInstall
    SetOutPath "$INSTDIR"

    ; --- main executable and dependencies ---
    File "target\release\fulgur.exe"
    File "target\release\dav1d.dll"
    File "logo.ico"

    ; --- file type registration -------------------------------------------
    ; Register supported image extensions to be opened with Fulgur Viewer.
    ; Use the system's default image icon (imageres.dll,-70) for all types.
    ; We register: .png .jpg .jpeg .gif .webp .bmp .tiff .tif .ico .avif .svg

    ; 1. Register the application in the Windows "Default Apps" system.
    ;    This makes Fulgur appear in Settings > Default Apps and in the
    ;    "Open with" list for every supported image type.
    WriteRegStr HKLM "Software\RegisteredApplications" \
        "Fulgur Viewer" "Software\FulgurViewer\Capabilities"

    ; 2. Declare application capabilities (display name + file associations).
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities" \
        "ApplicationName" "Fulgur Viewer"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities" \
        "ApplicationDescription" "A fast image viewer based on egui, supporting PNG/JPEG/GIF/WebP/BMP/TIFF/ICO/AVIF/SVG"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".png"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".jpg"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".jpeg" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".gif"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".webp" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".bmp"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".tiff" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".tif"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".ico"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".avif" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".svg"  "FulgurViewer.Image"
    WriteRegStr HKLM "Software\FulgurViewer\Capabilities\FileAssociations" \
        ".svgz" "FulgurViewer.Image"

    ; 3. Per-class ProgID entries (so "Open with" -> Fulgur Viewer works).
    WriteRegStr HKLM "Software\Classes\.png"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.jpg"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.jpeg"        "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.gif"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.webp"        "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.bmp"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.tiff"        "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.tif"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.ico"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.avif"        "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.svg"         "" "FulgurViewer.Image"
    WriteRegStr HKLM "Software\Classes\.svgz"        "" "FulgurViewer.Image"

    ; 4. Also register under Applications\fulgur.exe so that right-click
    ;    "Open with" -> "Choose another app" lists Fulgur Viewer even
    ;    when no ProgID has been assigned yet.
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe" \
        "" "Fulgur Viewer"
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\shell\open\command" \
        "" "$\"$INSTDIR\fulgur.exe$\" $\"%1$\""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\DefaultIcon" \
        "" "%SystemRoot%\System32\imageres.dll,-70"
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".png" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".jpg" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".jpeg" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".gif" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".webp" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".bmp" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".tiff" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".tif" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".ico" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".avif" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".svg" ""
    WriteRegStr HKLM "Software\Classes\Applications\fulgur.exe\SupportedTypes" \
        ".svgz" ""

    ; 5. ProgID definition + open command.
    WriteRegStr HKLM "Software\Classes\FulgurViewer.Image" \
        "" "Fulgur Viewer Image"
    WriteRegStr HKLM "Software\Classes\FulgurViewer.Image\DefaultIcon" \
        "" "%SystemRoot%\System32\imageres.dll,-70"
    WriteRegStr HKLM "Software\Classes\FulgurViewer.Image\shell\open\command" \
        "" "$\"$INSTDIR\fulgur.exe$\" $\"%1$\""

    ; --- shortcuts ---
    CreateDirectory "$SMPROGRAMS\Fulgur Viewer"
    CreateShortCut "$SMPROGRAMS\Fulgur Viewer\Fulgur Viewer.lnk"   "$INSTDIR\fulgur.exe" "" "$INSTDIR\logo.ico" 0
    CreateShortCut "$SMPROGRAMS\Fulgur Viewer\Uninstall Fulgur Viewer.lnk" "$INSTDIR\uninst.exe" "" "" 0
    CreateShortCut "$DESKTOP\Fulgur Viewer.lnk"                     "$INSTDIR\fulgur.exe" "" "$INSTDIR\logo.ico" 0

    ; --- uninstaller ---
    WriteUninstaller "$INSTDIR\uninst.exe"

    ; --- add/remove programs entry ---
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "DisplayName" "Fulgur Viewer"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "UninstallString" "$INSTDIR\uninst.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "DisplayIcon" "$INSTDIR\fulgur.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "Publisher" "Fulgur"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer" \
        "NoRepair" 1

    ; --- refresh shell icons ---
    System::Call 'shell32.dll::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'
SectionEnd

; -----------------------------------------
; Uninstall section
; -----------------------------------------

Section "Uninstall"
    ; --- remove files ---
    Delete "$INSTDIR\fulgur.exe"
    Delete "$INSTDIR\logo.ico"
    Delete "$INSTDIR\uninst.exe"
    RMDir "$INSTDIR"

    ; --- remove shortcuts ---
    Delete "$SMPROGRAMS\Fulgur Viewer\Fulgur Viewer.lnk"
    Delete "$SMPROGRAMS\Fulgur Viewer\Uninstall Fulgur Viewer.lnk"
    RMDir "$SMPROGRAMS\Fulgur Viewer"
    Delete "$DESKTOP\Fulgur Viewer.lnk"

    ; --- remove file type registrations ---
    DeleteRegKey HKLM "Software\Classes\.png"
    DeleteRegKey HKLM "Software\Classes\.jpg"
    DeleteRegKey HKLM "Software\Classes\.jpeg"
    DeleteRegKey HKLM "Software\Classes\.gif"
    DeleteRegKey HKLM "Software\Classes\.webp"
    DeleteRegKey HKLM "Software\Classes\.bmp"
    DeleteRegKey HKLM "Software\Classes\.tiff"
    DeleteRegKey HKLM "Software\Classes\.tif"
    DeleteRegKey HKLM "Software\Classes\.ico"
    DeleteRegKey HKLM "Software\Classes\.avif"
    DeleteRegKey HKLM "Software\Classes\.svg"
    DeleteRegKey HKLM "Software\Classes\.svgz"
    DeleteRegKey HKLM "Software\Classes\FulgurViewer.Image"
    DeleteRegKey HKLM "Software\Classes\Applications\fulgur.exe"
    DeleteRegValue HKLM "Software\RegisteredApplications" "Fulgur Viewer"
    DeleteRegKey HKLM "Software\FulgurViewer"

    ; --- remove add/remove programs entry ---
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\FulgurViewer"

    ; --- refresh shell icons ---
    System::Call 'shell32.dll::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'
SectionEnd
