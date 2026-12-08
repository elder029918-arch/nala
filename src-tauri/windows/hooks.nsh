; Registra el paquete de identidad de Nala (notificaciones) al instalar y lo quita al desinstalar.
; Si el paquete no está firmado con un certificado de confianza, Windows lo rechaza y no pasa nada.
!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec 'powershell -NoProfile -ExecutionPolicy Bypass -Command "try { Add-AppxPackage -Path \"$INSTDIR\Nala.msix\" -ExternalLocation \"$INSTDIR\" -ForceUpdateFromAnyVersion -ErrorAction Stop } catch {}"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-AppxPackage -Name Elder.Nala | Remove-AppxPackage"'
!macroend
