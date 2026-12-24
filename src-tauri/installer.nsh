; The speech model (3.5 GB) is downloaded by the app on first launch, with progress, so the
; installer only checks there is room for the app and the model together.
!include "FileFunc.nsh"

!macro NSIS_HOOK_PREINSTALL
  ${GetRoot} "$INSTDIR" $R0
  ${DriveSpace} "$R0\" "/D=F /S=M" $R1
  ${If} $R1 < 5000
    MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "SubtitleIN needs about 5 GB free on $R0: 1 GB for the app and 3.5 GB for the speech model it downloads on first launch. $R1 MB is free. Install anyway?" /SD IDOK IDOK continue
    Abort
    continue:
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; The downloaded model. Videos, exports, project files and templates stay.
  RMDir /r "$INSTDIR\models"
!macroend
