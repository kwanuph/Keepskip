; The setup window. It replaces the wizard pages with one window that looks like the app:
; the three acrylic slabs from the loading screen, and droplet buttons that fill with ink.
;
; How it works
; - One picture covers the whole window and everything is drawn on it with GDI+.
;   It lets clicks through, so the real buttons and the check box underneath still do the work.
;   Enter, Esc, Tab and screen readers behave as usual.
; - The files are copied by a second copy of this program running with /S, which is the same path
;   a silent install takes. The window only waits for it, so the animation never stops.
; - /P (passive mode) skips this window and shows the plain progress page.
;
; Sizes are in pixels at 100% scaling. Pictures, fonts and motion.bin are in installer\setup.

!define KS_ART "${TAURIDIR}\installer\setup"

; Language numbers. The ${LANG_...} names do not exist yet when these pages are compiled
!define KS_EN 1033
!define KS_KO 1042
!define KS_JA 1041
!define KS_HANS 2052
!define KS_HANT 1028
!define KS_ES 1034
!define KS_FR 1036
!define KS_DE 1031

Var ksPassive  ; $PassiveMode and $UpdateMode as given on the command line
Var ksUpdate
Var ksDesk     ; /SHORTCUT=1 or 0, passed to the second copy
Var ksKind     ; new, update, again
Var ksStep     ; ready, busy, done, fail
Var ksWhy      ; "folder" when the files could not be written there
Var ksProc     ; Handle of the second copy
Var ksDll      ; Path of the System plugin
Var ksDark
Var ksDpi
Var ksStill    ; 1 when animations are turned off in Windows
Var ksInner
Var ksCanvas
Var ksGo
Var ksX
Var ksChange
Var ksCheck
Var ksRead     ; Hidden label with the current message, for screen readers
Var ksW
Var ksH
Var ksMem      ; Picture shown in the window
Var ksBmp
Var ksOld
Var ksLay      ; Background and text, redrawn only when they change
Var ksLayG
Var ksScene    ; The same with the slabs on top, redrawn only while they move
Var ksSceneG
Var ksSceneKey
Var ksSheet    ; Droplet frames at the size of this screen
Var ksArt
Var ksShade
Var ksEyes
Var ksMotion
Var ksFName
Var ksFText
Var ksFGo
Var ksFSmall
Var ksFPath
Var ksMid      ; Text formats: centered and left
Var ksLeft
Var ksInk
Var ksSub
Var ksNow
Var ksDt
Var ksFrom     ; Animation: first frame, last frame, start time, frame on screen
Var ksTo
Var ksT0
Var ksFrame
Var ksShow     ; How visible the button and the text are, 0 to 255
Var ksText
Var ksGoT      ; Ink in a button: time, strength, frame, blend with the next frame
Var ksGoF
Var ksGoI
Var ksGoA
Var ksGoS
Var ksGoTab
Var ksXT
Var ksXF
Var ksXI
Var ksXA
Var ksXS
Var ksXTab
Var ksHover
Var ksDown
Var ksSeen     ; When the picture was last copied to the window
Var ksKey      ; What is on screen now. When these stay the same, nothing is drawn
Var ksLayKey
Var ksChkX
Var ksChkW
Var ksChgX
Var ksChgW
Var ksPathW

; `System::Call` checks its DLL on disk and loads it again on every call. These use the copy already in memory,
; which is what makes a smooth animation possible
!macro ksCall what
  Push `${what}`
  CallInstDLL $ksDll /NOUNLOAD Call
!macroend
!define ksCall "!insertmacro ksCall"
!macro ksFree what
  Push ${what}
  CallInstDLL $ksDll /NOUNLOAD Free
!macroend
!define ksFree "!insertmacro ksFree"

!macro ksS out in
  IntOp ${out} ${in} * $ksDpi
  IntOp ${out} ${out} / 96
!macroend

; ---------------------------------------------------------------- Language

; Same rule as the app: the first language in Windows Settings that we have a translation for
!macro ksLanguage
  System::Alloc 2048
  Pop $0
  System::Call 'advapi32::RegGetValueW(p 0x80000001, w "Control Panel\International\User Profile", w "Languages", i 0x20, p 0, p r0, *i 1024 r1)i.r2'
  ${If} $2 = 0
    StrCpy $3 $0
    StrCpy $6 ""
    ${Do}
      System::Call '*$3(&w80 .r4)'
      ${IfThen} $4 == "" ${|} ${Break} ${|}
      StrCpy $5 "$4-" 3
      ${Select} $5
        ${Case} "en-"
          StrCpy $6 ${KS_EN}
        ${Case} "ko-"
          StrCpy $6 ${KS_KO}
        ${Case} "ja-"
          StrCpy $6 ${KS_JA}
        ${Case} "es-"
          StrCpy $6 ${KS_ES}
        ${Case} "fr-"
          StrCpy $6 ${KS_FR}
        ${Case} "de-"
          StrCpy $6 ${KS_DE}
        ${Case} "zh-"
          StrCpy $6 ${KS_HANS}
          StrCpy $5 $4 7
          ${IfThen} $5 == "zh-Hant" ${|} StrCpy $6 ${KS_HANT} ${|}
          ${IfThen} $4 == "zh-TW" ${|} StrCpy $6 ${KS_HANT} ${|}
          ${IfThen} $4 == "zh-HK" ${|} StrCpy $6 ${KS_HANT} ${|}
          ${IfThen} $4 == "zh-MO" ${|} StrCpy $6 ${KS_HANT} ${|}
      ${EndSelect}
      ${IfThen} $6 != "" ${|} ${Break} ${|}
      StrLen $5 $4
      IntOp $5 $5 * 2
      IntOp $3 $3 + $5
      IntOp $3 $3 + 2
    ${Loop}
    ${IfThen} $6 == "" ${|} StrCpy $6 ${KS_EN} ${|}
    StrCpy $LANGUAGE $6
  ${EndIf}
  System::Free $0
  !ifdef KS_PREVIEW
    ReadEnvStr $0 KS_LANG
    ${IfThen} $0 != "" ${|} StrCpy $LANGUAGE $0 ${|}
  !endif
!macroend

; ---------------------------------------------------------------- Everything both programs need

!macro ksFunctions un

; Reads a whole file. $0 path -> $0 address, $1 size
Function ${un}ksRead
  ${ksCall} 'kernel32::CreateFileW(w r0, i 0x80000000, i 1, p 0, i 3, i 0, p 0)p.r2'
  ${ksCall} 'kernel32::GetFileSize(p r2, p 0)i.r1'
  Push $1
  CallInstDLL $ksDll /NOUNLOAD Alloc
  Pop $0
  ${ksCall} 'kernel32::ReadFile(p r2, p r0, i r1, *i .r3, p 0)'
  ${ksCall} 'kernel32::CloseHandle(p r2)'
FunctionEnd

; Copies a picture into memory, so the file can be deleted when setup closes. $0 path, $1 width, $2 height -> $0
Function ${un}ksLoad
  ${ksCall} 'gdiplus::GdipLoadImageFromFile(w r0, *p .r3)'
  ${ksCall} 'gdiplus::GdipCreateBitmapFromScan0(i r1, i r2, i 0, i 0xE200B, p 0, *p .r4)'
  ${ksCall} 'gdiplus::GdipGetImageGraphicsContext(p r4, *p .r5)'
  ${ksCall} 'gdiplus::GdipDrawImageRectI(p r5, p r3, i 0, i 0, i r1, i r2)'
  ${ksCall} 'gdiplus::GdipDeleteGraphics(p r5)'
  ${ksCall} 'gdiplus::GdipDisposeImage(p r3)'
  StrCpy $0 $4
FunctionEnd

; A drawing surface of $0 x $1 -> $0 device context, $1 bitmap, $2 the bitmap it had before
Function ${un}ksSurface
  IntOp $1 0 - $1
  ${ksCall} '*(i 40, i r0, i r1, &i2 1, &i2 24, i 0, i 0, i 0, i 0, i 0, i 0)p.r3'
  ${ksCall} 'gdi32::CreateDIBSection(p 0, p r3, i 0, *p .r4, p 0, i 0)p.r1'
  ${ksCall} 'gdi32::CreateCompatibleDC(p 0)p.r0'
  ${ksCall} 'gdi32::SelectObject(p r0, p r1)p.r2'
  ${ksFree} $3
FunctionEnd

; Graphics object for $0, set up so that drawing uses 100% sizes -> $0
Function ${un}ksGraphics
  ${ksCall} 'gdiplus::GdipCreateFromHDC(p r0, *p .r0)'
  ${ksCall} 'gdiplus::GdipSetSmoothingMode(p r0, i 4)'
  ${ksCall} 'gdiplus::GdipSetInterpolationMode(p r0, i 6)'
  ${ksCall} 'gdiplus::GdipSetPixelOffsetMode(p r0, i 4)'
  ${ksCall} 'gdiplus::GdipSetTextRenderingHint(p r0, i 4)'
  ${ksCall} 'oleaut32::VarR4FromI4(i $ksDpi, *i .r1)'
  ${ksCall} 'gdiplus::GdipScaleWorldTransform(p r0, i r1, i r1, i 0)'
  ${ksCall} 'gdiplus::GdipScaleWorldTransform(p r0, i 0x3C2AAAAB, i 0x3C2AAAAB, i 0)' ; 1/96
FunctionEnd

