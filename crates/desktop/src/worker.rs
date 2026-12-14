//! Serial command processor. No database or cryptography on the render thread.
use crypto::{Error, Result};
use eframe::egui;
use identity::{Card, ContactStore, Id};
use std::{path::PathBuf, sync::mpsc, time::Duration};
use storage::Vault;
use sync::Node;
use sync::chat::Timeline;
use zeroize::Zeroizing;

pub enum Command {
    #[cfg(windows)]
    Hello(crate::hello::Challenge),
    #[cfg(windows)]
    ConfigureHello(Option<crate::hello::Challenge>),
    Unlock(Zeroizing<String>, Option<(String, [u8; 6])>),
    Scan(PathBuf),
    Add(Box<Card>),
    Remove(Id),
    Send(Id, String),
    React(Id, Id, usize),
    Profile(String, Avatar, bool),
    WatchProfile(Option<Id>),
    Group(String, Vec<Id>),
    File(Id, PathBuf),
    SaveFile(PathBuf, Vec<u8>),
    Export(PathBuf),
    #[cfg(windows)]
    Devices,
    #[cfg(windows)]
    Exchange(Option<Id>, String, String),
    Delete,
    Lock,
}
pub enum Avatar {
    Keep,
    Clear,
    Load(PathBuf),
}
fn photo(profile: &storage::Profile) -> Result<Option<egui::ColorImage>> {
    if profile.avatar().is_empty() {
        return Ok(None);
    }
    let rgba = image::load_from_memory(profile.avatar())
        .map_err(|_| Error::Invalid)?
        .into_rgba8();
    Ok(Some(egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    )))
}
pub enum Event {
    Profile(Option<egui::ColorImage>),
    ContactProfile(Id, String, Option<egui::ColorImage>),
    #[cfg(windows)]
    HelloChanged(bool),
    Open(
        Box<Card>,
        egui::ColorImage,
        String,
        Option<egui::ColorImage>,
        bool,
    ),
    Preview(Box<Card>),
    Snapshot(Vec<Card>, Timeline),
    Created(Id),
    FileSaved,
    Sent(Id),
    Removed(Id),
    Saved,
    Locked,
    Deleted,
    Error(&'static str),
    Added,
    #[cfg(windows)]
    Paired(Vec<(String, String)>),
    #[cfg(windows)]
    Synced,
    RadioStopped,
}
pub struct Client {
    pub commands: mpsc::Sender<Command>,
    pub events: mpsc::Receiver<Event>,
}
struct Account {
    vault: Vault,
    node: Node,

