use super::constants::ZWP_TABLET_PAD_STRIP_V2_NAME;

use super::ZwpTabletPadStripV2Source;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::tablet::ObjectInteface as TabletObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `zwp_tablet_pad_strip_v2.source`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <event name="source">
///       <description summary="strip event source">
///     Source information for strip events.
///
///     This event does not occur on its own. It is sent before a
///     zwp_tablet_pad_strip_v2.frame event and carries the source information
///     for all events within that frame.
///
///     The source specifies how this event was generated. If the source is
///     zwp_tablet_pad_strip_v2.source.finger, a zwp_tablet_pad_strip_v2.stop event
///     will be sent when the user lifts their finger off the device.
///
///     This event is optional. If the source is unknown for an interaction,
///     no event is sent.
///       </description>
///       <arg name="source" type="uint" enum="source" summary="the event source" />
///     </event>
/// ```
#[derive(Debug)]
pub struct ZwpTabletPadStripV2SourceEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// the event source.
    pub source: ZwpTabletPadStripV2Source,
}
impl ZwpTabletPadStripV2SourceEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwpTabletPadStripV2SourceEvent {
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
impl InterfaceReader for ZwpTabletPadStripV2SourceEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Tablet(TabletObjectInteface::ZwpTabletPadStripV2)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let source = ZwpTabletPadStripV2Source(reader.next_u32().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, source })
    }
}
impl CommandWriter for ZwpTabletPadStripV2SourceEvent {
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
        Self::writer_event_interface(
            state,
            self.object_id,
            ZWP_TABLET_PAD_STRIP_V2_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.source.0).await?;
        Ok(())
    }
}