; Text $0 in font $1 and color $2, in the box $3 $4 $5 $6, with format $7 on graphics $8
Function ${un}ksWrite
  ${ksCall} 'oleaut32::VarR4FromI4(i r3, *i .r3)'
  ${ksCall} 'oleaut32::VarR4FromI4(i r4, *i .r4)'
  ${ksCall} 'oleaut32::VarR4FromI4(i r5, *i .r5)'
  ${ksCall} 'oleaut32::VarR4FromI4(i r6, *i .r6)'
  ${ksCall} '*(i r3, i r4, i r5, i r6)p.r9'
  ${ksCall} 'gdiplus::GdipCreateSolidFill(i r2, *p .r2)'
  ${ksCall} 'gdiplus::GdipDrawString(p r8, w r0, i -1, p r1, p r9, p r7, p r2)'
  ${ksCall} 'gdiplus::GdipDeleteBrush(p r2)'
  ${ksFree} $9
FunctionEnd

; Width of text $0 in font $1 -> $0
Function ${un}ksWidth
  ${ksCall} '*(i 0, i 0, i 0x459C4000, i 0x42C80000)p.r3'
  ${ksCall} '*(i 0, i 0, i 0, i 0)p.r4'
  ${ksCall} 'gdiplus::GdipMeasureString(p $ksLayG, w r0, i -1, p r1, p r3, p $ksLeft, p r4, p 0, p 0)'
  ${ksCall} '*$4(i, i, i .r0, i)'
  ${ksCall} 'oleaut32::VarI4FromR4(i r0, *i .r0)'
  IntOp $0 $0 + 1
  ${ksFree} $3
  ${ksFree} $4
FunctionEnd

; Rounded box $0 $1 $2 $3 with corner diameter $4 on graphics $8. Fills it with color $5, or draws an outline when $6 is a pen width (float)
Function ${un}ksBox
  ${ksCall} 'gdiplus::GdipCreatePath(i 0, *p .r9)'
  IntOp $R0 $0 + $2
  IntOp $R0 $R0 - $4
  IntOp $R1 $1 + $3
  IntOp $R1 $R1 - $4
  ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i r0, i r1, i r4, i r4, i 0x43340000, i 0x42B40000)'
  ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i R0, i r1, i r4, i r4, i 0x43870000, i 0x42B40000)'
  ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i R0, i R1, i r4, i r4, i 0, i 0x42B40000)'
  ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i r0, i R1, i r4, i r4, i 0x42B40000, i 0x42B40000)'
  ${ksCall} 'gdiplus::GdipClosePathFigure(p r9)'
  ${If} $6 == ""
    ${ksCall} 'gdiplus::GdipCreateSolidFill(i r5, *p .R2)'
    ${ksCall} 'gdiplus::GdipFillPath(p r8, p R2, p r9)'
    ${ksCall} 'gdiplus::GdipDeleteBrush(p R2)'
  ${Else}
    ${ksCall} 'gdiplus::GdipCreatePen1(i r5, i r6, i 2, *p .R2)'
    ${ksCall} 'gdiplus::GdipDrawPath(p r8, p R2, p r9)'
    ${ksCall} 'gdiplus::GdipDeletePen(p R2)'
  ${EndIf}
  ${ksCall} 'gdiplus::GdipDeletePath(p r9)'
FunctionEnd

; Line $0 $1 to $2 $3 with round ends, color $5 and width $6 (float), on graphics $8
Function ${un}ksLine
  ${ksCall} 'gdiplus::GdipCreatePen1(i r5, i r6, i 2, *p .r9)'
  ${ksCall} 'gdiplus::GdipSetPenLineCap197819(p r9, i 2, i 2, i 2)'
  ${ksCall} 'gdiplus::GdipDrawLineI(p r8, p r9, i r0, i r1, i r2, i r3)'
  ${ksCall} 'gdiplus::GdipDeletePen(p r9)'
FunctionEnd

