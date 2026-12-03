; Uninstalling takes back what the app wrote for itself in the user's registry:
; starting with Windows, and the browser companion's entries for Chrome and Edge.
!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "App Name"
  DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\dev.appname.companion"
  DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\dev.appname.companion"
!macroend
