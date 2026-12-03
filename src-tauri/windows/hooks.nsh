; Uninstalling takes back what the app wrote for itself in the user's registry:
; starting with Windows, and the browser companion's entries for Chrome and Edge.
; It runs after the files are gone, so cancelling earlier changes nothing, and
; not during an update, which uninstalls the old version first and would
; otherwise switch starting with Windows off.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "App Name"
    DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\dev.appname.companion"
    DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\dev.appname.companion"
  ${EndIf}
!macroend
