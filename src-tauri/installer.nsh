; The speech models sit in a "models" folder beside the installer and are copied once.
!include "FileFunc.nsh"

!macro NSIS_HOOK_PREINSTALL
  ${If} ${FileExists} "$EXEDIR\models\manifest.json"
    ; Megabytes of the models folder, and megabytes free where the app goes.
    ${GetSize} "$EXEDIR\models" "/S=0M" $R0 $R1 $R2
    ${GetRoot} "$INSTDIR" $R3
    ${DriveSpace} "$R3\" "/D=F /S=M" $R4
    IntOp $R5 $R0 + 2000
    ${If} $R4 < $R5
      MessageBox MB_OK|MB_ICONSTOP "There isn't enough free space on $R3. About $R5 MB is needed and $R4 MB is free. Free some space, then run the installer again." /SD IDOK
      Abort
    ${EndIf}
  ${ElseIfNot} ${FileExists} "$INSTDIR\models\manifest.json"
    MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "The models folder isn't beside the installer, so Autocaption won't be able to transcribe. Put the models folder next to this installer and run it again. Install anyway?" /SD IDOK IDOK continue
    Abort
    continue:
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$EXEDIR\models\manifest.json"
    DetailPrint "Copying the speech models. This takes a few minutes."
    CreateDirectory "$INSTDIR\models"
    CopyFiles /SILENT "$EXEDIR\models\*.*" "$INSTDIR\models"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Only what the installer put there. Videos, exports, project files and templates stay.
  RMDir /r "$INSTDIR\models"
!macroend