; Called once, before the window appears
Function ${un}ksInit
  ${IfThen} $PassiveMode = 1 ${|} Return ${|}

  InitPluginsDir
  System::Call 'kernel32::GetTickCount()' ; Unpacks the plugin
  StrCpy $ksDll "$PLUGINSDIR\System.dll"
  File "/oname=$PLUGINSDIR\art.jpg" "${KS_ART}\art.jpg"
  File "/oname=$PLUGINSDIR\eyes.png" "${KS_ART}\eyes.png"
  File "/oname=$PLUGINSDIR\motion.bin" "${KS_ART}\motion.bin"
  File "/oname=$PLUGINSDIR\name.ttf" "${KS_ART}\name.ttf"

  StrCpy $ksDark 0
  ClearErrors
  ReadRegDWORD $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Themes\Personalize" "AppsUseLightTheme"
  ${IfNot} ${Errors}
  ${AndIf} $0 = 0
    StrCpy $ksDark 1
  ${EndIf}
  !ifdef KS_PREVIEW
    ReadEnvStr $0 KS_DARK
    ${IfThen} $0 != "" ${|} StrCpy $ksDark $0 ${|}
  !endif
  ${If} $ksDark = 1
    StrCpy $ksInk 0xEEF0F4
    StrCpy $ksSub 0xB4BBC8
    File "/oname=$PLUGINSDIR\drop.jpg" "${KS_ART}\drop-dark.jpg"
    File "/oname=$PLUGINSDIR\shade.png" "${KS_ART}\shade-dark.png"
  ${Else}
    StrCpy $ksInk 0x15161A
    StrCpy $ksSub 0x454A56
    File "/oname=$PLUGINSDIR\drop.jpg" "${KS_ART}\drop-light.jpg"
    File "/oname=$PLUGINSDIR\shade.png" "${KS_ART}\shade-light.png"
  ${EndIf}

  ; Window: no frame, rounded by Windows 11, with a drop shadow on Windows 10
  ${ksCall} 'user32::GetDpiForWindow(p $HWNDPARENT)i.r0'
  ${If} $0 < 96
    ${ksCall} 'user32::GetDC(p 0)p.r1'
    ${ksCall} 'gdi32::GetDeviceCaps(p r1, i 88)i.r0'
    ${ksCall} 'user32::ReleaseDC(p 0, p r1)'
  ${EndIf}
  !ifdef KS_PREVIEW
    ReadEnvStr $1 KS_DPI
    ${IfThen} $1 != "" ${|} StrCpy $0 $1 ${|}
  !endif
  StrCpy $ksDpi $0
  !insertmacro ksS $ksW 600
  !insertmacro ksS $ksH 460
  ${ksCall} 'user32::SetDialogDpiChangeBehavior(p $HWNDPARENT, i 1, i 1)'
  ${ksCall} 'user32::GetWindowLongW(p $HWNDPARENT, i -16)i.r0'
  IntOp $0 $0 & 0xFF3FFFFF ; Caption and border off
  IntOp $0 $0 | 0x820A0000 ; Popup, clip children, system menu, minimize
  ${ksCall} 'user32::SetWindowLongW(p $HWNDPARENT, i -16, i r0)'
  ${ksCall} 'user32::GetWindowLongW(p $HWNDPARENT, i -20)i.r0'
  IntOp $0 $0 & 0xFFFFFCFE
  IntOp $0 $0 | 0x40000 ; In the taskbar
  ${ksCall} 'user32::SetWindowLongW(p $HWNDPARENT, i -20, i r0)'
  ${ksCall} 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 33, *i 2, i 4)i.r0'
  ${If} $0 <> 0
    ${ksCall} 'user32::GetClassLongW(p $HWNDPARENT, i -26)i.r0'
    IntOp $0 $0 | 0x20000
    ${ksCall} 'user32::SetClassLongW(p $HWNDPARENT, i -26, i r0)'
  ${EndIf}
  ${ksCall} 'user32::MonitorFromWindow(p $HWNDPARENT, i 2)p.r0'
  ${ksCall} '*(i 40, i, i, i, i, i, i, i, i, i)p.r9'
  ${ksCall} 'user32::GetMonitorInfoW(p r0, p r9)'
  ${ksCall} '*$9(i, i, i, i, i, i .r1, i .r2, i .r3, i .r4, i)'
  ${ksFree} $9
  IntOp $1 $1 + $3
  IntOp $1 $1 - $ksW
  IntOp $1 $1 / 2
  IntOp $2 $2 + $4
  IntOp $2 $2 - $ksH
  IntOp $2 $2 / 2
  ${ksCall} 'user32::SetWindowPos(p $HWNDPARENT, p 0, i r1, i r2, i $ksW, i $ksH, i 0x34)'

  ; Of the wizard's controls only Next, Cancel and the page placeholder are used
  ${ksCall} 'user32::GetWindow(p $HWNDPARENT, i 5)p.r1'
  ${DoWhile} $1 P<> 0
    ${ksCall} 'user32::GetDlgCtrlID(p r1)i.r2'
    ${If} $2 <> 1
    ${AndIf} $2 <> 2
      ${ksCall} 'user32::SetWindowPos(p r1, p 0, i -9000, i -9000, i 0, i 0, i 0x94)'
    ${Else}
      ${ksCall} 'user32::GetWindowLongW(p r1, i -16)i.r3'
      IntOp $3 $3 | 0x04000000
      ${ksCall} 'user32::SetWindowLongW(p r1, i -16, i r3)'
    ${EndIf}
    ${ksCall} 'user32::GetWindow(p r1, i 2)p.r1'
  ${Loop}
  GetDlgItem $ksGo $HWNDPARENT 1
  GetDlgItem $ksX $HWNDPARENT 2
  !insertmacro ksS $1 200
  !insertmacro ksS $2 318
  !insertmacro ksS $3 200
  !insertmacro ksS $4 56
  ${ksCall} 'user32::SetWindowPos(p $ksGo, p 0, i r1, i r2, i r3, i r4, i 0x14)'
  !insertmacro ksS $1 536
  !insertmacro ksS $2 16
  !insertmacro ksS $3 48
  ${ksCall} 'user32::SetWindowPos(p $ksX, p 0, i r1, i r2, i r3, i r3, i 0x14)'
  GetDlgItem $0 $HWNDPARENT 1018
  !insertmacro ksS $2 396
  !insertmacro ksS $4 52
  ${ksCall} 'user32::SetWindowPos(p r0, p 0, i 0, i r2, i $ksW, i r4, i 0x94)'

  ; Surfaces
  ${ksCall} '*(i 1, p 0, i 0, i 0)p.r1'
  ${ksCall} 'gdiplus::GdiplusStartup(*p .r2, p r1, p 0)'
  ${ksFree} $1
  StrCpy $0 $ksW
  StrCpy $1 $ksH
  Call ${un}ksSurface
  StrCpy $ksMem $0
  StrCpy $ksBmp $1
  StrCpy $ksOld $2
  StrCpy $0 $ksW
  StrCpy $1 $ksH
  Call ${un}ksSurface
  StrCpy $ksLay $0
  Call ${un}ksGraphics
  StrCpy $ksLayG $0
  StrCpy $0 $ksW
  StrCpy $1 $ksH
  Call ${un}ksSurface
  StrCpy $ksScene $0
  Call ${un}ksGraphics
  StrCpy $ksSceneG $0
  StrCpy $ksSceneKey ""

  ; Droplet frames: 15 of the button, 9 of the close button
  !insertmacro ksS $R3 244
  !insertmacro ksS $R4 86
  !insertmacro ksS $R5 68
  IntOp $0 $R3 + $R5
  IntOp $1 $R4 * 15
  Call ${un}ksSurface
  StrCpy $ksSheet $0
  ${ksCall} 'gdiplus::GdipCreateFromHDC(p r0, *p .R6)'
  ${ksCall} 'gdiplus::GdipSetInterpolationMode(p R6, i 7)'
  ${ksCall} 'gdiplus::GdipSetPixelOffsetMode(p R6, i 4)'
  ${ksCall} 'gdiplus::GdipLoadImageFromFile(w "$PLUGINSDIR\drop.jpg", *p .R7)'
  ${For} $R8 0 14
    IntOp $1 $R8 * $R4
    IntOp $2 $R8 * 156
    IntOp $2 $2 + 24
    ${ksCall} 'gdiplus::GdipDrawImageRectRectI(p R6, p R7, i 0, i r1, i R3, i R4, i 3, i r2, i 366, i 129, i 2, p 0, p 0, p 0)'
    ${If} $R8 < 9
      IntOp $1 $R8 * $R5
      IntOp $2 $R8 * 108
      IntOp $2 $2 + 3
      ${ksCall} 'gdiplus::GdipDrawImageRectRectI(p R6, p R7, i R3, i r1, i R5, i R5, i 375, i r2, i 102, i 102, i 2, p 0, p 0, p 0)'
    ${EndIf}
  ${Next}
  ${ksCall} 'gdiplus::GdipDisposeImage(p R7)'
  ${ksCall} 'gdiplus::GdipDeleteGraphics(p R6)'

  ; The three slabs. The picture has no transparency, so the rounded shape is cut out here
  ${ksCall} 'gdiplus::GdipLoadImageFromFile(w "$PLUGINSDIR\art.jpg", *p .R7)'
  ${ksCall} 'gdiplus::GdipCreateTexture(p R7, i 0, *p .R6)'
  ${ksCall} 'gdiplus::GdipCreateBitmapFromScan0(i 442, i 942, i 0, i 0xE200B, p 0, *p .s)'
  Pop $ksArt
  ${ksCall} 'gdiplus::GdipGetImageGraphicsContext(p $ksArt, *p .R5)'
  ${ksCall} 'gdiplus::GdipSetSmoothingMode(p R5, i 4)'
  ${ksCall} 'gdiplus::GdipCreatePath(i 0, *p .r9)'
  ${For} $R8 0 2
    IntOp $1 $R8 * 314
    IntOp $1 $1 + 10
    IntOp $2 $1 + 196
    ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i 10, i r1, i 98, i 98, i 0x43340000, i 0x42B40000)'
    ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i 334, i r1, i 98, i 98, i 0x43870000, i 0x42B40000)'
    ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i 334, i r2, i 98, i 98, i 0, i 0x42B40000)'
    ${ksCall} 'gdiplus::GdipAddPathArcI(p r9, i 10, i r2, i 98, i 98, i 0x42B40000, i 0x42B40000)'
    ${ksCall} 'gdiplus::GdipClosePathFigure(p r9)'
  ${Next}
  ${ksCall} 'gdiplus::GdipFillPath(p R5, p R6, p r9)'
  ${ksCall} 'gdiplus::GdipDeletePath(p r9)'
  ${ksCall} 'gdiplus::GdipDeleteGraphics(p R5)'
  ${ksCall} 'gdiplus::GdipDeleteBrush(p R6)'
  ${ksCall} 'gdiplus::GdipDisposeImage(p R7)'
  StrCpy $0 "$PLUGINSDIR\shade.png"
  StrCpy $1 450
  StrCpy $2 128
  Call ${un}ksLoad
  StrCpy $ksShade $0
  StrCpy $0 "$PLUGINSDIR\eyes.png"
  StrCpy $1 442
  StrCpy $2 314
  Call ${un}ksLoad
  StrCpy $ksEyes $0
  StrCpy $0 "$PLUGINSDIR\motion.bin"
  Call ${un}ksRead
  StrCpy $ksMotion $0

  ; Fonts, each opened from its file. Asking GDI+ for an installed font by name makes it read every font
  ; on the computer first, which can take many seconds. Japanese and Chinese use the fonts in Windows, like the app does.
  ${ksCall} 'gdiplus::GdipNewPrivateFontCollection(*p .R0)'
  StrCpy $0 "$PLUGINSDIR\name.ttf"
  Call ${un}ksRead
  ${ksCall} 'gdiplus::GdipPrivateAddMemoryFont(p R0, p r0, i r1)'
  ${ksCall} 'gdiplus::GdipCreateFontFamilyFromName(w "KsSetupname", p R0, *p .R1)'
  ${ksCall} 'gdiplus::GdipCreateFont(p R1, i 0x41F00000, i 0, i 2, *p .s)' ; 30
  Pop $ksFName
  ${Select} $LANGUAGE
    ${Case} ${KS_JA}
      StrCpy $R2 "$FONTS\YuGothM.ttc"
      StrCpy $R3 "Yu Gothic UI"
    ${Case} ${KS_HANS}
      StrCpy $R2 "$FONTS\msyh.ttc"
      StrCpy $R3 "Microsoft YaHei UI"
    ${Case} ${KS_HANT}
      StrCpy $R2 "$FONTS\msjh.ttc"
      StrCpy $R3 "Microsoft JhengHei UI"
    ${Case} ${KS_KO}
      File "/oname=$PLUGINSDIR\text.ttf" "${KS_ART}\ko5.ttf"
      StrCpy $R2 "$PLUGINSDIR\text.ttf"
      StrCpy $R3 "KsSetupko5"
    ${CaseElse}
      File "/oname=$PLUGINSDIR\text.ttf" "${KS_ART}\la5.ttf"
      StrCpy $R2 "$PLUGINSDIR\text.ttf"
      StrCpy $R3 "KsSetupla5"
  ${EndSelect}
  StrCpy $R1 0
  ${If} $LANGUAGE = ${KS_JA}
  ${OrIf} $LANGUAGE = ${KS_HANS}
  ${OrIf} $LANGUAGE = ${KS_HANT}
    ${ksCall} 'gdiplus::GdipPrivateAddFontFile(p R0, w R2)'
  ${Else}
    StrCpy $0 $R2
    Call ${un}ksRead
    ${ksCall} 'gdiplus::GdipPrivateAddMemoryFont(p R0, p r0, i r1)'
  ${EndIf}
  ${ksCall} 'gdiplus::GdipCreateFontFamilyFromName(w R3, p R0, *p .R1)'
  ${If} $R1 P= 0
    ${ksCall} 'gdiplus::GdipGetGenericFontFamilySansSerif(*p .R1)'
  ${EndIf}
  ${ksCall} 'gdiplus::GdipCreateFont(p R1, i 0x41800000, i 0, i 2, *p .s)' ; 16
  Pop $ksFText
  ${ksCall} 'gdiplus::GdipCreateFont(p R1, i 0x41900000, i 0, i 2, *p .s)' ; 18
  Pop $ksFGo
  ${ksCall} 'gdiplus::GdipCreateFont(p R1, i 0x41700000, i 0, i 2, *p .s)' ; 15
  Pop $ksFSmall
  ; The folder can contain any language, so Windows draws it
  !insertmacro ksS $0 14
  IntOp $0 0 - $0
  ${ksCall} 'gdi32::CreateFontW(i r0, i 0, i 0, i 0, i 400, i 0, i 0, i 0, i 1, i 0, i 0, i 5, i 0, w "Segoe UI")p.s'
  Pop $ksFPath
  ${ksCall} 'gdiplus::GdipStringFormatGetGenericTypographic(*p .r0)'
  ${ksCall} 'gdiplus::GdipCloneStringFormat(p r0, *p .r1)'
  ${ksCall} 'gdiplus::GdipSetStringFormatFlags(p r1, i 0x5004)'
  ${ksCall} 'gdiplus::GdipSetStringFormatLineAlign(p r1, i 1)'
  StrCpy $ksLeft $1
  ${ksCall} 'gdiplus::GdipCloneStringFormat(p r1, *p .r2)'
  ${ksCall} 'gdiplus::GdipSetStringFormatAlign(p r2, i 1)'
  StrCpy $ksMid $2

  ; When each ink frame was taken, in milliseconds
  ${ksCall} '*(i 0, i 50, i 100, i 150, i 210, i 280, i 360, i 450, i 550, i 660, i 780, i 920, i 1100, i 1400)p.s'
  Pop $ksGoTab
  ${ksCall} '*(i 0, i 60, i 120, i 190, i 280, i 400, i 600, i 1000)p.s'
  Pop $ksXTab
  StrCpy $ksGoT 0
  StrCpy $ksGoF 0
  StrCpy $ksGoI 0
  StrCpy $ksGoA 0
  StrCpy $ksXT 0
  StrCpy $ksXF 0
  StrCpy $ksXI 0
  StrCpy $ksXA 0
  StrCpy $ksShow 0
  StrCpy $ksText 0
  StrCpy $ksDown 1
  StrCpy $ksProc 0
  StrCpy $ksKey ""
  StrCpy $ksLayKey ""
  ${ksCall} 'winmm::timeBeginPeriod(i 1)'
  ${ksCall} 'user32::SystemParametersInfoW(i 0x1042, i 0, *i 1 r0, i 0)'
  StrCpy $ksStill 0
  ${IfThen} $0 = 0 ${|} StrCpy $ksStill 1 ${|}

  ; Click-through picture above everything else
  ${ksCall} 'user32::CreateWindowExW(i 0, w "STATIC", w "", i 0x5400000E, i 0, i 0, i $ksW, i $ksH, p $HWNDPARENT, p 0, p 0, p 0)p.s'
  Pop $ksCanvas
  ${ksCall} 'user32::SetWindowPos(p $ksCanvas, p 0, i 0, i 0, i 0, i 0, i 0x13)'

  ; If Windows ever clears the window, it clears to nearly the same color instead of light gray
  StrCpy $0 0xE5E9EE
  ${IfThen} $ksDark = 1 ${|} StrCpy $0 0x1A1D25 ${|}
  SetCtlColors $HWNDPARENT "" $0
  SetCtlColors $ksCanvas "" $0
