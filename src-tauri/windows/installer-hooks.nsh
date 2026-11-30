; SPDX-License-Identifier: GPL-3.0-or-later
; License: GNU GPLv3 or later. See the license file in the project root for more information.
; Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

; Gives every app Windows' own Open / Save dialog back. Without this, the per-user registration
; would outlive Sigma File Manager. Updates keep it: the new version takes it over on start.

!include "FileFunc.nsh"

; Ours when the registered DLL's file name has our prefix, as the app itself decides.
!macro SFM_REMOVE_FILE_DIALOG_CLASS CLASS_ID
  ReadRegStr $R0 HKCU "Software\Classes\CLSID\${CLASS_ID}\InprocServer32" ""
  ${GetFileName} $R0 $R1
  StrCpy $R2 $R1 26
  ${If} $R2 == "sigma-file-manager-dialog-"
    DeleteRegKey HKCU "Software\Classes\CLSID\${CLASS_ID}\InprocServer32"
    DeleteRegKey /ifempty HKCU "Software\Classes\CLSID\${CLASS_ID}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro SFM_REMOVE_FILE_DIALOG_CLASS "{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}"
    !insertmacro SFM_REMOVE_FILE_DIALOG_CLASS "{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}"
    Delete "$LOCALAPPDATA\com.sigma-file-manager.default-file-manager\file-dialog\*.*"
    RMDir "$LOCALAPPDATA\com.sigma-file-manager.default-file-manager\file-dialog"
  ${EndIf}
!macroend
