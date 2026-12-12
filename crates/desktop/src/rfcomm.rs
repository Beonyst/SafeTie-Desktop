//! Paired Bluetooth Classic client for the Android listener.
use crypto::{Error, Result};
use identity::{Card, Identity};
use sync::Node;
use transport_api::{Connection, Link, PeerInfo};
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

pub async fn paired() -> Result<Vec<(String, String)>> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true).map_err(unavailable)?;
    let devices = DeviceInformation::FindAllAsyncAqsFilter(&selector)
        .map_err(unavailable)?
        .await
        .map_err(unavailable)?;
    let mut out = Vec::new();
    for i in 0..devices.Size().map_err(unavailable)? {
        let d = devices.GetAt(i).map_err(unavailable)?;
        out.push((
            d.Name().map_err(unavailable)?.to_string(),
            d.Id().map_err(unavailable)?.to_string(),
        ));
    }
    Ok(out)
}
struct Channel {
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
        if op.await.map_err(unavailable)? != n {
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
        if op.await.map_err(unavailable)? != bytes.len() as u32 {
            return Err(Error::Invalid);
        }
        Ok(())
    }
}
async fn connect(device_id: &str, uuid: [u8; 16]) -> windows::core::Result<Channel> {
    let device = BluetoothDevice::FromIdAsync(&HSTRING::from(device_id))?.await?;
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
            SocketProtectionLevel::BluetoothEncryptionWithAuthentication,
        )?
        .await?;
    let reader = DataReader::CreateDataReader(&socket.InputStream()?)?;
    let writer = DataWriter::CreateDataWriter(&socket.OutputStream()?)?;
    Ok(Channel {
        socket,
        reader,
        writer,
    })
}
pub async fn exchange(me: &Identity, node: &Node, card: &Card, device: &str) -> Result<()> {
    let uuid = protocol_btp::rfcomm_uuid(me.card(), card)?;
    let channel = connect(device, uuid).await.map_err(unavailable)?;
    let connection = Connection {
        peer: PeerInfo(card.address()),
        link: Box::new(channel),
    };
    let mut session = protocol_btp::Session::establish(connection, me, card, true).await?;
    node.sync(&mut session, true).await
}

use windows_future::IAsyncOperation;