FunctionEnd

; Starts the animation from frame $0 to frame $1. It can also run backwards
Function ${un}ksPlay
  StrCpy $ksFrom $0
  StrCpy $ksTo $1
  ${ksCall} 'winmm::timeGetTime()i.s'
  Pop $ksT0
  ${IfThen} $ksStill = 1 ${|} IntOp $ksT0 $ksT0 - 60000 ${|}
FunctionEnd

; Ink in one button. $0 mouse over it, $1 time, $2 strength, $3 frame, $4 times, $5 last frame -> $1 $2 $3, $6 blend
Function ${un}ksFlow
  ${If} $0 = 1
    ${IfThen} $1 = 0 ${|} StrCpy $2 255 ${|}
    IntOp $2 $2 + $ksDt
    IntOp $2 $2 + $ksDt
    ${IfThen} $2 > 255 ${|} StrCpy $2 255 ${|}
    IntOp $1 $1 + $ksDt
    ${IfThen} $ksStill = 1 ${|} StrCpy $1 9999 ${|}
  ${ElseIf} $2 > 0
    IntOp $2 $2 - $ksDt
    ${If} $2 <= 0
      StrCpy $1 0
      StrCpy $2 0
      StrCpy $3 0
    ${EndIf}
  ${EndIf}
  ${Do}
    ${If} $3 >= $5
      StrCpy $6 0
      ${Break}
    ${EndIf}
    IntOp $9 $3 * 4
    IntOp $9 $9 + $4
    ${ksCall} '*$9(i .r7, i .r8)'
    ${If} $1 < $8
      IntOp $6 $1 - $7
      IntOp $6 $6 * 255
      IntOp $7 $8 - $7
      IntOp $6 $6 / $7
      ${Break}
    ${EndIf}
    IntOp $3 $3 + 1
  ${Loop}
FunctionEnd

; Copies droplet frame $0 onto the picture with opacity $1. $R0 to $R3: x, y, width and height, $R4: x in the sheet
Function ${un}ksStamp
  ${IfThen} $1 <= 0 ${|} Return ${|}
  IntOp $2 $0 * $R3
  IntOp $3 $1 << 16
  ${ksCall} 'msimg32::AlphaBlend(p $ksMem, i R0, i R1, i R2, i R3, p $ksSheet, i R4, i r2, i R2, i R3, i r3)'
FunctionEnd

; One droplet with its ink. $4 frame, $5 blend, $6 strength, $7 pressed, $8 pressed frame, $9 visibility
Function ${un}ksDrop
  StrCpy $0 0
  StrCpy $1 $9
  Call ${un}ksStamp
  ${If} $7 = 1
    StrCpy $0 $8
    StrCpy $1 $9
    Call ${un}ksStamp
  ${ElseIf} $6 > 0
    StrCpy $0 $4
    IntOp $1 $6 * $9
    IntOp $1 $1 / 255
    Call ${un}ksStamp
    ${If} $6 = 255
    ${AndIf} $5 > 0
      IntOp $0 $4 + 1
      IntOp $1 $5 * $9
      IntOp $1 $1 / 255
      Call ${un}ksStamp
    ${EndIf}
  ${EndIf}
FunctionEnd

; Color of what is written on a droplet. It turns white once the ink has reached it. $1 time, $2 strength, $3 pressed, $4 start, $9 visibility -> $2
Function ${un}ksTint
  ${If} $ksDark = 1
    StrCpy $2 $ksInk
  ${Else}
    IntOp $1 $1 - $4
    ${IfThen} $1 < 0 ${|} StrCpy $1 0 ${|}
    ${IfThen} $1 > 255 ${|} StrCpy $1 255 ${|}
    IntOp $1 $1 * $2
    IntOp $1 $1 / 255
    ${IfThen} $3 = 1 ${|} StrCpy $1 255 ${|}
    IntOp $2 234 * $1
    IntOp $2 $2 / 255
    IntOp $2 $2 + 21
    IntOp $3 $2 << 8
    IntOp $4 $2 << 16
    IntOp $2 $2 | $3
    IntOp $2 $2 | $4
  ${EndIf}
  IntOp $3 $9 << 24
  IntOp $2 $2 | $3
FunctionEnd

; Color $2 with opacity $1 -> $2
Function ${un}ksFade
  IntOp $1 $1 << 24
  IntOp $2 $2 | $1
FunctionEnd

; The check box at $ksChkX with the label $0
Function ${un}ksTick
  Push $0
  StrCpy $8 $ksLayG
  SendMessage $ksCheck 0xF0 0 0 $R3
  StrCpy $0 $ksChkX
  StrCpy $1 412
  StrCpy $2 20
  StrCpy $3 20
  StrCpy $4 13
  StrCpy $6 ""
  ${If} $R3 = 1
    StrCpy $2 $ksInk
    StrCpy $1 $ksText
    Call ${un}ksFade
    StrCpy $5 $2
    StrCpy $1 412
    StrCpy $2 20
    Call ${un}ksBox
    StrCpy $2 0xFFFFFF
    ${IfThen} $ksDark = 1 ${|} StrCpy $2 0x14161B ${|}
    StrCpy $1 $ksText
    Call ${un}ksFade
    StrCpy $5 $2
    StrCpy $6 0x40000000
    IntOp $0 $ksChkX + 5
    StrCpy $1 422
    IntOp $2 $ksChkX + 9
    StrCpy $3 426
    Call ${un}ksLine
    IntOp $0 $ksChkX + 9
    StrCpy $1 426
    IntOp $2 $ksChkX + 15
    StrCpy $3 418
    Call ${un}ksLine
  ${Else}
    StrCpy $2 $ksSub
    IntOp $1 $ksText * 150
    IntOp $1 $1 / 255
    Call ${un}ksFade
    StrCpy $5 $2
    IntOp $0 $ksChkX + 1
    StrCpy $1 413
    StrCpy $2 18
    StrCpy $3 18
    StrCpy $4 11
    StrCpy $6 0x3FC00000
    Call ${un}ksBox
  ${EndIf}
  StrCpy $2 $ksInk
  StrCpy $1 $ksText
  Call ${un}ksFade
  Pop $0
  StrCpy $1 $ksFSmall
  IntOp $3 $ksChkX + 29
  StrCpy $4 407
  StrCpy $5 400
  StrCpy $6 30
  StrCpy $7 $ksLeft
  Call ${un}ksWrite
FunctionEnd

; Centered line $0 at the bottom
Function ${un}ksNote
  StrCpy $2 $ksSub
  StrCpy $1 $ksText
  Call ${un}ksFade
  StrCpy $1 $ksFSmall
  StrCpy $3 24
  StrCpy $4 407
  StrCpy $5 552
  StrCpy $6 30
  StrCpy $7 $ksMid
  StrCpy $8 $ksLayG
  Call ${un}ksWrite
FunctionEnd

; Background, name, message and the row at the bottom
Function ${un}ksLayer
  ${ksCall} '*(i 0, i -1, i 600, i 462)p.r0'
  ${If} $ksDark = 1
    ${ksCall} 'gdiplus::GdipCreateLineBrushFromRectI(p r0, i 0xFF20252F, i 0xFF14161B, i 1, i 0, *p .r1)'
  ${Else}
    ${ksCall} 'gdiplus::GdipCreateLineBrushFromRectI(p r0, i 0xFFDAE0E8, i 0xFFF1F2F4, i 1, i 0, *p .r1)'
  ${EndIf}
  ${ksFree} $0
  ${ksCall} 'gdiplus::GdipFillRectangleI(p $ksLayG, p r1, i -1, i -1, i 602, i 462)'
  ${ksCall} 'gdiplus::GdipDeleteBrush(p r1)'

  StrCpy $0 "${PRODUCTNAME}"
  StrCpy $1 $ksFName
  IntOp $2 $ksInk | 0xFF000000
  StrCpy $3 0
  StrCpy $4 242
  StrCpy $5 600
  StrCpy $6 40
  StrCpy $7 $ksMid
  StrCpy $8 $ksLayG
  Call ${un}ksWrite
  Call ${un}ksMessage
  StrCpy $2 $ksSub
  StrCpy $1 $ksText
  Call ${un}ksFade
  StrCpy $1 $ksFText
  StrCpy $3 24
  StrCpy $4 281
  StrCpy $5 552
  StrCpy $6 28
  StrCpy $7 $ksMid
  StrCpy $8 $ksLayG
  Call ${un}ksWrite
  Call ${un}ksRow
