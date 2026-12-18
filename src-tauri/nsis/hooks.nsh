; TaskDock NSIS hooks (tauri.conf.json > bundle.windows.nsis.installerHooks)
;
; Tauri's uninstaller already removes the HKCU Run entry (autostart) and, when
; "Delete application data" is checked, $APPDATA\${BUNDLEID} (settings) and
; $LOCALAPPDATA\${BUNDLEID} (logs, WebView data). It does not know about the
; refresh token, which lives in Windows Credential Manager, so remove it here
; under the same condition. Updates (/UPDATE) keep everything.

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ; Generic credential written by src-tauri/src/google/store.rs. CRED_TYPE_GENERIC = 1.
    System::Call 'advapi32::CredDeleteW(w "${BUNDLEID}/google", i 1, i 0) i.r0'
  ${EndIf}
!macroend
