; The app stays in the tray when its windows close, so Windows' polite request
; to close it (which the installer makes next) can leave it running, and then
; its program cannot be replaced: an update would quietly keep the old one.
; Before anything is copied or removed, the copy installed in this folder (and
; only that one) is ended, as quitting from the tray would, and the installer
; waits until it has gone.
!macro EndInstalledApp
  nsExec::Exec `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$running = Get-Process -Name '${MAINBINARYNAME}' -ErrorAction SilentlyContinue | Where-Object { $$_.Path -eq '$INSTDIR\${MAINBINARYNAME}.exe' }; $$running | Stop-Process -Force -ErrorAction SilentlyContinue; $$running | Wait-Process -Timeout 15 -ErrorAction SilentlyContinue"`
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro EndInstalledApp
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro EndInstalledApp
!macroend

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