FunctionEnd

; Background, text and the three slabs. The last frame gets the best quality because it stays on screen
Function ${un}ksSlabs
  ${ksCall} 'gdi32::BitBlt(p $ksScene, i 0, i 0, i $ksW, i $ksH, p $ksLay, i 0, i 0, i 0xCC0020)'
  StrCpy $0 3
  ${IfThen} $ksFrame = $ksTo ${|} StrCpy $0 6 ${|}
  ${ksCall} 'gdiplus::GdipSetInterpolationMode(p $ksSceneG, i r0)'
  ; Up to seven pictures in a frame: shadow and slab, three times, and the eyes
  IntOp $R0 $ksFrame * 308
  IntOp $R0 $R0 + $ksMotion
  ${For} $R1 0 6
    ${ksCall} '*$R0(i .r0, i, i, i, i, i, i, i .r2, i .r3, i .r4, i .r5)'
    ${If} $0 < 0
      ${Break}
    ${ElseIf} $0 = 0
      StrCpy $1 $ksArt
    ${ElseIf} $0 = 1
      StrCpy $1 $ksShade
    ${Else}
      StrCpy $1 $ksEyes
    ${EndIf}
    IntOp $6 $R0 + 4
    ${ksCall} 'gdiplus::GdipDrawImagePointsRect(p $ksSceneG, p r1, p r6, i 3, i r2, i r3, i r4, i r5, i 2, p 0, p 0, p 0)'
    IntOp $R0 $R0 + 44
  ${Next}
FunctionEnd

; Copies the finished picture to the window
Function ${un}ksCopy
  StrCpy $ksSeen $ksNow
  ${ksCall} 'user32::GetDC(p $ksCanvas)p.r0'
  ${ksCall} 'gdi32::BitBlt(p r0, i 0, i 0, i $ksW, i $ksH, p $ksMem, i 0, i 0, i 0xCC0020)'
  ${ksCall} 'user32::ReleaseDC(p $ksCanvas, p r0)'
  ${ksCall} 'gdi32::SelectObject(p $ksMem, p $ksOld)'
FunctionEnd

; Puts everything together and shows it
Function ${un}ksDraw
  ${ksCall} 'gdi32::SelectObject(p $ksMem, p $ksBmp)'
  ${ksCall} 'gdi32::BitBlt(p $ksMem, i 0, i 0, i $ksW, i $ksH, p $ksScene, i 0, i 0, i 0xCC0020)'

  !insertmacro ksS $R4 244
  ${If} $ksStep != "busy"
    !insertmacro ksS $R0 526
    !insertmacro ksS $R1 6
    !insertmacro ksS $R2 68
    StrCpy $R3 $R2
    StrCpy $4 $ksXI
    StrCpy $5 $ksXA
    StrCpy $6 $ksXF
    IntOp $7 $ksXS & 4
    IntOp $7 $7 / 4
    StrCpy $8 8
    StrCpy $9 255
    Call ${un}ksDrop
  ${EndIf}
  ${If} $ksShow > 0
    !insertmacro ksS $R0 178
    !insertmacro ksS $R1 310
    StrCpy $R2 $R4
    !insertmacro ksS $R3 86
    StrCpy $R4 0
    StrCpy $4 $ksGoI
    StrCpy $5 $ksGoA
    StrCpy $6 $ksGoF
    IntOp $7 $ksGoS & 4
    IntOp $7 $7 / 4
    StrCpy $8 14
    StrCpy $9 $ksShow
    Call ${un}ksDrop
  ${EndIf}

  StrCpy $0 $ksMem
  Call ${un}ksGraphics
  StrCpy $R9 $0

  StrCpy $8 $R9
  ${If} $ksStep != "busy"
    ; Close
    StrCpy $1 $ksXT
    StrCpy $2 $ksXF
    IntOp $3 $ksXS & 4
    IntOp $3 $3 / 4
    StrCpy $4 230
    StrCpy $9 255
    Call ${un}ksTint
    StrCpy $5 $2
    StrCpy $6 0x3FE00000 ; 1.75
    StrCpy $0 555
    StrCpy $1 35
    StrCpy $2 565
    StrCpy $3 45
    Call ${un}ksLine
    StrCpy $0 565
    StrCpy $2 555
    Call ${un}ksLine
  ${EndIf}
  ${If} $ksShow > 0
    StrCpy $1 $ksGoT
    StrCpy $2 $ksGoF
    IntOp $3 $ksGoS & 4
    IntOp $3 $3 / 4
    StrCpy $4 420
    StrCpy $9 $ksShow
    Call ${un}ksTint
    ${ksCall} 'user32::GetWindowTextW(p $ksGo, w .r0, i 200)'
    StrCpy $1 $ksFGo
    StrCpy $3 200
    StrCpy $4 318
    StrCpy $5 200
    StrCpy $6 55
    StrCpy $7 $ksMid
    Call ${un}ksWrite
  ${EndIf}
  ${If} $ksStep == "busy"
    ; A short piece going back and forth. How long the copy takes is not known
    IntOp $R8 255 - $ksShow
    IntOp $R8 $R8 * $ksText
    IntOp $R8 $R8 / 255
    StrCpy $2 $ksInk
    IntOp $1 $R8 * 28
    IntOp $1 $1 / 255
    Call ${un}ksFade
    StrCpy $5 $2
    StrCpy $6 0x40800000
    StrCpy $0 222
    StrCpy $1 346
    StrCpy $2 378
    StrCpy $3 346
    Call ${un}ksLine
    IntOp $0 $ksNow - $ksT0
    IntOp $0 $0 % 1800
    ${IfThen} $0 > 900 ${|} IntOp $0 1800 - $0 ${|}
    ; Slow at both ends: 3x^2 - 2x^3
    IntOp $1 $0 * $0
    IntOp $1 $1 / 900
    IntOp $2 $0 * 2
    IntOp $2 2700 - $2
    IntOp $1 $1 * $2
    IntOp $1 $1 / 900
    IntOp $0 $1 * 108
    IntOp $0 $0 / 900
    IntOp $0 $0 + 222
    Push $0
    StrCpy $2 $ksInk
    StrCpy $1 $R8
    Call ${un}ksFade
    StrCpy $5 $2
    Pop $0
    StrCpy $1 346
    IntOp $2 $0 + 48
    StrCpy $3 346
    Call ${un}ksLine
  ${EndIf}

  ; Focus ring, only after the keyboard has been used
  SendMessage $HWNDPARENT 0x129 0 0 $0
  IntOp $0 $0 & 1
  ${If} $0 = 0
    ${ksCall} 'user32::GetFocus()p.r7'
    StrCpy $5 0x99454A56
    ${IfThen} $ksDark = 1 ${|} StrCpy $5 0x99FFFFFF ${|}
    StrCpy $6 0x40000000
    ${If} $7 P= $ksGo
    ${AndIf} $ksShow > 0
      StrCpy $0 194
      StrCpy $1 312
      StrCpy $2 212
      StrCpy $3 68
      StrCpy $4 68
      Call ${un}ksBox
    ${ElseIf} $7 P= $ksX
      StrCpy $0 530
      StrCpy $1 10
      StrCpy $2 60
      StrCpy $3 60
      StrCpy $4 60
      Call ${un}ksBox
    ${ElseIf} $7 P= $ksCheck
      IntOp $0 $ksChkX - 7
      StrCpy $1 405
      IntOp $2 $ksChkW + 14
      StrCpy $3 34
      StrCpy $4 20
      Call ${un}ksBox
    ${ElseIf} $7 P= $ksChange
      IntOp $0 $ksChgX - 3
      StrCpy $1 404
      IntOp $2 $ksChgW + 6
      StrCpy $3 36
      StrCpy $4 36
      Call ${un}ksBox
    ${EndIf}
  ${EndIf}
  ${ksCall} 'gdiplus::GdipDeleteGraphics(p R9)'

  Call ${un}ksCopy
  !ifdef KS_PREVIEW
    ${ksCall} 'user32::GetPropW(p $HWNDPARENT, w "n")i.r0'
    IntOp $0 $0 + 1
    ${ksCall} 'user32::SetPropW(p $HWNDPARENT, w "n", p r0)'
  !endif
FunctionEnd

