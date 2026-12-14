//! Automatic Bluetooth Classic client for the Android listener.
use crypto::{Error, Result};
use identity::Card;
use sync::Node;
use transport_api::Link;
use windows::{
    Devices::{
        Bluetooth::{BluetoothCacheMode, BluetoothDevice, Rfcomm::RfcommServiceId},
        Enumeration::DeviceInformation,
    },
    Networking::Sockets::{SocketProtectionLevel, StreamSocket},
    Storage::Streams::{DataReader, DataWriter},
    core::{GUID, HSTRING, Interface},
};
fn unavailable(_: windows::core::Error) -> Error {
    Error::Limit
}

pub async fn nearby() -> Result<Vec<(String, String)>> {
    use windows::Devices::Enumeration::DeviceWatcher;
    use windows::Foundation::TypedEventHandler;
    let list = std::sync::Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::new()));
    let mut watchers = vec![];
    for paired in [true, false] {
        let selector =
            BluetoothDevice::GetDeviceSelectorFromPairingState(paired).map_err(unavailable)?;
        let w = DeviceInformation::CreateWatcherAqsFilter(&selector).map_err(unavailable)?;
        let devices = list.clone();
        let token = w
            .Added(&TypedEventHandler::<DeviceWatcher, DeviceInformation>::new(
                move |_, d| {
                    if let Some(d) = d.as_ref()
                        && let Ok(mut map) = devices.lock()
                    {
                        map.insert(d.Id()?.to_string(), d.Name()?.to_string());
                    }
                    Ok(())
                },
            ))
            .map_err(unavailable)?;
        w.Start().map_err(unavailable)?;
        watchers.push((w, token));
    }
    tokio::time::sleep(std::time::Duration::from_secs(8)).await;
    for (w, t) in watchers {
        let _ = w.Stop();
        let _ = w.RemoveAdded(t);
    }
    let devices = list.lock().map_err(|_| Error::Limit)?;
    Ok(devices
        .iter()
        .map(|(id, name)| {
            (
                if name.is_empty() {
                    id.clone()
                } else {
                    name.clone()
                },
                id.clone(),
            )
        })
        .collect())
}
struct Channel {
    address: String,
    socket: StreamSocket,
    reader: DataReader,
    writer: DataWriter,
}
impl Drop for Channel {
    fn drop(&mut self) {
        let _ = self.socket.Close();
    }
}
#[async_trait::async_trait]
impl Link for Channel {
    async fn read(&mut self, bytes: &mut [u8]) -> Result<()> {
        let n = bytes.len() as u32;
        let op: IAsyncOperation<u32> = self
            .reader
            .LoadAsync(n)
            .map_err(unavailable)?
            .cast()
            .map_err(unavailable)?;
        if tokio::time::timeout(std::time::Duration::from_secs(30), op.into_future())
            .await
            .map_err(|_| Error::Limit)?
            .map_err(unavailable)?
            != n
        {
            return Err(Error::Invalid);
        }
        self.reader.ReadBytes(bytes).map_err(unavailable)
    }
    async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.writer.WriteBytes(bytes).map_err(unavailable)?;
        let op: IAsyncOperation<u32> = self
            .writer
            .StoreAsync()
            .map_err(unavailable)?
            .cast()
            .map_err(unavailable)?;
        if tokio::time::timeout(std::time::Duration::from_secs(30), op.into_future())
            .await
            .map_err(|_| Error::Limit)?
            .map_err(unavailable)?
            != bytes.len() as u32
        {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}
async fn connect(device_id: &str, uuid: [u8; 16]) -> windows::core::Result<Channel> {
    let device = if let Ok(mac) = device_id.parse::<u64>() {
        BluetoothDevice::FromBluetoothAddressAsync(mac)?.await?
    } else {
        BluetoothDevice::FromIdAsync(&HSTRING::from(device_id))?.await?
    };
    let service = RfcommServiceId::FromUuid(GUID::from_u128(u128::from_be_bytes(uuid)))?;
    let found = device
        .GetRfcommServicesForIdWithCacheModeAsync(&service, BluetoothCacheMode::Uncached)?
        .await?;
    let remote = found.Services()?.GetAt(0)?;
    let socket = StreamSocket::new()?;
    socket
        .ConnectWithProtectionLevelAsync(
            &remote.ConnectionHostName()?,
            &remote.ConnectionServiceName()?,
            SocketProtectionLevel::PlainSocket,
        )?
        .await?;
    let reader = DataReader::CreateDataReader(&socket.InputStream()?)?;
    let writer = DataWriter::CreateDataWriter(&socket.OutputStream()?)?;
    Ok(Channel {
        address: device.BluetoothAddress()?.to_string(),
        socket,
        reader,
        writer,
    })
}
pub async fn exchange(
    node: &Node,
    card: Option<Card>,
    device: &str,
    invite: Option<String>,
) -> Result<()> {
    let channel = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        connect(device, sync::meeting::SERVICE.to_be_bytes()),
    )
    .await
    .map_err(|_| Error::Limit)?
    .map_err(unavailable)?;
    let address = channel.address.clone();
    sync::meeting::exchange(node, Box::new(channel), true, card, invite, &address).await?;
    Ok(())
}
pub async fn auto(node: Node, v: storage::Vault) {
    use identity::ContactStore;
    use tokio::time::{Duration, sleep, timeout};
    loop {
        if let Ok(contacts) = v.contacts().await {
            for card in contacts {
                if let Ok(Some(addr)) = v.route(card.id()).await {
                    let _ = timeout(
                        Duration::from_secs(300),
                        exchange(&node, Some(card), &addr, None),
                    )
                    .await;
                }
            }
        }
        sleep(Duration::from_secs(6)).await;
    }
}
use windows_future::IAsyncOperation;
