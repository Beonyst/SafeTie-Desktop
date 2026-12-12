#![forbid(unsafe_code)]
use anyhow::Result;
#[cfg(target_os = "linux")]
use identity::ContactStore;
use identity::Identity;
use storage::Vault;
use sync::Node;
#[cfg(not(target_os = "linux"))]
/// Run the BLE service until interrupted.
pub async fn run(_: Vault, _: Identity, _: Node) -> Result<()> {
    anyhow::bail!("BLE requires Linux with BlueZ")
}
#[cfg(target_os = "linux")]
/// Run the BLE service until interrupted.
pub async fn run(v: Vault, me: Identity, node: Node) -> Result<()> {
    use protocol_btp::Session;
    use tokio::time::{Duration, timeout};
    use transport_api::{PeerInfo, Transport};
    use transport_bluetooth::Bluetooth;
    let local = me.card().address();
    let mut tick = tokio::time::interval(Duration::from_secs(8));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let work = async {
        loop {
            let contacts = v.contacts().await?;
            let radio = Bluetooth::start(
                PeerInfo(local),
                contacts.iter().map(|c| PeerInfo(c.address())).collect(),
            )
            .await?;
            let mut outbound = contacts.iter().filter(|c| local < c.address()).cycle();
            tracing::info!(contacts = contacts.len(), "BLE ready");
            loop {
                // Both peers agree on a single dialer, even during simultaneous discovery.
                let (conn, dial) = tokio::select! {
                    r = radio.accept() => (r?, false),
                    _ = tick.tick() => {
                        if v.contacts().await? != contacts { break; }
                        let Some(p) = outbound.next() else { continue };
                        let target = PeerInfo(p.address());
                        tokio::select! {
                            r = radio.accept() => (r?, false),
                            r = timeout(Duration::from_secs(7), radio.connect(&target)) => {
                                match r {
                                    Ok(Ok(c)) => (c, true),
                                    _ => continue,
                                }
                            }
                        }
                    }
                };
                let Some(card) = contacts.iter().find(|c| c.address() == conn.peer.0) else {
                    continue;
                };
                if dial != (local < card.address())
                    || v.find(card.id()).await?.as_ref() != Some(card)
                {
                    continue;
                }
                let transfer = async {
                    let mut session = Session::establish(conn, &me, card, dial).await?;
                    node.sync(&mut session, dial).await
                };
                match timeout(Duration::from_millis(identity::LATENCY.into()), transfer).await {
                    Ok(Ok(())) => tracing::info!("sync complete"),
                    _ => tracing::warn!("sync interrupted"),
                }
            }
        }
    };
    tokio::select! {
        r = work => return r,
        r = tokio::signal::ctrl_c() => r.map_err(anyhow::Error::from),
    }?;
    Ok(())
}