; Runs about every 10 ms
Function ${un}ksTimer
  ${ksCall} 'winmm::timeGetTime()i.r0'
  IntOp $ksDt $0 - $ksNow
  StrCpy $ksNow $0
  ${IfThen} $ksDt < 0 ${|} StrCpy $ksDt 0 ${|}
  ${IfThen} $ksDt > 60 ${|} StrCpy $ksDt 60 ${|}

  ; Animation
  IntOp $0 $ksNow - $ksT0
  ${IfThen} $0 > 60000 ${|} StrCpy $0 60000 ${|}
  IntOp $0 $0 * 60
  IntOp $0 $0 / 1000
  ${If} $ksTo >= $ksFrom
    IntOp $ksFrame $ksFrom + $0
    ${IfThen} $ksFrame > $ksTo ${|} StrCpy $ksFrame $ksTo ${|}
  ${Else}
    IntOp $ksFrame $ksFrom - $0
    ${IfThen} $ksFrame < $ksTo ${|} StrCpy $ksFrame $ksTo ${|}
  ${EndIf}

  ${If} $ksStep == "busy"
    IntOp $ksShow $ksShow - $ksDt
    IntOp $ksShow $ksShow - $ksDt
    ${IfThen} $ksShow < 0 ${|} StrCpy $ksShow 0 ${|}
    ${If} $ksFrame = $ksTo
      ${ksCall} 'kernel32::WaitForSingleObject(p $ksProc, i 0)i.r0'
      ${IfThen} $0 = 0 ${|} Call ${un}ksFinish ${|}
    ${EndIf}
  ${ElseIf} $ksShow < 255
    IntOp $ksShow $ksShow + $ksDt
    ${IfThen} $ksShow > 255 ${|} StrCpy $ksShow 255 ${|}
  ${EndIf}
  ${If} $ksText < 255
    IntOp $ksText $ksText + $ksDt
    ${IfThen} $ksStill = 1 ${|} StrCpy $ksText 255 ${|}
    ${IfThen} $ksText > 255 ${|} StrCpy $ksText 255 ${|}
  ${EndIf}

  ; Mouse and keyboard
  ${ksCall} '*(i 0, i 0)p.r9'
  ${ksCall} 'user32::GetCursorPos(p r9)'
  ${ksCall} '*$9(i .r1, i .r2)'
  ${ksFree} $9
  ${ksCall} 'user32::WindowFromPoint(i r1, i r2)p.s'
  Pop $ksHover
  !ifdef KS_PREVIEW
    ${ksCall} 'user32::GetPropW(p $HWNDPARENT, w "ks")p.s'
    Pop $ksHover
  !endif
  SendMessage $ksGo 0xF2 0 0 $ksGoS
  SendMessage $ksX 0xF2 0 0 $ksXS
  StrCpy $0 0
  ${If} $ksHover P= $ksGo
  ${AndIf} $ksStep != "busy"
    StrCpy $0 1
  ${EndIf}
  StrCpy $1 $ksGoT
  StrCpy $2 $ksGoF
  StrCpy $3 $ksGoI
  StrCpy $4 $ksGoTab
  StrCpy $5 13
  Call ${un}ksFlow
  StrCpy $ksGoT $1
  StrCpy $ksGoF $2
  StrCpy $ksGoI $3
  StrCpy $ksGoA $6
  StrCpy $0 0
  ${IfThen} $ksHover P= $ksX ${|} StrCpy $0 1 ${|}
  StrCpy $1 $ksXT
  StrCpy $2 $ksXF
  StrCpy $3 $ksXI
  StrCpy $4 $ksXTab
  StrCpy $5 7
  Call ${un}ksFlow
  StrCpy $ksXT $1
  StrCpy $ksXF $2
  StrCpy $ksXI $3
  StrCpy $ksXA $6

  ; Draw only what changed
  SendMessage $ksCheck 0xF0 0 0 $1
  StrCpy $2 0
  ${IfThen} $ksHover P= $ksChange ${|} StrCpy $2 1 ${|}
  StrCpy $0 "$ksStep $ksText $1 $2 $INSTDIR"
  ${If} $0 != $ksLayKey
    StrCpy $ksLayKey $0
    StrCpy $ksKey ""
    StrCpy $ksSceneKey ""
    Call ${un}ksLayer
  ${EndIf}
  ${If} $ksFrame != $ksSceneKey
    StrCpy $ksSceneKey $ksFrame
    Call ${un}ksSlabs
  ${EndIf}
  ${ksCall} 'user32::GetFocus()p.r7'
  SendMessage $HWNDPARENT 0x129 0 0 $6
  StrCpy $0 "$ksFrame $ksShow $ksGoF $ksGoI $ksGoA $ksGoS $ksXF $ksXI $ksXA $ksXS $6 $7"
  ${IfThen} $ksStep == "busy" ${|} StrCpy $0 "$0 $ksNow" ${|}
  ${If} $0 != $ksKey
    StrCpy $ksKey $0
    Call ${un}ksDraw
  ${Else}
    ; Windows can erase the picture at any time, so put it back now and then
    IntOp $0 $ksNow - $ksSeen
    ${If} $0 > 250
      ${ksCall} 'gdi32::SelectObject(p $ksMem, p $ksBmp)p.s'
      Pop $ksOld
      Call ${un}ksCopy
    ${EndIf}
  ${EndIf}

  ; Dragging the background moves the window. This comes last because it waits until the button is released
  ${ksCall} 'user32::GetKeyState(i 1)i.r0'
  IntOp $0 $0 & 0x8000
  ${If} $0 = 0
    StrCpy $ksDown 0
  ${ElseIf} $ksDown = 0
    StrCpy $ksDown 1
    ${If} $ksHover P= $HWNDPARENT
    ${OrIf} $ksHover P= $ksInner
      ${ksCall} 'user32::ReleaseCapture()'
      SendMessage $HWNDPARENT 0xA1 2 0
    ${EndIf}
  ${EndIf}
FunctionEnd

; Changes to step $0
Function ${un}ksGoTo
  StrCpy $ksStep $0
  StrCpy $ksText 0
  Call ${un}ksLabels
  Call ${un}ksMessage
  SendMessage $ksRead ${WM_SETTEXT} 0 "STR:$0"
  ${If} $ksStep == "busy"
    EnableWindow $ksGo 0
    EnableWindow $ksX 0
  ${Else}
    EnableWindow $ksGo 1
    EnableWindow $ksX 1
    ${ksCall} 'user32::SetFocus(p $ksGo)'
    SendMessage $HWNDPARENT 0x401 1 0 ; Enter presses this button
  ${EndIf}
FunctionEnd

; Starts command $0 without a console window. $0 is empty when it could not start
Function ${un}ksRun
  ${ksCall} '*(i 68, p 0, p 0, p 0, i 0, i 0, i 0, i 0, i 0, i 0, i 0, i 0, i 0, p 0, p 0, p 0, p 0)p.r1'
  ${ksCall} '*(p 0, p 0, i 0, i 0)p.r2'
  ${ksCall} 'kernel32::CreateProcessW(p 0, w r0, p 0, p 0, i 0, i 0x08000000, p 0, p 0, p r1, p r2)i.r3'
  ${ksCall} '*$2(p .r4, p .r5, i, i)'
  ${ksFree} $1
  ${ksFree} $2
  StrCpy $ksProc 0
  ${If} $3 <> 0
    ${ksCall} 'kernel32::CloseHandle(p r5)'
    StrCpy $ksProc $4
  ${EndIf}
FunctionEnd

; Page with the controls that sit under the picture
Function ${un}ksOpen
  nsDialogs::Create 1018
  Pop $ksInner
  ${ksCall} 'user32::GetWindowLongW(p $ksInner, i -16)i.r3'
  IntOp $3 $3 | 0x04000000
  ${ksCall} 'user32::SetWindowLongW(p $ksInner, i -16, i r3)'
  ${NSD_CreateLabel} 0 0 1 1 ""
  Pop $ksRead
  ${NSD_CreateButton} 0 0 1 1 "$(ksChange)"
  Pop $ksChange
  ${NSD_CreateCheckBox} 0 0 1 1 ""
  Pop $ksCheck
  ShowWindow $ksChange ${SW_HIDE}
  ShowWindow $ksCheck ${SW_HIDE}
  SendMessage $HWNDPARENT ${WM_SETTEXT} 0 "STR:${PRODUCTNAME}"
FunctionEnd

; Shows control $0 at x $1 with width $2 in the bottom row
Function ${un}ksPlace
  !insertmacro ksS $1 $1
  !insertmacro ksS $2 $2
  !insertmacro ksS $3 4
  !insertmacro ksS $4 44
  ${ksCall} 'user32::SetWindowPos(p r0, p 0, i r1, i r3, i r2, i r4, i 0x54)'
FunctionEnd

Function ${un}ksLoop
  ${ksCall} 'user32::SetWindowPos(p $ksCanvas, p 0, i 0, i 0, i 0, i 0, i 0x13)'
  ${ksCall} 'winmm::timeGetTime()i.s'
  Pop $ksNow
  Call ${un}ksTimer
  SendMessage $ksCanvas 0x172 0 $ksBmp $0 ; The control repaints from the same bitmap
  ${NSD_CreateTimer} ${un}ksTimer 10
  nsDialogs::Show
FunctionEnd

; The plain progress page is only for passive mode
Function ${un}ksPassiveOnly
  ${IfThen} $PassiveMode <> 1 ${|} Abort ${|}
FunctionEnd

!macroend

; ---------------------------------------------------------------- Installer

!macro ksInstaller

; The page that asks about an existing version runs next. With both of these set it only compares versions and
; moves on, so the new version is installed over the old one. ksPage puts them back.
Function ksFirst
  StrCpy $ksPassive $PassiveMode
  StrCpy $ksUpdate $UpdateMode
  StrCpy $PassiveMode 1
  StrCpy $UpdateMode 1
  Abort
FunctionEnd

Function ksPage
  StrCpy $PassiveMode $ksPassive
  StrCpy $UpdateMode $ksUpdate
  ${IfThen} $PassiveMode = 1 ${|} Abort ${|}

  !ifdef KS_PREVIEW
    ReadEnvStr $0 KS_KIND
    ${Select} $0
      ${Case} "new"
        StrCpy $ExistingVersion ""
      ${Case} "update"
        StrCpy $ExistingVersion "0.1.3"
        StrCpy $VersionCompareResult 1
      ${Case} "again"
        StrCpy $ExistingVersion "${VERSION}"
        StrCpy $VersionCompareResult 0
    ${EndSelect}
  !endif
  StrCpy $ksKind "new"
  ${If} $ExistingVersion != ""
    StrCpy $ksKind "update"
    ${IfThen} $VersionCompareResult = 0 ${|} StrCpy $ksKind "again" ${|}
  ${EndIf}

  Call ksOpen
  ${If} $ksKind == "new"
    SendMessage $ksCheck ${WM_SETTEXT} 0 "STR:$(ksDesk)"
    SendMessage $ksCheck ${BM_SETCHECK} 1 0
    ${NSD_OnClick} $ksChange ksPick
  ${EndIf}
  Call ksLayout
  StrCpy $0 0
  StrCpy $1 48
  Call ksPlay
  StrCpy $0 "ready"
  Call ksGoTo
  Call ksLoop
