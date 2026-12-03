; The app stays in the tray when its windows close, so Windows' polite request
; to close it (which the installer makes next) can leave it running, and then
; its program cannot be replaced: an update would quietly keep the old one.
; Before anything is copied or removed, the copy installed in this folder (and
; only that one) is ended, as quitting from the tray would, and the installer
; waits until it has gone.
;
; The installer is a 32-bit program, and a 32-bit PowerShell cannot read the
; path of the 64-bit app (it comes back empty, so nothing would match): the
; 64-bit PowerShell is asked for, through Sysnative, and the path is read from
; Windows' process list, which either one can read.
!macro EndRunning
  Push $1
  StrCpy $1 "$WINDIR\Sysnative\WindowsPowerShell\v1.0\powershell.exe"
  ${IfNot} ${FileExists} "$1"
    StrCpy $1 "powershell.exe"
  ${EndIf}
  nsExec::Exec `"$1" -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "$$paths = '$INSTDIR\${MAINBINARYNAME}.exe', '$INSTDIR\${MAINBINARYNAME}.old.exe'; $$running = Get-CimInstance Win32_Process | Where-Object { $$paths -contains $$_.ExecutablePath }; foreach ($$one in $$running) { Stop-Process -Id $$one.ProcessId -Force -ErrorAction SilentlyContinue; Wait-Process -Id $$one.ProcessId -Timeout 15 -ErrorAction SilentlyContinue }"`
  Pop $0
  Pop $1
!macroend

!macro EndInstalledApp
  !insertmacro EndRunning
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro EndInstalledApp
  ; Should the program still be held (started again just now, or still
  ; ending), it is moved aside: a running program's file can be renamed,
  ; though not replaced. The new one is then written in its place, the old
  ; copy is ended under its new name, and its file goes now or at the next
  ; update.
  Delete "$INSTDIR\${MAINBINARYNAME}.old.exe"
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ClearErrors
    Delete "$INSTDIR\${MAINBINARYNAME}.exe"
    ${If} ${Errors}
      Rename "$INSTDIR\${MAINBINARYNAME}.exe" "$INSTDIR\${MAINBINARYNAME}.old.exe"
      !insertmacro EndRunning
      Delete "$INSTDIR\${MAINBINARYNAME}.old.exe"
    ${EndIf}
  ${EndIf}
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
  Delete "$INSTDIR\${MAINBINARYNAME}.old.exe"
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "App Name"
    DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\dev.appname.companion"
    DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\dev.appname.companion"
  ${EndIf}
!macroend
