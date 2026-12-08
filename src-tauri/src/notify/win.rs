//! Lectura de las notificaciones de Windows (`UserNotificationListener`).
use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};
use windows::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

use super::model::{trim_text, NotifItem};
use super::Status;

/// Sin identidad de paquete, Windows no deja leer las notificaciones.
pub fn has_identity() -> bool {
    let mut len: u32 = 0;
    // Con búfer nulo devuelve "búfer pequeño" si hay paquete y APPMODEL_ERROR_NO_PACKAGE si no.
    unsafe { GetCurrentPackageFullName(&mut len, None) != APPMODEL_ERROR_NO_PACKAGE }
}

pub fn status() -> Status {
    if !has_identity() {
        return Status::NoIdentity;
    }
    match UserNotificationListener::Current().and_then(|l| l.GetAccessStatus()) {
        Ok(UserNotificationListenerAccessStatus::Allowed) => Status::Ok,
        Ok(UserNotificationListenerAccessStatus::Denied) => Status::Denied,
        Ok(_) => Status::Pending,
        Err(_) => Status::Unsupported,
    }
}

/// Pide el permiso (Windows muestra su propio diálogo). No espera la respuesta: se sondea `status()`.
pub fn request_access() {
    if let Ok(l) = UserNotificationListener::Current() {
        let _ = l.RequestAccessAsync();
    }
}

fn item(n: &UserNotification) -> windows::core::Result<NotifItem> {
    let info = n.AppInfo()?;
    let app = info.DisplayInfo().and_then(|d| d.DisplayName()).map(|s| s.to_string()).unwrap_or_default();
    let aumid = info.AppUserModelId().map(|s| s.to_string()).unwrap_or_default();
    let binding = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?)?;
    let texts: Vec<String> = binding.GetTextElements()?.into_iter().filter_map(|t| t.Text().ok()).map(|s| s.to_string()).collect();
    // DateTime: unidades de 100 ns desde 1601 → ms desde 1970.
    let at = (n.CreationTime()?.UniversalTime - 116_444_736_000_000_000) / 10_000;
    Ok(NotifItem {
        id: n.Id()?,
        app: trim_text(&app, 60),
        aumid,
        title: trim_text(texts.first().map(String::as_str).unwrap_or(""), 200),
        body: trim_text(&texts.iter().skip(1).cloned().collect::<Vec<_>>().join(" · "), 200),
        at,
    })
}

/// Notificaciones de tipo toast que hay ahora en el centro de actividades.
/// `None` si Windows no respondió (no es lo mismo que "no hay ninguna").
pub fn read_toasts() -> Option<Vec<NotifItem>> {
    let list = UserNotificationListener::Current()
        .and_then(|l| l.GetNotificationsAsync(NotificationKinds::Toast))
        .and_then(|op| op.join())
        .ok()?;
    Some(list.into_iter().filter_map(|n| item(&n).ok()).collect())
}