FunctionEnd

; Is Keepskip open? A running program cannot be opened for writing -> $0
Function ksIsOpen
  StrCpy $0 0
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ClearErrors
    FileOpen $1 "$INSTDIR\${MAINBINARYNAME}.exe" a
    ${If} ${Errors}
      StrCpy $0 1
    ${Else}
      FileClose $1
    ${EndIf}
  ${EndIf}
  !ifdef KS_PREVIEW
    ReadEnvStr $0 KS_OPEN
  !endif
FunctionEnd

; Folder on the left, check box on the right
Function ksLayout
  StrCpy $0 0
  ${If} $ksKind == "new"
    ${IfThen} $ksStep == "" ${|} StrCpy $0 1 ${|}
    ${IfThen} $ksStep == "ready" ${|} StrCpy $0 1 ${|}
    ${IfThen} $ksWhy == "folder" ${|} StrCpy $0 1 ${|}
  ${EndIf}
  ${If} $0 = 0
    ShowWindow $ksChange ${SW_HIDE}
    ShowWindow $ksCheck ${SW_HIDE}
    Return
  ${EndIf}
  StrCpy $0 "$(ksDesk)"
  StrCpy $1 $ksFSmall
  ShowWindow $ksChange ${SW_SHOW}
  ShowWindow $ksCheck ${SW_SHOW}
  Call ksWidth
  IntOp $ksChkW $0 + 29
  IntOp $ksChkX 568 - $ksChkW
  StrCpy $0 $ksCheck
  StrCpy $1 $ksChkX
  StrCpy $2 $ksChkW
  Call ksPlace
  StrCpy $0 "$(ksChange)"
  StrCpy $1 $ksFSmall
  Call ksWidth
  IntOp $ksChgW $0 + 26
  ${ksCall} 'gdi32::SelectObject(p $ksLay, p $ksFPath)p.r8'
  StrLen $1 $INSTDIR
  ${ksCall} 'gdi32::GetTextExtentPoint32W(p $ksLay, w "$INSTDIR", i r1, @r9)'
  ${ksCall} '*$9(i .r0, i)'
  ${ksCall} 'gdi32::SelectObject(p $ksLay, p r8)'
  IntOp $0 $0 * 96
  IntOp $0 $0 / $ksDpi
  IntOp $0 $0 + 2
  IntOp $1 $ksChkX - 68
  IntOp $1 $1 - $ksChgW
  ${IfThen} $0 > $1 ${|} StrCpy $0 $1 ${|}
  StrCpy $ksPathW $0
  IntOp $ksChgX $ksPathW + 42
  StrCpy $0 $ksChange
  StrCpy $1 $ksChgX
  StrCpy $2 $ksChgW
  Call ksPlace
FunctionEnd

Function ksPick
  Pop $0
  nsDialogs::SelectFolderDialog "$(ksChange)" $INSTDIR
  Pop $0
  ${If} $0 != error
  ${AndIf} $0 != ""
    ; Always a folder of its own
    ${GetFileName} $0 $1
    ${If} $1 != "${PRODUCTNAME}"
      StrCpy $1 $0 1 -1
      ${IfThen} $1 == "\" ${|} StrCpy $0 $0 -1 ${|}
      StrCpy $0 "$0\${PRODUCTNAME}"
    ${EndIf}
    StrCpy $INSTDIR $0
    Call ksLayout
  ${EndIf}
FunctionEnd

; Text on the big button
Function ksLabels
  ${If} $ksStep == "done"
    StrCpy $0 "$(ksOpen)"
  ${ElseIf} $ksStep == "fail"
    StrCpy $0 "$(ksRetry)"
  ${ElseIf} $ksKind == "update"
    StrCpy $0 "$(ksUpdate)"
  ${ElseIf} $ksKind == "again"
    StrCpy $0 "$(ksAgain)"
  ${Else}
    StrCpy $0 "$(ksInstall)"
  ${EndIf}
  ${IfThen} $ksStep != "busy" ${|} SendMessage $ksGo ${WM_SETTEXT} 0 "STR:$0" ${|}
FunctionEnd

; Version of WebView2 on this computer -> $1. Empty when it has to be downloaded
Function ksWebView
  ReadRegStr $1 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${IfThen} $1 == "" ${|} ReadRegStr $1 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv" ${|}
  !ifdef KS_PREVIEW
    ReadEnvStr $1 KS_WEB
  !endif
FunctionEnd

; Line under the name -> $0
Function ksMessage
  ${If} $ksStep == "busy"
    StrCpy $0 "$(ksDoing)"
    ${IfThen} $ksKind == "update" ${|} StrCpy $0 "$(ksDoingUp)" ${|}
    Call ksWebView
    ${IfThen} $1 == "" ${|} StrCpy $0 "$(ksWeb)" ${|}
  ${ElseIf} $ksStep == "done"
    StrCpy $0 "$(ksDone)"
    ${IfThen} $ksKind == "update" ${|} StrCpy $0 "$(ksDoneUp)" ${|}
  ${ElseIf} $ksStep == "fail"
    StrCpy $0 "$(ksFail)"
    ${IfThen} $ksWhy == "folder" ${|} StrCpy $0 "$(ksNoFolder)" ${|}
  ${ElseIf} $ksKind == "update"
    StrCpy $0 "$ExistingVersion → ${VERSION}"
  ${Else}
    StrCpy $0 "${VERSION}"
  ${EndIf}
FunctionEnd

; Bottom row
Function ksRow
  ${If} $ksStep == "fail"
  ${AndIf} $ksWhy == ""
    Call ksWebView
    StrCpy $0 "$(ksFailWhy)"
    ${IfThen} $1 == "" ${|} StrCpy $0 "$(ksNet)" ${|}
    Call ksNote
  ${ElseIf} $ksStep == "ready"
  ${OrIf} $ksStep == "fail"
    ${If} $ksKind == "new"
      StrCpy $0 "$(ksDesk)"
      Call ksTick
      StrCpy $0 32
      StrCpy $1 $ksPathW
      StrCpy $2 0
      Call ksFolder
      ; Change
      StrCpy $2 $ksInk
      StrCpy $1 18
      ${IfThen} $ksDark = 1 ${|} StrCpy $1 30 ${|}
      ${IfThen} $ksHover P= $ksChange ${|} IntOp $1 $1 * 2 ${|}
      IntOp $1 $1 * $ksText
      IntOp $1 $1 / 255
      Call ksFade
      StrCpy $5 $2
      StrCpy $0 $ksChgX
      StrCpy $1 407
      StrCpy $2 $ksChgW
      StrCpy $3 30
      StrCpy $4 30
      StrCpy $6 ""
      Call ksBox
      StrCpy $2 $ksInk
      StrCpy $1 $ksText
      Call ksFade
      StrCpy $0 "$(ksChange)"
      StrCpy $1 $ksFSmall
      StrCpy $3 $ksChgX
      StrCpy $4 407
      StrCpy $5 $ksChgW
      StrCpy $6 30
      StrCpy $7 $ksMid
      Call ksWrite
    ${Else}
      Call ksIsOpen
      ${If} $0 = 1
        StrCpy $0 "$(ksRunning)"
        Call ksNote
      ${Else}
        StrCpy $0 40
        StrCpy $1 520
        StrCpy $2 1
        Call ksFolder
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

; The folder, shortened in the middle when it is long. $0 x, $1 width, $2 alignment: 0 left, 1 center
Function ksFolder
  !insertmacro ksS $3 $0
  IntOp $4 $0 + $1
  !insertmacro ksS $4 $4
  !insertmacro ksS $5 407
  !insertmacro ksS $6 437
  IntOp $2 $2 | 0x4924 ; One line, vertically centered, no & prefixes, path ellipsis, no clipping
  ${ksCall} '*(i r3, i r5, i r4, i r6)p.r9'
  ; Fade from the background color
  StrCpy $R0 0xEEEFF2
  ${IfThen} $ksDark = 1 ${|} StrCpy $R0 0x16181E ${|}
  StrCpy $R2 0
  ${For} $R1 0 2
    IntOp $R3 $R1 * 8
    IntOp $R4 $R0 >> $R3
    IntOp $R4 $R4 & 255
    IntOp $R5 $ksSub >> $R3
    IntOp $R5 $R5 & 255
    IntOp $R5 $R5 - $R4
    IntOp $R5 $R5 * $ksText
    IntOp $R5 $R5 / 255
    IntOp $R4 $R4 + $R5
    IntOp $R3 16 - $R3
    IntOp $R4 $R4 << $R3 ; Windows wants blue first
    IntOp $R2 $R2 | $R4
  ${Next}
  ${ksCall} 'gdi32::SetTextColor(p $ksLay, i R2)'
  ${ksCall} 'gdi32::SetBkMode(p $ksLay, i 1)'
  ${ksCall} 'gdi32::SelectObject(p $ksLay, p $ksFPath)p.R8'
  ${ksCall} 'user32::DrawTextW(p $ksLay, w "$INSTDIR", i -1, p r9, i r2)'
  ${ksCall} 'gdi32::SelectObject(p $ksLay, p R8)'
  ${ksFree} $9
FunctionEnd

