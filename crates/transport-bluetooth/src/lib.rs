#![forbid(unsafe_code)]
/// Private dynamic LE protocol service multiplexer.
pub const PSM: u16 = 0x0081;
#[cfg(target_os = "linux")]
pub use linux::Bluetooth;
#[cfg(target_os = "linux")]
mod linux {
    use super::PSM;
    use async_trait::async_trait;
    use bluer::{
        Adapter, AdapterEvent, Address, AddressType, DiscoveryFilter, DiscoveryTransport, Session,
        adv::{Advertisement, AdvertisementHandle},
        l2cap::{SeqPacket, SeqPacketListener, SocketAddr},
    };
    use crypto::{Error, Result};
    use futures::{StreamExt, pin_mut};
    use transport_api::{Connection, Link, PeerInfo, Transport};
    fn addr(p: PeerInfo) -> SocketAddr {
        SocketAddr {
            addr: Address(p.0),
            addr_type: AddressType::LePublic,
            psm: PSM,
            cid: 0,
        }
    }
    fn unavailable(_: bluer::Error) -> Error {
        Error::Limit
    }
    /// BlueZ LE credit-based channel listener and scanner.
    pub struct Bluetooth {
        adapter: Adapter,
        listener: SeqPacketListener,
        _adv: AdvertisementHandle,
        allowed: Vec<PeerInfo>,
    }
    impl Bluetooth {
        /// Start advertising on the configured powered public-address adapter.
        pub async fn start(local: PeerInfo, allowed: Vec<PeerInfo>) -> Result<Self> {
            let adapter = Session::new()
                .await
                .map_err(unavailable)?
                .default_adapter()
                .await
                .map_err(unavailable)?;
            if adapter.address().await.map_err(unavailable)?.0 != local.0 {
                return Err(Error::Invalid);
            }
            adapter
                .set_discovery_filter(DiscoveryFilter {
                    transport: DiscoveryTransport::Le,
                    ..Default::default()
                })
                .await
                .map_err(unavailable)?;
            let listener = SeqPacketListener::bind(addr(local)).await?;
            let adv = adapter
                .advertise(Advertisement {
                    discoverable: Some(true),
                    ..Default::default()
                })
                .await
                .map_err(unavailable)?;
            Ok(Self {
                adapter,
                listener,
                _adv: adv,
                allowed,
            })
        }
    }
    struct Channel(SeqPacket);
    #[async_trait]
    impl Link for Channel {
        async fn write(&mut self, bytes: &[u8]) -> Result<()> {
            let mtu = self.0.send_mtu()?;
            if mtu == 0 {
                return Err(Error::Limit);
            }
            for part in bytes.chunks(mtu) {
                if self.0.send(part).await? != part.len() {
                    return Err(Error::Invalid);
                }
            }
            Ok(())
        }
        async fn read(&mut self, mut bytes: &mut [u8]) -> Result<()> {
            let mut packet = vec![0; self.0.recv_mtu()?];
            while !bytes.is_empty() {
                let n = self.0.recv(&mut packet).await?;
                if n == 0 || n > bytes.len() {
                    return Err(Error::Invalid);
                }
                bytes[..n].copy_from_slice(&packet[..n]);
                bytes = &mut bytes[n..];
            }
            Ok(())
        }
    }
    #[async_trait]
    impl Transport for Bluetooth {
        async fn connect(&self, p: &PeerInfo) -> Result<Connection> {
            if !self.allowed.contains(p) {
                return Err(Error::Invalid);
            }
            let events = self.adapter.discover_devices().await.map_err(unavailable)?;
            pin_mut!(events);
            while let Some(event) = events.next().await {
                if matches!(event,AdapterEvent::DeviceAdded(a) if a.0==p.0) {
                    return Ok(Connection {
                        peer: *p,
                        link: Box::new(Channel(SeqPacket::connect(addr(*p)).await?)),
                    });
                }
            }
            Err(Error::Limit)
        }
        async fn accept(&self) -> Result<Connection> {
            loop {
                let (link, a) = self.listener.accept().await?;
                let peer = PeerInfo(a.addr.0);
                if a.addr_type == AddressType::LePublic && self.allowed.contains(&peer) {
                    return Ok(Connection {
                        peer,
                        link: Box::new(Channel(link)),
                    });
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn dynamic_psm() {
        assert!((0x80..=0xff).contains(&super::PSM));
    }
}
