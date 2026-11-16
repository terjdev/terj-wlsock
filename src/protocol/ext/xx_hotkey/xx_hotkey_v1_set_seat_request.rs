use super::constants::XX_HOTKEY_V1_NAME;

use super::ObjectInteface as XxHotkeyObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `xx_hotkey_v1.set_seat`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// ```xml
/// <request name="set_seat">
///       <description summary="restrict the hotkey to one seat">
///         Restrict the hotkey to the given seat, or pass null for all of the
///         client's seats, virtual ones included. Optional; the default is null.
///         If the given seat is removed, the compositor sends "revoked".
///       </description>
///       <arg name="seat" type="object" interface="wl_seat" allow-null="true" summary="target seat, or null for all of the client's seats" />
///     </request>
/// ```
#[derive(Debug)]
pub struct XxHotkeyV1SetSeatRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// target seat, or null for all of the client's seats.
    pub seat: Option<u32>,
}
impl XxHotkeyV1SetSeatRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 2;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for XxHotkeyV1SetSeatRequest {
    async fn read(
        object_id: u32,
        opcode: u16,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        let interface = Self::reader_state(state)?
            .object_interface(object_id)
            .ok_or(FdReaderError::InvalidProtocol)?;
        Self::read_with_interface(object_id, opcode, interface, reader, state).await
    }
}
impl InterfaceReader for XxHotkeyV1SetSeatRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxHotkey(XxHotkeyObjectInteface::XxHotkeyV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let seat = {
            let id = reader.next_u32().await?;
            (id != 0).then_some(id)
        };
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, seat })
    }
}
impl CommandWriter for XxHotkeyV1SetSeatRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface =
            Self::writer_request_interface(state, self.object_id, XX_HOTKEY_V1_NAME, Self::SINCE)?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxHotkey(XxHotkeyObjectInteface::XxHotkeyV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.seat.unwrap_or(0)).await?;
        Ok(())
    }
}