; The big button was pressed
Function ksPress
  ${If} $ksStep == "done"
    Call RunMainBinary
    Quit ; Moving on would stop at an empty page that NSIS adds after the file page
  ${EndIf}
  ${If} $ksStep != "busy"
    SendMessage $ksCheck ${BM_GETCHECK} 0 0 $1
    ${IfThen} $ksKind != "new" ${|} StrCpy $1 0 ${|}
    !ifdef KS_PREVIEW
      ReadEnvStr $0 KS_CHILD
    !else
      StrCpy $0 '"$EXEPATH" /S /NCRC /SHORTCUT=$1 /D=$INSTDIR'
    !endif
    Call ksRun
    StrCpy $ksWhy ""
    StrCpy $0 "busy"
    Call ksGoTo
    Call ksLayout
    StrCpy $0 49
    StrCpy $1 91
    Call ksPlay
  ${EndIf}
  Abort ; Stay on this page
FunctionEnd

; The second copy has finished
Function ksFinish
  StrCpy $1 1
  ${If} $ksProc P<> 0
    ${ksCall} 'kernel32::GetExitCodeProcess(p $ksProc, *i .r1)'
    ${ksCall} 'kernel32::CloseHandle(p $ksProc)'
    StrCpy $ksProc 0
  ${EndIf}
  ${If} $1 = 0
    SetErrorLevel 0 ; Closing the window now is not a cancel
    StrCpy $0 "done"
    Call ksGoTo
    StrCpy $0 92
    StrCpy $1 185
  ${Else}
    ${If} $1 = 5
    ${AndIf} $ksKind == "new"
      StrCpy $ksWhy "folder"
    ${EndIf}
    StrCpy $0 "fail"
    Call ksGoTo
    Call ksLayout
    StrCpy $0 91
    StrCpy $1 49
  ${EndIf}
  Call ksPlay
FunctionEnd

!macroend

; ---------------------------------------------------------------- Uninstaller

!macro ksUninstaller

Function un.ksPage
  ${IfThen} $PassiveMode = 1 ${|} Abort ${|}
  Call un.ksOpen
  SendMessage $ksCheck ${WM_SETTEXT} 0 "STR:$(ksData)"
  ${IfThen} $DeleteAppDataCheckboxState = 1 ${|} SendMessage $ksCheck ${BM_SETCHECK} 1 0 ${|}
  Call un.ksLayout
  StrCpy $0 186
  StrCpy $1 237
  Call un.ksPlay
  StrCpy $0 "ready"
  Call un.ksGoTo
  Call un.ksLoop
FunctionEnd

Function un.ksLayout
  StrCpy $0 "$(ksData)"
  StrCpy $1 $ksFSmall
  Call un.ksWidth
  IntOp $ksChkW $0 + 29
  IntOp $ksChkX 600 - $ksChkW
  IntOp $ksChkX $ksChkX / 2
  StrCpy $0 $ksCheck
  StrCpy $1 $ksChkX
  StrCpy $2 $ksChkW
  Call un.ksPlace
FunctionEnd

Function un.ksLabels
  ${If} $ksStep == "done"
    StrCpy $0 "$(ksClose)"
  ${ElseIf} $ksStep == "fail"
    StrCpy $0 "$(ksRetry)"
  ${Else}
    StrCpy $0 "$(ksRemove)"
  ${EndIf}
  ${IfThen} $ksStep != "busy" ${|} SendMessage $ksGo ${WM_SETTEXT} 0 "STR:$0" ${|}
FunctionEnd

Function un.ksMessage
  ${If} $ksStep == "busy"
    StrCpy $0 "$(ksRemoving)"
  ${ElseIf} $ksStep == "done"
    StrCpy $0 "$(ksRemoved)"
  ${ElseIf} $ksStep == "fail"
    StrCpy $0 "$(ksRemoveFail)"
  ${Else}
    StrCpy $0 "$(ksFiles)"
  ${EndIf}
FunctionEnd

Function un.ksRow
  ${If} $ksStep == "ready"
    StrCpy $0 "$(ksData)"
    Call un.ksTick
  ${ElseIf} $ksStep == "fail"
    StrCpy $0 "$(ksFailWhy)"
    Call un.ksNote
  ${EndIf}
FunctionEnd

Function un.ksPress
  ${IfThen} $ksStep == "done" ${|} Quit ${|}
  ${If} $ksStep != "busy"
    SendMessage $ksCheck ${BM_GETCHECK} 0 0 $1
    StrCpy $2 ""
    ${IfThen} $1 = 1 ${|} StrCpy $2 "/DELETEAPPDATA " ${|}
    !ifdef KS_PREVIEW
      ReadEnvStr $0 KS_CHILD
    !else
      ${ksCall} 'kernel32::GetModuleFileNameW(p 0, w .r3, i 1024)'
      StrCpy $0 '"$3" /S $2_?=$INSTDIR'
    !endif
    Call un.ksRun
    ShowWindow $ksCheck ${SW_HIDE}
    StrCpy $0 "busy"
    Call un.ksGoTo
    StrCpy $0 238
    StrCpy $1 289
    Call un.ksPlay
  ${EndIf}
  Abort
FunctionEnd

Function un.ksFinish
  StrCpy $1 1
  ${If} $ksProc P<> 0
    ${ksCall} 'kernel32::GetExitCodeProcess(p $ksProc, *i .r1)'
    ${ksCall} 'kernel32::CloseHandle(p $ksProc)'
    StrCpy $ksProc 0
  ${EndIf}
  !ifndef KS_PREVIEW
    ${IfThen} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe" ${|} StrCpy $1 1 ${|}
  !endif
  ${If} $1 = 0
    SetErrorLevel 0 ; Closing the window now is not a cancel
    StrCpy $0 "done"
    Call un.ksGoTo
  ${Else}
    StrCpy $0 "fail"
    Call un.ksGoTo
    StrCpy $0 289
    StrCpy $1 238
    Call un.ksPlay
  ${EndIf}
FunctionEnd

!macroend

; ---------------------------------------------------------------- Shortcuts in the second copy

; The check box in the window decides about the desktop shortcut. A plain /S install still creates both
!macro NSIS_HOOK_PREINSTALL
  ClearErrors
  ${GetOptions} $InstallerArgs "/SHORTCUT=" $ksDesk
  ${IfThen} ${Errors} ${|} StrCpy $ksDesk "" ${|}
  ${IfThen} $ksDesk != "" ${|} StrCpy $NoShortcutMode 1 ${|}

  ; With /S, NSIS skips files it cannot write and still reports success. Check before anything changes
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  StrCpy $1 0
  ${For} $0 1 10
    ClearErrors
    FileOpen $2 "$INSTDIR\${MAINBINARYNAME}.exe" a
    ${IfNot} ${Errors}
      FileClose $2
      StrCpy $1 1
      ${Break}
    ${EndIf}
    Sleep 200 ; A virus scanner may be reading it
  ${Next}
  ${If} $1 = 0
    SetErrorLevel 5
    Abort
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; A full disk also goes unnoticed. The version is near the end of the file, so it shows whether all of it arrived
  !ifndef KS_PREVIEW
    GetDLLVersionLocal "${MAINBINARYSRCPATH}" $0 $1
    ClearErrors
    GetDLLVersion "$INSTDIR\${MAINBINARYNAME}.exe" $2 $3
    ${If} $2 != $0
    ${OrIf} $3 != $1
      SetErrorLevel 6
      Abort
    ${EndIf}
  !endif

  ${If} $ksDesk != ""
    StrCpy $NoShortcutMode 0
    Call CreateOrUpdateStartMenuShortcut
    ${IfThen} $ksDesk = 1 ${|} Call CreateOrUpdateDesktopShortcut ${|}
  ${EndIf}

  ; The name Windows puts on the app's notifications. Otherwise only the Start menu shortcut has it, and without that Windows shows the app's ID
  WriteRegStr HKCU "Software\Classes\AppUserModelId\${BUNDLEID}" "DisplayName" "${PRODUCTNAME}"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
!macroend

; ---------------------------------------------------------------- Pages

!define MUI_CUSTOMFUNCTION_GUIINIT ksInit
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.ksInit

!macroundef MUI_PAGE_WELCOME
!macro MUI_PAGE_WELCOME
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
  !insertmacro MUI_PAGE_INIT
  !insertmacro ksFunctions ""
  !insertmacro ksInstaller
  Page custom ksFirst
!macroend

!macroundef MUI_PAGE_DIRECTORY
!macro MUI_PAGE_DIRECTORY
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
  Page custom ksPage ksPress
!macroend

!macroundef MUI_PAGE_INSTFILES
!macro MUI_PAGE_INSTFILES
  !define MUI_PAGE_CUSTOMFUNCTION_PRE ksPassiveOnly
  !insertmacro MUI_PAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_INSTFILES
!macroend

!macroundef MUI_PAGE_FINISH
!macro MUI_PAGE_FINISH
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
!macroend

!macroundef MUI_UNPAGE_CONFIRM
!macro MUI_UNPAGE_CONFIRM
  !undef MUI_PAGE_CUSTOMFUNCTION_PRE
  !undef MUI_PAGE_CUSTOMFUNCTION_SHOW
  !undef MUI_PAGE_CUSTOMFUNCTION_LEAVE
  !insertmacro MUI_UNPAGE_INIT
  !insertmacro ksFunctions "un."
  !insertmacro ksUninstaller
  UninstPage custom un.ksPage un.ksPress
!macroend

!macroundef MUI_UNPAGE_INSTFILES
!macro MUI_UNPAGE_INSTFILES
  !define MUI_PAGE_CUSTOMFUNCTION_PRE un.ksPassiveOnly
  !insertmacro MUI_UNPAGE_INIT
  !insertmacro MUI_PAGEDECLARATION_INSTFILES
!macroend

; `displayLanguageSelector` in tauri.conf.json runs this macro in .onInit. It picks the language without asking
!macroundef MUI_LANGDLL_DISPLAY
!macro MUI_LANGDLL_DISPLAY
  !insertmacro ksLanguage
!macroend

!macroundef MUI_UNGETLANGUAGE
!macro MUI_UNGETLANGUAGE
  !insertmacro ksLanguage
!macroend
