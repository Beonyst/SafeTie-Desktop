//! Windows tray and private notifications for the unlocked account.
use eframe::egui::{Context, ViewportCommand};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows::{
    Data::Xml::Dom::XmlDocument,
    UI::Notifications::{ToastNotification, ToastNotificationManager},
    core::HSTRING,
};

pub struct Tray {
    _icon: TrayIcon,
    exiting: Arc<AtomicBool>,
}
fn show(ctx: &Context) {
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(ViewportCommand::Focus);
    ctx.request_repaint();
}
impl Tray {
    pub fn new(ctx: &Context) -> Option<Self> {
        let menu = Menu::new();
        let open = MenuItem::new("Открыть SafeTie", true, None);
        let quit = MenuItem::new("Завершить работу", true, None);
        menu.append_items(&[&open, &quit]).ok()?;
        let mut pixels = vec![];
        for y in 0i32..32 {
            for x in 0i32..32 {
                let dot = (x - 10).pow(2) + (y - 19).pow(2) <= 22
                    || (x - 22).pow(2) + (y - 13).pow(2) <= 22;
                let line = (10..=22).contains(&x) && (x + 2 * y - 48).abs() <= 3;
                pixels.extend(if dot || line {
                    [200, 246, 216, 255]
                } else if (x - 16).pow(2) + (y - 16).pow(2) > 250 {
                    [0; 4]
                } else {
                    [0, 104, 89, 255]
                });
            }
        }
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("SafeTie")
            .with_menu_on_left_click(false)
            .with_icon(Icon::from_rgba(pixels, 32, 32).ok()?)
            .build()
            .ok()?;
        let exiting = Arc::new(AtomicBool::new(false));
        let flag = exiting.clone();
        let quit_id = quit.id().clone();
        let context = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            show(&context);
            if event.id == quit_id {
                flag.store(true, Ordering::Release);
                context.send_viewport_cmd(ViewportCommand::Close);
            }
        }));
        let context = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show(&context);
            }
        }));
        Some(Self {
            _icon: icon,
            exiting,
        })
    }
    pub fn hide_on_close(&self, ctx: &Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.exiting.load(Ordering::Acquire) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }
}
pub fn notify() -> windows::core::Result<()> {
    let key = windows_registry::CURRENT_USER
        .create(r"Software\Classes\AppUserModelId\SafeTie.Desktop")?;
    key.set_string("DisplayName", "SafeTie")?;
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(r#"<toast><visual><binding template="ToastGeneric"><text>SafeTie</text><text>Новое сообщение</text></binding></visual></toast>"#))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from("SafeTie.Desktop"))?
        .Show(&toast)
}
