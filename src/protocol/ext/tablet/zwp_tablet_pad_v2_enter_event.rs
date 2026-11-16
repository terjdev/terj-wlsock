use super::constants::ZWP_TABLET_PAD_V2_NAME;

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::tablet::ObjectInteface as TabletObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `zwp_tablet_pad_v2.enter`.
///
/// Opcode 5; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <event name="enter">
///       <description summary="enter event">
///     Notification that this pad is focused on the specified surface.
///       </description>
///       <arg name="serial" type="uint" summary="serial number of the enter event" />
///       <arg name="tablet" type="object" interface="zwp_tablet_v2" summary="the tablet the pad is attached to" />
///       <arg name="surface" type="object" interface="wl_surface" summary="surface the pad is focused on" />
///     </event>
/// ```
#[derive(Debug)]
pub struct ZwpTabletPadV2EnterEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// serial number of the enter event.
    pub serial: u32,
    /// the tablet the pad is attached to.
    pub tablet: u32,
    /// surface the pad is focused on.
    pub surface: u32,
}
impl ZwpTabletPadV2EnterEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 5;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwpTabletPadV2EnterEvent {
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
impl InterfaceReader for ZwpTabletPadV2EnterEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Tablet(TabletObjectInteface::ZwpTabletPadV2)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let serial = reader.next_u32().await?;
        let tablet = reader.next_u32().await?;
        let surface = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self {
            object_id,
            serial,
            tablet,
            surface,
        })
    }
}
impl CommandWriter for ZwpTabletPadV2EnterEvent {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4), Some(4), Some(4)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        Self::writer_event_interface(state, self.object_id, ZWP_TABLET_PAD_V2_NAME, Self::SINCE)?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.serial).await?;
        writer.next_u32(self.tablet).await?;
        writer.next_u32(self.surface).await?;
        Ok(())
    }
}