    card: Card,
    radio: Option<tokio::task::JoinHandle<()>>,
}
impl Drop for Account {
    fn drop(&mut self) {
        if let Some(task) = self.radio.take() {
            task.abort()
        }
    }
}
impl Client {
    pub fn start(path: PathBuf, ctx: egui::Context) -> Self {
        let (commands, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        std::thread::spawn(move || {
            let emit = |event| {
                let _ = tx.send(event);
                ctx.request_repaint();
            };
            let Ok(rt) = tokio::runtime::Runtime::new() else {
                emit(Event::Error("Не удалось запустить фоновую службу"));
                return;
            };
            let mut account: Option<Account> = None;
            let mut previous = Vec::new();
            let mut watched: Option<(Id, u64)> = None;
            loop {
                let cmd = match rx.recv_timeout(Duration::from_secs(3)) {
                    Ok(c) => Some(c),
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(_) if account.is_some() => None,
                    Err(_) => continue,
                };
                let refresh_only = cmd.is_none();
                #[cfg(windows)]
                let opening = matches!(&cmd, Some(Command::Unlock(..) | Command::Hello(_)));
                let operation = match &cmd {
                    #[cfg(windows)]
                    Some(Command::Hello(_) | Command::ConfigureHello(_)) => {
                        "Windows Hello недоступен или проверка отменена. Используйте пароль."
                    }
                    Some(Command::Unlock(..)) => {
                        "Проверьте пароль и убедитесь, что профиль не открыт в другом процессе."
                    }
                    #[cfg(windows)]
                    Some(Command::Devices | Command::Exchange(..)) => {
                        "Обмен не удался. Откройте код встречи на телефоне и разрешите обнаружение."
                    }
                    Some(Command::Scan(_)) => {
                        "QR-код не распознан. Нужен PNG с одной карточкой контакта."
                    }
                    Some(Command::Add(_)) => {
                        "Не удалось добавить контакт. Проверьте адрес и список контактов."
                    }
                    Some(Command::File(..)) => {
                        "Не удалось отправить файл. Максимум 1 МиБ. Проверьте очередь и контакты."
                    }
                    Some(Command::Group(..)) => {
                        "Не удалось создать чат. Проверьте название и участников."
                    }
                    Some(Command::Profile(..)) => {
                        "Проверьте описание и изображение. Нужен PNG или JPEG до 8 МиБ."
                    }
                    Some(Command::React(..)) => {
                        "Не удалось отправить реакцию. Максимум две на сообщение."
                    }
                    Some(Command::Send(..)) => {
                        "Не удалось поставить сообщение в очередь. Проверьте размер и свободное место."
                    }
                    _ => "Операция не выполнена. Проверьте доступ к файлу.",
                };
                let result: Result<()> = rt.block_on(async {
                    let login = match cmd {
                        Some(Command::Unlock(pass, init)) => {
                            Ok((Vault::unlock(path.clone(), pass).await?, init))
                        }
                        #[cfg(windows)]
                        Some(Command::Hello(challenge)) => {
                            let key = crate::hello::unlock(&path, challenge)?;
                            Ok((Vault::resume(path.clone(), key).await?, None))
                        }
                        other => Err(other),
                    };
                    match login {
                        Ok((vault, init)) => {
                            let me = vault.identity(init).await?;
                            let card = me.card().clone();
                            let node = Node::new(vault.clone(), me.clone());
                            let image = card.qr_image()?;
                            let qr = egui::ColorImage::from_gray(
                                [image.width() as usize, image.height() as usize],
                                image.as_raw(),
                            );
                            let radio = if cfg!(all(target_os = "linux", not(test))) {
                                let (v, n, t, c) =
                                    (vault.clone(), node.clone(), tx.clone(), ctx.clone());
                                let me = me.clone();
                                Some(tokio::spawn(async move {
                                    let _ = daemon::run(v, me, n).await;
                                    let _ = t.send(Event::RadioStopped);
                                    c.request_repaint();
                                }))
                            } else {
                                None
                            };
                            #[cfg(windows)]
                            let radio = if cfg!(test) {
                                radio
                            } else {
                                Some(tokio::spawn(crate::rfcomm::auto(
                                    node.clone(),
                                    vault.clone(),
                                )))
                            };
                            let profile = vault.profile().await?;
                            emit(Event::Open(
                                Box::new(card.clone()),
                                qr,
                                profile.bio().to_owned(),
                                photo(&profile)?,
                                profile.shared,
                            ));
                            account = Some(Account {
                                vault,
                                node,

                                card,
                                radio,
                            });
                        }
                        Err(Some(mode @ (Command::Lock | Command::Delete))) => {
                            if let Some(task) = account.as_mut().and_then(|a| a.radio.take()) {
                                task.abort();
                                let _ = task.await;
                            }
                            account = None;
                            previous.clear();
                            watched = None;
                            if matches!(mode, Command::Delete) {
                                #[cfg(windows)]
                                if crate::hello::forget(&path).is_err() {
                                    emit(Event::Locked);
                                    return Err(Error::Storage);
                                }
                                if std::fs::remove_file(&path).is_err() {
                                    emit(Event::Locked);
                                    return Err(Error::Storage);
                                }
                                emit(Event::Deleted);
                            } else {
                                emit(Event::Locked);
                            }
                            return Ok(());
                        }
                        Err(other) => {
                            let a = account.as_ref().ok_or(Error::Invalid)?;
                            match other {
                                #[cfg(windows)]
                                Some(Command::ConfigureHello(challenge)) => {
                                    let enabled = challenge.is_some();
                                    if let Some(challenge) = challenge {
                                        crate::hello::enroll(
                                            &path,
                                            challenge,
                                            a.vault.session_key(),
                                        )?;
                                    } else {
                                        crate::hello::forget(&path)?;
                                    }
                                    emit(Event::HelloChanged(enabled));
                                    return Ok(());
                                }
                                #[cfg(windows)]
                                Some(Command::Devices) => {
                                    let list = tokio::time::timeout(
                                        Duration::from_secs(10),
                                        crate::rfcomm::nearby(),
                                    )
                                    .await
                                    .map_err(|_| Error::Limit)??;
                                    emit(Event::Paired(list));
                                    return Ok(());
                                }
                                #[cfg(windows)]
                                Some(Command::Exchange(id, device, code)) => {
                                    let card = if let Some(id) = id {
                                        Some(a.vault.find(id).await?.ok_or(Error::Invalid)?)
                                    } else {
                                        None
                                    };
                                    let secret = if let Some(c) = &card {
                                        sync::meeting::qr_code(c)?
                                    } else {
                                        code
                                    };
                                    tokio::time::timeout(
                                        Duration::from_secs(30),
                                        crate::rfcomm::exchange(
                                            &a.node,
                                            card,
                                            &device,
                                            Some(secret),
                                        ),
                                    )
                                    .await
                                    .map_err(|_| Error::Limit)??;
                                    emit(Event::Synced);
                                }
                                Some(Command::Add(c)) => {
                                    if c.id() == a.card.id() || c.address() == a.card.address() {
                                        return Err(Error::Invalid);
                                    }
                                    let digest = c.digest()?;
                                    a.vault.add(*c, digest).await?;
                                    emit(Event::Added);
                                }
                                Some(Command::Scan(p)) => {
                                    emit(Event::Preview(Box::new(Card::scan(&p)?)));
                                    return Ok(());
                                }
                                Some(Command::Export(p)) => {
                                    a.card.render(&p)?;
                                    emit(Event::Saved);
                                    return Ok(());
                                }
                                Some(Command::Remove(id)) => {
                                    a.vault.remove(id).await?;
                                    emit(Event::Removed(id));
                                }
                                Some(Command::React(id, post, index)) => {
                                    a.node.react(id, post, index).await?
                                }
                                Some(Command::WatchProfile(None)) => {
                                    watched = None;
                                    return Ok(());
                                }
                                Some(Command::WatchProfile(Some(id))) => {
                                    watched = None;
                                    let profile = a.vault.contact_profile(id).await?;
                                    watched = Some((id, profile.revision()));
                                    emit(Event::ContactProfile(
                                        id,
                                        profile.bio().to_owned(),
                                        photo(&profile)?,
                                    ));
                                    return Ok(());
                                }
                                Some(Command::Profile(bio, avatar, shared)) => {
                                    let mut profile = a.vault.profile().await?;
                                    let bytes = match avatar {
                                        Avatar::Keep => None,
                                        Avatar::Clear => Some(vec![]),
                                        Avatar::Load(path) => {
                                            use tokio::io::AsyncReadExt;
                                            let mut data = vec![];
                                            tokio::fs::File::open(path)
                                                .await?
                                                .take(storage::MAX_AVATAR as u64 + 1)
                                                .read_to_end(&mut data)
                                                .await?;
                                            if data.is_empty() {
                                                return Err(Error::Invalid);
                                            }
                                            Some(data)
                                        }
                                    };
                                    profile.shared = shared;
                                    profile.update(bio, bytes.as_deref())?;
                                    let image = photo(&profile)?;
                                    a.vault.save_profile(profile).await?;
                                    emit(Event::Profile(image));
                                    return Ok(());
                                }
                                Some(Command::Send(id, text)) => {
                                    a.node.post(id, None, text.into_bytes()).await?;
                                    emit(Event::Sent(id));
                                }
                                Some(Command::Group(name, ids)) => {
                                    emit(Event::Created(a.node.create_room(name, ids).await?));
                                }
                                Some(Command::File(id, path)) => {
                                    let name = path
                                        .file_name()
                                        .and_then(|v| v.to_str())
                                        .ok_or(Error::Invalid)?
                                        .to_owned();
                                    use tokio::io::AsyncReadExt;
                                    let mut bytes = Vec::new();
                                    tokio::fs::File::open(path)
                                        .await?
                                        .take(sync::chat::MAX_FILE as u64 + 1)
                                        .read_to_end(&mut bytes)
                                        .await?;
                                    a.node.post(id, Some(name), bytes).await?;
                                }
                                Some(Command::SaveFile(path, bytes)) => {
                                    tokio::fs::write(path, bytes).await?;
                                    emit(Event::FileSaved);
                                }
                                None => {}
                                _ => return Err(Error::Invalid),
                            }
                        }
                    }
                    let a = account.as_ref().ok_or(Error::Invalid)?;
                    if let Some((id, last)) = watched {
                        let profile = a.vault.contact_profile(id).await?;
                        if last != profile.revision() {
                            emit(Event::ContactProfile(
                                id,
                                profile.bio().to_owned(),
                                photo(&profile)?,
                            ));
                            watched = Some((id, profile.revision()));
                        }
                    }
                    let timeline = a.node.timeline().await?;
                    let messages = &timeline.items;
                    #[cfg(windows)]
                    if !opening
                        && !cfg!(test)
                        && messages.iter().any(|m| {
                            !m.outgoing
                                && !previous.iter().any(|(id, time, _, _, _)| {
                                    *id == m.peer && *time == m.timestamp
                                })
                        })
                    {
                        let _ = crate::tray::notify();
                    }
                    let stamp: Vec<_> = messages
                        .iter()
                        .map(|m| {
                            (
                                m.peer,
                                m.timestamp,
                                m.delivery,
                                m.revision,
                                m.file.is_some(),
                            )
                        })
                        .collect();
                    if !refresh_only || stamp != previous {
                        previous = stamp;
                        emit(Event::Snapshot(a.vault.contacts().await?, timeline));
                    }
                    Ok(())
                });
                if result.is_err() {
                    emit(Event::Error(operation))
                }
            }
        });
        Self { commands, events }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_roundtrip() {
        let base = std::env::temp_dir().join(format!(
            "ryadom-{:x}",
            u64::from_le_bytes(crypto::random().unwrap())
        ));
        let path = base.with_extension("redb");
        let qr = base.with_extension("png");
        let b = identity::Identity::restore([9; 32].into(), "Боб".into(), [9; 6]).unwrap();
        b.card().render(&qr).unwrap();
        let client = Client::start(path.clone(), egui::Context::default());
        let send = |cmd| client.commands.send(cmd).unwrap();
        let next = || loop {
            let e = client.events.recv_timeout(Duration::from_secs(30)).unwrap();
            if !matches!(e, Event::RadioStopped) {
                break e;
            }
        };
        let pass = || Zeroizing::new("temporary-test-phrase".into());
        send(Command::Unlock(pass(), Some(("Анна".into(), [1; 6]))));
        assert!(matches!(next(), Event::Open(..)));
        assert!(matches!(next(), Event::Snapshot(..)));
        send(Command::Profile(
            "Проверка".into(),
            Avatar::Load(qr.clone()),
            true,
        ));
        assert!(matches!(next(), Event::Profile(Some(_))));
        send(Command::Scan(qr.clone()));
        let Event::Preview(c) = next() else {
            panic!("QR")
        };
        assert!(c.as_ref() == b.card());
        send(Command::Add(c));
        assert!(matches!(next(), Event::Added));
        assert!(matches!(next(),Event::Snapshot(v,_) if v.len()==1));
        send(Command::WatchProfile(Some(b.card().id())));
        assert!(
            matches!(next(),Event::ContactProfile(id,bio,None) if id==b.card().id() && bio.is_empty())
        );
        send(Command::Send(b.card().id(), "secret-outgoing".into()));
        assert!(matches!(next(), Event::Sent(_)));
        assert!(matches!(next(),Event::Snapshot(_,m) if m.items.len()==1));
        send(Command::Lock);
        assert!(matches!(next(), Event::Locked));
        send(Command::Unlock(pass(), None));
        assert!(matches!(next(), Event::Open(_,_,bio,Some(_),true) if bio=="Проверка"));
        assert!(
            matches!(next(),Event::Snapshot(_,m) if m.items.len()==1 && m.items[0].outgoing && m.items[0].text=="secret-outgoing")
        );
        send(Command::Lock);
        assert!(matches!(next(), Event::Locked));
        assert!(
            !std::fs::read(&path)
                .unwrap()
                .windows(15)
                .any(|s| s == b"secret-outgoing")
        );
        std::fs::remove_file(qr).unwrap();
        std::fs::remove_file(path).unwrap();
    }
}
