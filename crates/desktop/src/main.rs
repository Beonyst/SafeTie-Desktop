#![deny(unsafe_code)]
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#[cfg(windows)]
mod hello;
#[cfg(windows)]
mod rfcomm;
#[cfg(windows)]
mod tray;
mod worker;
use eframe::egui::*;
use identity::{Card, Id};
use std::{collections::HashMap, path::PathBuf};
use sync::chat::{Item as Message, Room};
use worker::{Avatar, Client, Command, Event};
use zeroize::Zeroizing;
const INK: Color32 = Color32::from_rgb(22, 51, 50);
const TEAL: Color32 = Color32::from_rgb(0, 104, 89);
const MINT: Color32 = Color32::from_rgb(200, 246, 216);
const MUTED: Color32 = Color32::from_rgb(85, 109, 106);
const BG: Color32 = Color32::from_rgb(243, 247, 244);
const WHITE: Color32 = Color32::WHITE;
const RED: Color32 = Color32::from_rgb(169, 47, 38);

fn profile_editor(
    ui: &mut Ui,
    bio: &mut String,
    avatar: Option<&TextureHandle>,
    shared: &mut bool,
    #[cfg(not(windows))] path: &mut String,
    colors: Palette,
) -> Option<Command> {
    let mut command = None;
    if let Some(photo) = avatar {
        ui.add(Image::new((photo.id(), Vec2::splat(88.))).corner_radius(44));
    }
    ui.label(label(
        format!("О себе · {}/160", bio.chars().count()),
        14.,
        colors.muted,
    ));
    ui.add(
        TextEdit::singleline(bio)
            .char_limit(160)
            .hint_text("Короткое описание")
            .desired_width(f32::INFINITY),
    );
    #[cfg(not(windows))]
    field(ui, path, "Путь к JPEG или PNG", false);
    ui.checkbox(shared, "Показывать аватар и описание моим контактам");
    ui.small("Изменения видны после следующего прямого обмена по Bluetooth.");
    ui.horizontal_wrapped(|ui| {
        let mut save = None;
        if ui.button("Сохранить профиль").clicked() {
            save = Some(Avatar::Keep);
        }
        if ui.button("Выбрать аватар и сохранить").clicked() {
            #[cfg(windows)]
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Фото", &["jpg", "jpeg", "png"])
                .pick_file()
            {
                save = Some(Avatar::Load(path));
            }
            #[cfg(not(windows))]
            {
                save = Some(Avatar::Load(path.trim_matches('"').into()));
            }
        }
        if avatar.is_some() && ui.button("Убрать аватар").clicked() {
            save = Some(Avatar::Clear);
        }
        if let Some(avatar) = save {
            command = Some(Command::Profile(bio.clone(), avatar, *shared));
        }
    });

    command
}

fn reaction_hold(ctx: &Context, rect: Rect, post: Id, holding: &mut Option<(Id, f64)>) -> bool {
    let (down, pressed, inside, time) = ctx.input(|i| {
        let p = &i.pointer;
        let inside = p
            .press_origin()
            .zip(p.interact_pos())
            .is_some_and(|(a, b)| rect.contains(a) && rect.contains(b) && a.distance(b) < 7.);
        (p.primary_down(), p.primary_pressed(), inside, i.time)
    });
    if pressed && inside {
        *holding = Some((post, time));
    }
    if let Some((held, start)) = *holding
        && held == post
    {
        if !down || !inside {
            *holding = None;
        } else if time - start >= 0.5 {
            *holding = None;
            return true;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
        }
    }
    false
}

