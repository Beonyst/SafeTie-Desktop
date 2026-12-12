#![forbid(unsafe_code)]
use anyhow::{Result, bail, ensure};
use daemon::run;
use identity::{Card, ContactStore, Id};
use std::io::IsTerminal;
use storage::Vault;
use sync::Node;
use zeroize::Zeroizing;
fn hex(id: Id) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}
fn parse<const N: usize>(s: &str) -> Result<[u8; N]> {
    let s = s.replace(':', "");
    ensure!(s.len() == N * 2 && s.is_ascii(), "invalid hex length");
    let mut bytes = [0; N];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)?
    }
    Ok(bytes)
}
fn show(card: &Card) -> Result<()> {
    println!(
        "{:?} id={} fingerprint={}",
        card.name(),
        hex(card.id()),
        hex(card.digest()?)
    );
    Ok(())
}
fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        bail!(
            "daemon DB init NAME MAC | id | qr PNG | scan PNG | add PNG FINGERPRINT | list | remove ID | send ID | inbox | run"
        )
    };
    let cmd = args.collect::<Vec<_>>();
    let cmd = cmd.iter().map(String::as_str).collect::<Vec<_>>();
    if let ["scan", file] = cmd.as_slice() {
        show(&Card::scan(file.as_ref())?)?;
        return Ok(());
    }
    let pass = if std::io::stdin().is_terminal() {
        Zeroizing::new(rpassword::prompt_password("Vault password: ")?)
    } else {
        let mut line = Zeroizing::new(String::new());
        std::io::stdin().read_line(&mut line)?;
        let len = line.trim_end_matches(['\r', '\n']).len();
        line.truncate(len);
        line
    };
    let text = if matches!(cmd.as_slice(), ["send", _]) {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        line.trim_end().to_owned()
    } else {
        String::new()
    };
    tokio::runtime::Runtime::new()?.block_on(async move {
        let init = match cmd.as_slice() {
            ["init", name, addr] => Some((name.to_string(), parse(addr)?)),
            _ => None,
        };
        let v = Vault::unlock(path.into(), pass).await?;
        let me = v.identity(init).await?;
        let node = Node::new(v.clone(), me.clone());
        match cmd.as_slice() {
            ["init", _, _] | ["id"] => show(me.card())?,
            ["qr", file] => {
                let file = std::path::PathBuf::from(file);
                crypto::blocking(move || me.card().render(&file)).await?;
            }
            ["add", file, id] => {
                let file = std::path::PathBuf::from(file);
                let card = crypto::blocking(move || Card::scan(&file)).await?;
                ensure!(
                    card.id() != me.card().id() && card.address() != me.card().address(),
                    "self contact"
                );
                v.add(card, parse(id)?).await?;
                tracing::info!("contact pinned");
            }
            ["list"] => {
                for c in v.contacts().await? {
                    show(&c)?
                }
            }
            ["remove", id] => v.remove(parse(id)?).await?,
            ["send", id] => {
                node.send(parse(id)?, text).await?;
                tracing::info!("queued");
            }
            ["inbox"] => {
                for (id, text) in node.inbox().await? {
                    println!("{} {text:?}", hex(id))
                }
            }
            ["run"] => run(v, me, node).await?,
            _ => bail!("invalid command"),
        };
        Ok(())
    })
}