#[test]
fn reaction_requires_stationary_hold() {
    let ctx = Context::default();
    let mut holding = None;
    let mut step = |time, events| {
        let mut opened = false;
        let _ = ctx.run(
            RawInput {
                time: Some(time),
                events,
                ..Default::default()
            },
            |ctx| {
                opened |= reaction_hold(
                    ctx,
                    Rect::from_min_size(Pos2::ZERO, vec2(80., 40.)),
                    [1; 32],
                    &mut holding,
                );
            },
        );
        opened
    };
    let press = |pressed| eframe::egui::Event::PointerButton {
        pos: pos2(10., 10.),
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    assert!(!step(0., vec![press(true)]));
    assert!(!step(0.2, vec![press(false)]));
    assert!(!step(1., vec![press(true)]));
    assert!(!step(
        1.1,
        vec![eframe::egui::Event::PointerMoved(pos2(30., 10.))]
    ));
    assert!(!step(1.6, vec![press(false)]));
    assert!(!step(2., vec![press(true)]));
    assert!(!step(2.4, vec![]));
    assert!(step(2.51, vec![]));
    assert!(!step(2.8, vec![]));
}
fn reaction_name(ui: &Ui, index: usize) -> String {
    let emoji = sync::chat::REACTIONS[index];
    let name = [
        "Огонёк",
        "Сердце",
        "Испуг",
        "Взрыв головы",
        "Разбитое сердце",
    ][index];
    let symbol = emoji.chars().next().unwrap();
    if ui.fonts(|fonts| fonts.has_glyph(&FontId::proportional(16.), symbol)) {
        format!("{symbol}  {name}")
    } else {
        name.into()
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1060., 710.])
            .with_min_inner_size([860., 620.]),
        ..Default::default()
    };
    eframe::run_native(
        "SafeTie",
        options,
        Box::new(|cc| {
            let path = if let Some(p) = std::env::args_os().nth(1) {
                PathBuf::from(p)
            } else {
                let base = dirs::data_local_dir().ok_or("Недоступен каталог профиля")?;
                let legacy = base.join("Ryadom").join("profile.redb");
                let path = base.join("SafeTie").join("profile.redb");
                if !path.exists() && legacy.is_file() {
                    legacy
                } else {
                    path
                }
            };
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?
            }
            let ctx = &cc.egui_ctx;
            let theme_path = path.with_extension("theme");
            let saved_theme = std::fs::read_to_string(&theme_path).unwrap_or_default();
            let dark = saved_theme.trim().starts_with("dark");
            let accent_blue = saved_theme.trim().ends_with("blue");
            apply_theme(ctx, dark, accent_blue);
            ctx.style_mut(|s| {
                s.spacing.item_spacing = vec2(9., 10.);
                s.spacing.button_padding = vec2(12., 9.);
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(16.));
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(16.));
            });
            #[cfg(windows)]
            if let Some(bytes) = std::env::var_os("WINDIR")
                .and_then(|root| std::fs::read(PathBuf::from(root).join("Fonts/seguiemj.ttf")).ok())
            {
                let mut fonts = FontDefinitions::default();
                fonts
                    .font_data
                    .insert("emoji".into(), FontData::from_owned(bytes).into());
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(1, "emoji".into());
                cc.egui_ctx.set_fonts(fonts);
            }
            Ok(Box::new(App {
                dark,
                accent_blue,
                #[cfg(windows)]
                tray: tray::Tray::new(ctx),
                #[cfg(windows)]
                background: !theme_path.with_extension("no-background").exists(),
                theme_path,
                #[cfg(windows)]
                window: {
                    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                    match cc.window_handle().map(|h| h.as_raw()) {
                        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get(),
                        _ => 0,
                    }
                },
                #[cfg(windows)]
                hello_enabled: hello::file(&path).is_file(),
                client: Client::start(path.clone(), ctx.clone()),
                create: !path.exists(),
                state: State::default(),
            }))
        }),
    )
}
#[derive(Default, PartialEq)]
enum Page {
    #[default]
    Chat,
    Profile,
    Add,
    Remove,
    Group,
    Details,
}
#[derive(Default)]
struct State {
    bio: String,
    avatar: Option<TextureHandle>,
    shared: bool,
    watched: Option<Id>,
    contact_profile: Option<(Id, String, Option<TextureHandle>)>,
    holding: Option<(Id, f64)>,
    picker: Option<Id>,
    name: String,
    address: String,
    pass: Zeroizing<String>,
    confirm: Zeroizing<String>,
    busy: bool,
    notice: String,
    me: Option<Card>,
    qr: Option<TextureHandle>,
    contacts: Vec<Card>,
    messages: Vec<std::sync::Arc<Message>>,
    rooms: std::collections::BTreeMap<Id, Room>,
    members: Vec<Id>,
    title: String,
    pending_file: Option<(Id, PathBuf)>,
    #[cfg(not(windows))]
    file_path: String,
    filter: String,
    selected: Option<Id>,
    drafts: HashMap<Id, String>,
    page: Page,
    path: String,
    preview: Option<Card>,
    confirmed: bool,
    #[cfg(windows)]
    devices: Option<Vec<(String, String)>>,
    #[cfg(windows)]
    code: String,
    deleting: bool,
    large: bool,
    radio: bool,
}
#[derive(Clone, Copy)]
struct Palette {
    ink: Color32,
    muted: Color32,
    bg: Color32,
    surface: Color32,
    mint: Color32,
    accent: Color32,
    error: Color32,
}
fn palette(dark: bool, accent_blue: bool) -> Palette {
    if dark {
        Palette {
            ink: Color32::from_rgb(232, 246, 242),
            muted: Color32::from_rgb(171, 197, 191),
            bg: Color32::from_rgb(15, 27, 29),
            surface: Color32::from_rgb(26, 43, 46),
            mint: if accent_blue {
                Color32::from_rgb(43, 62, 95)
            } else {
                Color32::from_rgb(26, 79, 69)
            },
            accent: if accent_blue {
                Color32::from_rgb(161, 193, 255)
            } else {
                Color32::from_rgb(115, 230, 199)
            },
            error: Color32::from_rgb(255, 154, 144),
        }
    } else {
        Palette {
            ink: INK,
            muted: MUTED,
            bg: BG,
            surface: WHITE,
            mint: if accent_blue {
                Color32::from_rgb(220, 233, 255)
            } else {
                MINT
            },
            accent: if accent_blue {
                Color32::from_rgb(40, 86, 173)
            } else {
                TEAL
            },
            error: RED,
        }
    }
}
fn apply_theme(ctx: &Context, dark: bool, accent_blue: bool) {
    let p = palette(dark, accent_blue);
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.override_text_color = Some(p.ink);
    v.selection.bg_fill = p.mint;
    v.hyperlink_color = p.accent;
    v.widgets.inactive.bg_fill = p.bg;
    v.widgets.inactive.weak_bg_fill = p.bg;
    v.widgets.hovered.weak_bg_fill = p.mint;
    v.extreme_bg_color = if dark {
        Color32::from_rgb(11, 23, 26)
    } else {
        Color32::from_rgb(240, 245, 242)
    };
    v.widgets.inactive.bg_stroke = Stroke::new(
        1_f32,
        if dark {
            Color32::from_rgb(74, 101, 96)
        } else {
            Color32::from_rgb(198, 216, 207)
        },
    );
    ctx.set_visuals(v);
}
struct App {
    #[cfg(windows)]
    window: isize,
    #[cfg(windows)]
    hello_enabled: bool,
    #[cfg(windows)]
    tray: Option<tray::Tray>,
    #[cfg(windows)]
    background: bool,
    dark: bool,
    accent_blue: bool,
    theme_path: PathBuf,
    client: Client,
    create: bool,
    state: State,
}
fn label(t: impl Into<String>, size: f32, c: Color32) -> RichText {
    RichText::new(t).size(size).color(c)
}
fn primary(ui: &mut Ui, name: &str, width: f32, accent: Color32) -> bool {
    ui.add_sized(
        [width, 44.],
        Button::new(label(name, 16., if ui.visuals().dark_mode { INK } else { WHITE }).strong())
            .fill(accent)
            .corner_radius(10),
    )
    .clicked()
}
fn field(ui: &mut Ui, s: &mut String, hint: &str, secret: bool) -> Response {
    ui.add(
        TextEdit::singleline(s)
            .password(secret)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 11)),
    )
}
fn mark(ui: &mut Ui, size: f32, colors: Palette) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, size * 0.3, colors.accent);
    let dot = |x, y| r.min + vec2(x, y) * size;
    for (x, y) in [(0.32, 0.58), (0.68, 0.42)] {
        p.circle_filled(dot(x, y), size * 0.135, colors.surface);
    }
    p.line_segment(
        [dot(0.32, 0.58), dot(0.68, 0.42)],
        Stroke::new(size * 0.1, colors.surface),
    );
}
fn illustration(ui: &mut Ui, w: f32, colors: Palette) {
    let (r, _) = ui.allocate_exact_size(vec2(w, w * 0.59), Sense::hover());
    let p = ui.painter().with_clip_rect(r);
    let pt = |x, y| r.min + vec2(x, y) * w;
    for i in 1..5 {
        p.circle_stroke(
            pt(0.5, 0.295),
            w * 0.105 * i as f32,
            Stroke::new(1_f32, colors.accent.gamma_multiply(0.25)),
        );
    }
    let points = [
        pt(0.12, 0.39),
        pt(0.31, 0.2),
        pt(0.52, 0.37),
        pt(0.75, 0.16),
        pt(0.91, 0.28),
    ];
    p.add(Shape::line(
        points.to_vec(),
        Stroke::new(2_f32, colors.accent),
    ));
    for (i, point) in points.iter().enumerate() {
        p.circle_filled(
            *point,
            if i % 2 == 1 { 13. } else { 7. },
            if i == 2 {
                Color32::from_rgb(251, 187, 94)
            } else {
                colors.accent
            },
        );
        p.circle_filled(*point, 3., colors.surface);
    }
    for (x, y, c) in [(0.19, 0.25, colors.accent), (0.59, 0.34, colors.accent)] {
        let b = Rect::from_min_size(pt(x, y), vec2(w * 0.24, w * 0.135));
        p.rect_filled(b, 16., c);
        for j in 0..3 {
            p.circle_filled(
                b.center() + vec2((j - 1) as f32 * w * 0.044, 0.),
                3.8,
                colors.surface,
            );
        }
    }
}
fn fingerprint(c: &Card) -> String {
    c.digest()
        .map(|bytes| {
            bytes
                .chunks(4)
                .map(|g| g.iter().map(|b| format!("{b:02X}")).collect::<String>())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}
fn mac(s: &str) -> Option<[u8; 6]> {
    let bytes: Vec<_> = s
        .trim()
        .split(':')
        .map(|x| {
            if x.len() == 2 {
                u8::from_str_radix(x, 16).ok()
            } else {
                None
            }
        })
        .collect::<Option<_>>()?;
    bytes.try_into().ok().filter(|a| *a != [0; 6])
}
impl App {
    fn command(&mut self, cmd: Command) {
        self.state.notice.clear();
        self.state.busy = self.client.commands.send(cmd).is_ok();
        if !self.state.busy {
            self.state.notice = "Фоновая служба недоступна".into()
        }
    }
    fn receive(&mut self, ctx: &Context) {
        while let Ok(event) = self.client.events.try_recv() {
            let s = &mut self.state;
            match event {
                Event::Profile(photo) => {
                    s.avatar =
                        photo.map(|img| ctx.load_texture("avatar", img, TextureOptions::LINEAR));
                    s.busy = false;
                    s.notice = "Профиль сохранён".into();
                }
                Event::ContactProfile(id, bio, photo) => {
                    if s.watched == Some(id) && s.selected == Some(id) {
                        let avatar = photo.map(|img| {
                            ctx.load_texture("contact-avatar", img, TextureOptions::LINEAR)
                        });
                        s.contact_profile = Some((id, bio, avatar));
                    }
                }
                Event::Open(card, image, bio, photo, shared) => {
                    s.shared = shared;
                    s.bio = bio;
                    s.avatar =
                        photo.map(|img| ctx.load_texture("avatar", img, TextureOptions::LINEAR));
                    self.create = false;
                    s.me = Some(*card);
                    s.radio = cfg!(target_os = "linux");
                    s.qr = Some(ctx.load_texture("card", image, TextureOptions::NEAREST));
                }
                Event::Snapshot(contacts, messages) => {
                    s.busy = false;
                    s.contacts = contacts;
                    s.messages = messages.items;
                    s.rooms = messages.rooms;
                }
                Event::Created(id) => {
                    s.selected = Some(id);
                    s.page = Page::Chat;
                    s.members.clear();
                    s.title.clear();
                }
                Event::FileSaved => {
                    s.notice = "Файл сохранён".into();
                    s.busy = false;
                }
                Event::Added => {
                    #[cfg(windows)]
                    if !cfg!(test) {
                        let _ = self.client.commands.send(Command::Devices);
                    }
                    s.selected = s.preview.take().map(|c| c.id());
                    s.page = Page::Chat;
                    s.confirmed = false;
                    s.path.clear();
                }
                Event::Preview(c) => {
                    s.busy = false;
                    s.preview = Some(*c);
                    s.confirmed = false
                }
                Event::Sent(id) => {
                    s.drafts.remove(&id);
                }
                Event::Removed(id) => {
                    s.drafts.remove(&id);
                    s.selected = None;
                    s.page = Page::Chat
                }
                #[cfg(windows)]
                Event::HelloChanged(enabled) => {
                    self.hello_enabled = enabled;
                    s.busy = false;
                    s.notice = if enabled {
                        "Вход через Windows Hello включён"
                    } else {
                        "Вход через Windows Hello отключён"
                    }
                    .into();
                }
                Event::Deleted => {
                    #[cfg(windows)]
                    {
                        self.hello_enabled = false;
                    }
                    self.create = true;
                    self.state = State::default();
                }
                Event::Locked => self.state = State::default(),
                Event::Saved => {
                    s.busy = false;
                    s.notice = "QR-код сохранён".into()
                }
                Event::Error(message) => {
                    s.busy = false;
                    s.notice = message.into()
                }
                #[cfg(windows)]
                Event::Paired(list) => {
                    s.busy = false;
                    s.devices = Some(list);
                }
                #[cfg(windows)]
                Event::Synced => {
                    s.page = Page::Chat;
                    s.code.clear();
                    s.notice = "Обмен настроен".into();
                }
                Event::RadioStopped => s.radio = false,
            }
        }
    }
    fn login(&mut self, ctx: &Context) {
        let colors = palette(self.dark, self.accent_blue);
        SidePanel::left("cover")
            .exact_width(ctx.screen_rect().width() * 0.43)
            .resizable(false)
            .frame(Frame::new().fill(colors.mint).inner_margin(38))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    mark(ui, 44., colors);
                    ui.label(label("SafeTie", 27., colors.accent).strong());
                });
                let width = ui.available_width();
                ui.add_space((ui.available_height() - width * 0.59 - 158.) * 0.45);
                illustration(ui, width, colors);
                ui.add_space(22.);
                ui.label(label("Связь без интернета", 26., colors.accent).strong());
                let tagline = concat!(
                    "Обменивайтесь сообщениями при встрече. ",
                    "Доверенные контакты могут передать их дальше."
                );
                ui.label(label(tagline, 17., colors.ink));
            });
        CentralPanel::default()
            .frame(Frame::new().fill(colors.surface))
            .show(ctx, |ui| {
                let h = if self.create {
                    if cfg!(target_os = "linux") {
                        565.
                    } else {
                        498.
                    }
                } else {
                    330.
                };
                ui.add_space(((ui.available_height() - h) * 0.5).max(10.));
                let width = (ui.available_width() - 68.).min(385.);
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - width) * 0.5 - 9.).max(0.));
                    ui.vertical(|ui| self.credentials(ui, width));
                });
            });
    }
    fn credentials(&mut self, ui: &mut Ui, width: f32) {
        let colors = palette(self.dark, self.accent_blue);
        ui.set_width(width);
        let s = &mut self.state;
        ui.label(
            label(
                if self.create {
                    "Создать профиль"
                } else {
                    "С возвращением"
                },
                30.,
                colors.ink,
            )
            .strong(),
        );
        ui.label(label(
            if self.create {
                "Данные хранятся на этом устройстве."
            } else {
                "Разблокируйте локальный профиль."
            },
            15.,
            colors.muted,
        ));
        ui.add_space(9.);
        if self.create {
            ui.label("Ваше имя");
            field(ui, &mut s.name, "Как вас увидят контакты", false);
            if cfg!(target_os = "linux") {
                ui.label("Адрес Bluetooth LE");
                field(ui, &mut s.address, "AA:BB:CC:DD:EE:FF", false);
            }
        }
        ui.label("Пароль");
        let mut enter = field(ui, &mut s.pass, "Минимум 12 байт", true).lost_focus();
        if self.create {
            ui.label("Повторите пароль");
            enter = field(ui, &mut s.confirm, "Ещё раз", true).lost_focus();
        }
        enter &= ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(5.);
        let submit = ui
            .add_enabled_ui(!s.busy, |ui| {
                primary(
                    ui,
                    if s.busy {
                        "Подождите…"
                    } else if self.create {
                        "Создать профиль"
                    } else {
                        "Войти"
                    },
                    width,
                    colors.accent,
                )
            })
            .inner;
        #[cfg(windows)]
        if !self.create
            && self.hello_enabled
            && !s.busy
            && ui.button("Войти через Windows Hello").clicked()
        {
            s.pass.clear();
            self.command(Command::Hello(hello::Challenge::start(self.window, false)));
            return;
        }
        if !s.notice.is_empty() {
            ui.label(label(&s.notice, 14., colors.error));
        }
        if !cfg!(target_os = "linux") {
            ui.label(label(
                "Для обмена с Android выполните сопряжение по Bluetooth в настройках Windows.",
                14.,
                colors.muted,
            ));
        }
        if (submit || enter) && !s.busy {
            if s.pass.len() < 12 {
                s.notice = "Пароль должен содержать не менее 12 байт.".into();
                return;
            }
            let init = if self.create {
                if s.name.trim().is_empty()
                    || s.name.trim().len() > 64
                    || s.name.chars().any(char::is_control)
                {
                    s.notice = "Введите имя длиной от 1 до 64 байтов.".into();
                    return;
                }
                if s.pass != s.confirm {
                    s.notice = "Пароли не совпадают.".into();
                    return;
                }
                let address = if cfg!(target_os = "linux") {
                    mac(&s.address)
                } else {
                    crypto::random::<6>().ok()
                };
                let Some(addr) = address else {
                    s.notice = "Проверьте адрес адаптера.".into();
                    return;
                };
                Some((s.name.trim().to_owned(), addr))
            } else {
                None
            };
            let pass = std::mem::take(&mut s.pass);
            s.confirm = Zeroizing::default();
            self.command(Command::Unlock(pass, init));
        }
    }
    fn sidebar(&mut self, ctx: &Context) {
        let colors = palette(self.dark, self.accent_blue);
        SidePanel::left("sidebar")
            .exact_width(290.)
            .resizable(false)
            .frame(Frame::new().fill(colors.surface).inner_margin(18))
            .show(ctx, |ui| {
                let s = &mut self.state;
                ui.horizontal(|ui| {
                    mark(ui, 36., colors);
                    ui.label(label("SafeTie", 23., colors.ink).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Профиль").clicked() {
                            s.page = Page::Profile;
                            s.notice.clear();
                        }
                    });
                });
                ui.add_space(8.);
                field(ui, &mut s.filter, "Поиск контактов", false);
                if primary(
                    ui,
                    "+   Добавить контакт",
                    ui.available_width(),
                    colors.accent,
                ) {
                    s.page = Page::Add;
                    s.preview = None;
                    s.confirmed = false;
                    s.notice.clear();
                }
                if ui.button("+   Создать чат").clicked() {
                    s.page = Page::Group;
                    s.notice.clear();
                }
                ui.add_space(4.);
                ui.label(
                    label(
                        format!("КОНТАКТЫ    {}", s.contacts.len()),
                        12.,
                        colors.muted,
                    )
                    .strong(),
                );
                ScrollArea::vertical()
                    .id_salt("contacts")
                    .max_height(ui.available_height() - 127.)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut count = 0;
                        for (id, room) in &s.rooms {
                            if !room.name.to_lowercase().contains(&s.filter.to_lowercase()) {
                                continue;
                            }
                            count += 1;
                            if ui
                                .selectable_label(
                                    s.selected == Some(*id),
                                    format!("Чат · {}", room.name),
                                )
                                .clicked()
                            {
                                s.selected = Some(*id);
                                s.page = Page::Chat;
                                s.notice.clear();
                            }
                        }
                        for card in &s.contacts {
                            if !card
                                .name()
                                .to_lowercase()
                                .contains(&s.filter.to_lowercase())
                            {
                                continue;
                            }
                            let id = card.id();
                            count += 1;
                            let active = s.selected == Some(id) && s.page == Page::Chat;
                            let (rect, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 62.),
                                Sense::click(),
                            );
                            let p = ui.painter();
                            if active || res.hovered() {
                                p.rect_filled(
                                    rect,
                                    10.,
                                    if active { colors.mint } else { colors.bg },
                                );
                            }
                            let pos = rect.left_center() + vec2(26., 0.);
                            p.circle_filled(pos, 18., TEAL);
                            p.text(
                                pos,
                                Align2::CENTER_CENTER,
                                card.name()
                                    .chars()
                                    .take(1)
                                    .collect::<String>()
                                    .to_uppercase(),
                                FontId::proportional(17.),
                                WHITE,
                            );
                            let p = p.with_clip_rect(rect.intersect(ui.clip_rect()));
                            p.text(
                                pos + vec2(29., -10.),
                                Align2::LEFT_CENTER,
                                card.name(),
                                FontId::proportional(17.),
                                colors.ink,
                            );
                            let preview = s
                                .messages
                                .iter()
                                .rev()
                                .find(|m| m.peer == id)
                                .map_or("Нет сообщений", |m| m.text.as_str());
                            p.text(
                                pos + vec2(29., 12.),
                                Align2::LEFT_CENTER,
                                preview.chars().take(35).collect::<String>(),
                                FontId::proportional(14.),
                                colors.muted,
                            );
                            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                s.page = Page::Chat;
                                s.selected = Some(id);
                                s.notice.clear();
                            }
                        }
                        if count == 0 {
                            ui.label(label(
                                if s.contacts.is_empty() {
                                    "Контактов пока нет"
                                } else {
                                    "Ничего не найдено"
                                },
                                14.,
                                colors.muted,
                            ));
                        }
                    });
                ui.separator();
                let name = s.me.as_ref().map_or("", Card::name);
                ui.label(label(name, 17., colors.ink).strong());
                ui.label(label(
                    if s.radio {
                        "Bluetooth LE · поиск рядом"
                    } else if cfg!(target_os = "linux") {
                        "Bluetooth недоступен"
                    } else {
                        "Bluetooth · автообмен"
                    },
                    14.,
                    colors.muted,
                ));
                if ui.button("Заблокировать").clicked() {
                    self.command(Command::Lock)
                }
            });
    }
    fn main_panel(&mut self, ui: &mut Ui) {
        let colors = palette(self.dark, self.accent_blue);
        let s = &mut self.state;
        let Some(me) = s.me.as_ref() else { return };
        #[cfg(windows)]
        if let Some(devices) = s.devices.as_ref() {
            ui.heading("Выберите телефон рядом");
            ui.label("На Android откройте код встречи и разрешите обнаружение.");
            let mut selected = None;
            for (name, device) in devices {
                if ui.button(name).clicked() {
                    selected = Some(device.clone());
                }
            }
            if devices.is_empty() {
                ui.label("Телефоны не найдены. Проверьте Bluetooth и видимость.");
            }
            if ui.button("Назад").clicked() {
                s.devices = None;
            }
            if let Some(d) = selected {
                s.devices = None;
                let id = if s.page == Page::Chat {
                    s.selected
                } else {
                    None
                };
                let code = std::mem::take(&mut s.code);
                self.command(Command::Exchange(id, d, code));
            }
            return;
        }
        match s.page {
            Page::Profile => {
                let mut pending_command = None;
                ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Профиль");
                    ui.add_space(8.);
                    Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(label("Ваше имя", 14., colors.muted));
                        ui.label(label(me.name(), 24., colors.ink).strong());
                        pending_command = profile_editor(
                            ui, &mut s.bio, s.avatar.as_ref(), &mut s.shared,
                            #[cfg(not(windows))]
                            &mut s.path,
                            colors,
                        );
                        if ui.checkbox(&mut s.large, "Крупный интерфейс").changed() {
                            ui.ctx().set_zoom_factor(if s.large { 1.15 } else { 1.0 });
                        }
                    });
                    ui.add_space(8.);
                    Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(label("Оформление", 18., colors.ink).strong());
                        ui.add_space(4.);
                        ui.label(label("Тема", 14., colors.muted));
                        let before_dark = self.dark;
                        let accent_blue_before = self.accent_blue;
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.dark, false, "Светлая");
                            ui.selectable_value(&mut self.dark, true, "Тёмная");
                        });
                        ui.add_space(4.);
                        ui.label(label("Акцент", 14., colors.muted));
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.accent_blue, false, "Мятный");
                            ui.selectable_value(&mut self.accent_blue, true, "Синий");
                        });
                        if before_dark != self.dark || self.accent_blue != accent_blue_before {
                            apply_theme(ui.ctx(), self.dark, self.accent_blue);
                            let scheme = format!(
                                "{}:{}",
                                if self.dark { "dark" } else { "light" },
                                if self.accent_blue { "blue" } else { "mint" }
                            );
                            if std::fs::write(&self.theme_path, scheme).is_err() {
                                s.notice = "Не удалось сохранить оформление".into();
                            }
                        }
                    });
                    #[cfg(windows)]
                    if self.tray.is_some(){
                        if ui.checkbox(&mut self.background,"При закрытии сворачивать в трей").changed(){
                            let path=self.theme_path.with_extension("no-background");
                            let saved=if self.background{std::fs::remove_file(path)}else{std::fs::write(path,[])};
                            if saved.is_err(){s.notice="Не удалось сохранить настройку".into();}
                        }
                        ui.label(label("В трее профиль остаётся открытым для обмена. Выход — через меню значка SafeTie.",14.,colors.muted));
                    }else{ui.label("Трей недоступен. Закрытие окна завершит работу.");}
                    #[cfg(windows)]
                    {
                        let title=if self.hello_enabled{"Отключить Windows Hello"}else{"Включить вход через Windows Hello"};
                        if ui.button(title).clicked(){
                            pending_command=Some(Command::ConfigureHello(if self.hello_enabled{None}else{Some(hello::Challenge::start(self.window,true))}));
                        }
                        ui.label(label("Лицо, отпечаток или PIN по настройкам Windows. Копия ключа защищена учётной записью Windows.",14.,colors.muted));
                    }
                    if s.deleting {
                        ui.label("Ключи, контакты, переписка и очередь на этом устройстве будут удалены безвозвратно.");
                        if ui.button("Отмена").clicked() {
                            s.deleting = false;
                        }
                        if ui
                            .button(label("Удалить навсегда", 16., colors.error))
                            .clicked()
                        {
                            pending_command = Some(Command::Delete);
                        }
                        return;
                    }
                    let mut logout = false;
                    ui.horizontal_wrapped(|ui| {
                        logout = ui.button("Выйти из профиля").clicked();
                        if ui.button("Удалить профиль").clicked() {
                            s.deleting = true;
                        }
                    });
                    if logout {
                        pending_command = Some(Command::Lock);
                        return;
                    }
                    ui.label(label(
                        "Покажите код собеседнику при личной встрече. Не публикуйте его.",
                        15.,
                        colors.muted,
                    ));
                    ui.vertical_centered(|ui| {
                        if let Some(qr) = &s.qr {
                            let size = (ui.available_height() - 186.)
                                .min(ui.available_width())
                                .clamp(190., 480.);
                            ui.add(Image::new((qr.id(), Vec2::splat(size))));
                        }
                        ui.monospace(fingerprint(me));
                    });
                    #[cfg(windows)]
                    if ui.button("Сохранить PNG").clicked()
                        && let Some(p) = rfd::FileDialog::new()
                            .set_file_name("contact.png")
                            .save_file()
                    {
                        pending_command = Some(Command::Export(p))
                    }
                    #[cfg(not(windows))]
                    {
                        field(ui, &mut s.path, "Путь для сохранения PNG", false);
                        if ui.button("Сохранить PNG").clicked() && !s.path.is_empty() {
                            let path = s.path.clone();
                            pending_command = Some(Command::Export(path.into()))
                        }
                    }
                    if !s.notice.is_empty() {
                        ui.label(label(&s.notice, 14., colors.error));
                    }
                });
                if let Some(command) = pending_command {
                    self.command(command);
                }
            }
            Page::Add => {
                ui.heading("Добавить контакт");
                #[cfg(windows)]
                {
                    ui.label(
                        "Введите код, который собеседник показывает при личной встрече на Android.",
                    );
                    field(ui, &mut s.code, "Код встречи", false);
                    if ui.button("Найти телефон рядом").clicked() {
                        let plain = s.code.replace(" ", "").replace("-", "");
                        if plain.len() != 24 || !plain.bytes().all(|b| b.is_ascii_hexdigit()) {
                            s.notice = "Введите 24 символа кода".into();
                            return;
                        }
                        self.command(Command::Devices);
                        return;
                    }
                }
                ui.label(label("Отсканируйте карточку собеседника и сравните отпечаток с тем, что показано на его устройстве.",16.,colors.muted));
                ui.add_space(18.);
                if let Some(card) = &s.preview {
                    ui.label(label(card.name(), 24., colors.ink).strong());
                    ui.label("Отпечаток карточки");
                    ui.monospace(fingerprint(card));
                    ui.checkbox(&mut s.confirmed, "Имя и отпечаток совпадают");
                    let cmd = if ui
                        .add_enabled_ui(s.confirmed, |ui| {
                            primary(ui, "Подтвердить контакт", 230., colors.accent)
                        })
                        .inner
                    {
                        Some(Command::Add(Box::new(card.clone())))
                    } else {
                        None
                    };
                    if ui.button("Выбрать другой код").clicked() {
                        s.preview = None;
                        s.confirmed = false;
                    }
                    if let Some(cmd) = cmd {
                        self.command(cmd)
                    }
                } else {
                    let (r, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 170.), Sense::hover());
                    ui.painter().rect_filled(r, 16., colors.surface);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "Перетащите сюда PNG с QR-кодом",
                        FontId::proportional(18.),
                        colors.accent,
                    );
                    let mut file =
                        ui.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()));
                    #[cfg(windows)]
                    if ui.button("Выбрать файл…").clicked() {
                        file = rfd::FileDialog::new()
                            .add_filter("QR", &["png"])
                            .pick_file();
                    }
                    field(ui, &mut s.path, "Или укажите путь к PNG", false);
                    if primary(ui, "Прочитать код", 185., colors.accent) && !s.path.is_empty()
                    {
                        file = Some(s.path.trim_matches('"').into())
                    }
                    if let Some(p) = file {
                        self.command(Command::Scan(p))
                    }
                }
            }
            Page::Group => {
                ui.heading("Создать чат");
                field(ui, &mut s.title, "Название чата", false);
                ui.label("Выберите от 2 до 5 контактов. Для ответов всем участникам нужно добавить друг друга.");
                ScrollArea::vertical()
                    .max_height(ui.available_height() - 84.)
                    .show(ui, |ui| {
                        for c in &s.contacts {
                            let mut checked = s.members.contains(&c.id());
                            if ui.checkbox(&mut checked, c.name()).changed() {
                                if checked && s.members.len() < 5 {
                                    s.members.push(c.id());
                                } else {
                                    s.members.retain(|i| *i != c.id());
                                }
                            }
                        }
                    });
                if ui
                    .add_enabled(
                        s.members.len() >= 2 && !s.title.trim().is_empty() && s.title.len() <= 80,
                        Button::new("Создать чат"),
                    )
                    .clicked()
                {
                    let cmd = Command::Group(s.title.trim().to_owned(), s.members.clone());
                    self.command(cmd);
                }
            }
            Page::Chat | Page::Remove | Page::Details => {
                let card = s.contacts.iter().find(|c| Some(c.id()) == s.selected);
                let room = s.selected.and_then(|id| s.rooms.get(&id));
                let watch = card.map(Card::id);
                if s.watched != watch {
                    s.contact_profile = None;
                    s.watched = watch;
                    let _ = self.client.commands.send(Command::WatchProfile(watch));
                }
                let Some(id) = s.selected.filter(|_| card.is_some() || room.is_some()) else {
                    ui.add_space((ui.available_height() * 0.5 - 130.).max(0.));
                    ui.vertical_centered(|ui| {
                        mark(ui, 70., colors);
                        ui.add_space(12.);
                        ui.label(
                            label(
                                if s.contacts.is_empty() {
                                    "Начните с личной встречи"
                                } else {
                                    "Выберите диалог"
                                },
                                26.,
                                colors.ink,
                            )
                            .strong(),
                        );
                        ui.label(label(
                            "Обменяйтесь QR-кодами, чтобы начать переписку.",
                            16.,
                            colors.muted,
                        ));
                        ui.add_space(9.);
                        if primary(ui, "Показать мой QR-код", 234., colors.accent) {
                            s.page = Page::Profile;
                        }
                    });
                    return;
                };
                let name = card
                    .map(Card::name)
                    .or_else(|| room.map(|r| r.name.as_str()))
                    .unwrap_or_default();
                if s.page == Page::Details {
                    ui.heading(name);
                    if let Some(c) = card {
                        if let Some((peer, bio, avatar)) = &s.contact_profile
                            && *peer == id
                        {
                            if let Some(texture) = avatar {
                                ui.add(
                                    Image::new((texture.id(), Vec2::splat(176.))).corner_radius(18),
                                );
                            }
                            if !bio.is_empty() {
                                ui.label(label("О себе", 14., colors.muted));
                                ui.add(Label::new(bio).wrap().selectable(true));
                            } else if avatar.is_none() {
                                ui.label("Профиль пока недоступен. Данные появятся после обмена, если контакт открыл к ним доступ.");
                            }
                            ui.separator();
                        }
                        ui.label("Отпечаток контакта");
                        ui.monospace(fingerprint(c));
                        if ui.button("Удалить контакт").clicked() {
                            s.page = Page::Remove;
                        }
                    } else if let Some(r) = room {
                        ui.label("Участники");
                        for member in &r.members {
                            ui.label(if *member == me.id() {
                                "Вы"
                            } else {
                                s.contacts
                                    .iter()
                                    .find(|c| c.id() == *member)
                                    .map_or("Нет в контактах", Card::name)
                            });
                        }
                    }
                    if ui.button("К переписке").clicked() {
                        s.page = Page::Chat;
                    }
                    return;
                }
                if s.page == Page::Remove {
                    ui.heading(format!("Удалить контакт «{name}»?"));
                    ui.label("Для повторного добавления потребуется QR-код. Сообщения в очереди сохранятся до истечения срока.");
                    if ui.button("Отмена").clicked() {
                        s.page = Page::Chat;
                    }
                    if ui
                        .button(label("Удалить контакт", 16., colors.error))
                        .clicked()
                    {
                        self.command(Command::Remove(id))
                    }
                    return;
                }
                let open = ui
                    .horizontal(|ui| {
                        let mut clicked = false;
                        if card.is_some() {
                            let (rect, response) =
                                ui.allocate_exact_size(Vec2::splat(44.), Sense::click());
                            let avatar = s
                                .contact_profile
                                .as_ref()
                                .and_then(|(_, _, avatar)| avatar.as_ref());
                            ui.painter().circle_filled(rect.center(), 22., colors.mint);
                            if let Some(texture) = avatar {
                                Image::new((texture.id(), rect.size()))
                                    .corner_radius(22)
                                    .paint_at(ui, rect);
                            } else {
                                let initial = name
                                    .trim()
                                    .chars()
                                    .next()
                                    .unwrap_or('?')
                                    .to_uppercase()
                                    .to_string();
                                ui.painter().text(
                                    rect.center(),
                                    Align2::CENTER_CENTER,
                                    initial,
                                    FontId::proportional(20.),
                                    colors.accent,
                                );
                            }
                            clicked = response
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .on_hover_text("Профиль контакта")
                                .clicked();
                        }
                        ui.button(label(name, 24., colors.accent).strong())
                            .on_hover_text("Данные чата")
                            .clicked()
                            || clicked
                    })
                    .inner;
                if open {
                    s.page = Page::Details;
                    return;
                }
                #[cfg(windows)]
                if card.is_some() && ui.button("Привязать телефон по QR").clicked()
                {
                    self.command(Command::Devices);
                    return;
                }
                ui.label(label(
                    if s.radio {
                        "Сквозное шифрование · срок хранения 7 дней"
                    } else {
                        "После знакомства обмен автоматический · хранение 7 дней"
                    },
                    14.,
                    colors.muted,
                ));
                ui.separator();
                let mut file_action: Option<Command> = None;
                #[cfg(not(windows))]
                field(
                    ui,
                    &mut s.file_path,
                    "Путь к файлу для отправки или сохранения",
                    false,
                );
                if let Some((peer, path)) = &s.pending_file
                    && *peer == id
                {
                    ui.label(format!(
                        "Отправить файл «{}» в «{name}»?",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    let (send, cancel) = ui
                        .horizontal(|ui| {
                            (
                                ui.button("Отправить файл").clicked(),
                                ui.button("Отмена").clicked(),
                            )
                        })
                        .inner;
                    if send || cancel {
                        let file = path.clone();
                        s.pending_file = None;
                        if send {
                            self.command(Command::File(id, file));
                        }
                        return;
                    }
                }
                ScrollArea::vertical()
                    .id_salt(id)
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .max_height(ui.available_height() - 76.)
                    .show(ui, |ui| {
                        let mut empty = true;
                        for m in s.messages.iter().filter(|m| m.peer == id) {
                            empty = false;
                            let width = ui.available_width() * 0.73;
                            ui.with_layout(
                                if m.outgoing {
                                    Layout::right_to_left(Align::Min)
                                } else {
                                    Layout::left_to_right(Align::Min)
                                },
                                |ui| {
                                    let bubble = Frame::new()
                                        .corner_radius(14)
                                        .inner_margin(13)
                                        .fill(if m.outgoing {
                                            colors.mint
                                        } else {
                                            colors.surface
                                        })
                                        .show(ui, |ui| {
                                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                                ui.set_max_width(width);
                                                if room.is_some() && !m.outgoing {
                                                    ui.label(label(
                                                        s.contacts
                                                            .iter()
                                                            .find(|c| c.id() == m.author)
                                                            .map_or("Участник", Card::name),
                                                        14.,
                                                        colors.accent,
                                                    ));
                                                }
                                                #[cfg(windows)]
                                                if let Some((filename, bytes)) = &m.file
                                                    && ui.button("Сохранить файл").clicked()
                                                    && let Some(p) = rfd::FileDialog::new()
                                                        .set_file_name(filename)
                                                        .save_file()
                                                {
                                                    file_action =
                                                        Some(Command::SaveFile(p, bytes.clone()));
                                                }
                                                #[cfg(not(windows))]
                                                if let Some((_, bytes)) = &m.file
                                                    && ui.button("Сохранить файл").clicked()
                                                    && !s.file_path.is_empty()
                                                {
                                                    file_action = Some(Command::SaveFile(
                                                        s.file_path.clone().into(),
                                                        bytes.clone(),
                                                    ));
                                                }
                                                ui.add(Label::new(&m.text).wrap().selectable(true));
                                                if m.counts != [0; 5] {
                                                    ui.horizontal_wrapped(|ui| {
                                                        for (i, &n) in m.counts.iter().enumerate() {
                                                            if n > 0 {
                                                                ui.label(label(
                                                                    format!(
                                                                        "{} {n}",
                                                                        reaction_name(ui, i)
                                                                    ),
                                                                    14.,
                                                                    colors.accent,
                                                                ));
                                                            }
                                                        }
                                                    });
                                                }
                                                let t = m.timestamp / 60000;
                                                ui.label(label(
                                                    format!(
                                                        "{}  ·  {:02}:{:02} UTC",
                                                        if m.outgoing {
                                                            m.delivery.label()
                                                        } else {
                                                            "Получено"
                                                        },
                                                        t / 60 % 24,
                                                        t % 60
                                                    ),
                                                    12.,
                                                    colors.muted,
                                                ));
                                            });
                                        });
                                    if let Some(post) = m.post_id
                                        && reaction_hold(
                                            ui.ctx(),
                                            bubble.response.rect.intersect(ui.clip_rect()),
                                            post,
                                            &mut s.holding,
                                        )
                                    {
                                        s.picker = Some(post);
                                    }
                                },
                            );
                        }
                        if empty {
                            ui.label(label("Здесь появятся ваши сообщения.", 16., colors.muted));
                        }
                    });
                if let Some(post) = s.picker {
                    let mut open = true;
                    if let Some(m) = s
                        .messages
                        .iter()
                        .find(|m| m.peer == id && m.post_id == Some(post))
                    {
                        Window::new("Реакции · до двух")
                            .open(&mut open)
                            .collapsible(false)
                            .resizable(false)
                            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                            .show(ui.ctx(), |ui| {
                                for i in 0..5 {
                                    let selected = m.mine & (1 << i) != 0;
                                    let button =
                                        Button::new(reaction_name(ui, i)).selected(selected);
                                    if ui
                                        .add_enabled(selected || m.mine.count_ones() < 2, button)
                                        .clicked()
                                    {
                                        file_action = Some(Command::React(id, post, i));
                                        s.picker = None;
                                    }
                                }
                                ui.small("Нажмите выбранную реакцию, чтобы снять её.");
                            });
                    } else {
                        open = false;
                    }
                    if !open || ui.input(|i| i.key_pressed(Key::Escape)) {
                        s.picker = None;
                    }
                }
                let draft = s.drafts.entry(id).or_default();
                let mut send = false;
                ui.horizontal(|ui| {
                    #[cfg(windows)]
                    if ui
                        .button("Файл")
                        .on_hover_text("Отправить файл до 1 МиБ")
                        .clicked()
                        && let Some(p) = rfd::FileDialog::new().pick_file()
                    {
                        s.pending_file = Some((id, p));
                    }
                    #[cfg(not(windows))]
                    if ui.button("Файл").clicked() && !s.file_path.is_empty() {
                        s.pending_file = Some((id, s.file_path.clone().into()));
                    }
                    let w = ui.available_width() - 132.;
                    let r = ui.add(
                        TextEdit::singleline(draft)
                            .hint_text("Сообщение")
                            .desired_width(w - 26.)
                            .margin(Margin::symmetric(12, 13)),
                    );
                    send = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    send |= primary(ui, "Отправить", 120., colors.accent);
                    if send {
                        r.request_focus();
                    }
                });
                if let Some(cmd) = file_action {
                    self.command(cmd);
                    return;
                }
                if send && !draft.trim().is_empty() {
                    if draft.len() > 4096 {
                        s.notice = "Максимальный размер — 4096 байтов.".into();
                        return;
                    }
                    let text = draft.trim().to_owned();
                    self.command(Command::Send(id, text));
                }
            }
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let colors = palette(self.dark, self.accent_blue);
        self.receive(ctx);
        #[cfg(windows)]
        if self.background
            && self.state.me.is_some()
            && let Some(tray) = &self.tray
        {
            tray.hide_on_close(ctx);
        }
        if self.state.me.is_none() {
            self.login(ctx);
            return;
        }
        self.sidebar(ctx);
        CentralPanel::default()
            .frame(Frame::new().fill(colors.bg).inner_margin(26))
            .show(ctx, |ui| {
                if self.state.busy {
                    ui.spinner();
                    return;
                }
                if !self.state.notice.is_empty() {
                    let success = self.state.notice.starts_with("Обмен завершён")
                        || self.state.notice.starts_with("QR-код сохранён");
                    ui.label(label(
                        &self.state.notice,
                        15.,
                        if success { colors.accent } else { colors.error },
                    ));
                }
                self.main_panel(ui);
            });
    }
}
