use super::constants::XX_ZONE_ITEM_V1_NAME;

use super::ObjectInteface as XxZonesObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `xx_zone_item_v1.position`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// ```xml
/// <event name="position">
///       <description summary="notify about the position of an item">
///         This event notifies the client of the current position (x, y) of
///         the item's frame relative to its zone.
///         Coordinates are relative to the zone this item belongs to, and only
///         valid within it.
///         Negative coordinates are possible, if the user has moved an item
///         surface beyond the zone's top-left boundary.
///
///         This event is sent in response to a 'set_position' request,
///         or if the item position has been changed by other means
///         (e.g. user interaction or compositor involvement).
///
///         This event can only be emitted if the item is currently associated
///         with a zone.
///       </description>
///       <arg name="x" type="int" summary="current x position relative to zone" />
///       <arg name="y" type="int" summary="current y position relative to zone" />
///     </event>
/// ```
#[derive(Debug)]
pub struct XxZoneItemV1PositionEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// current x position relative to zone.
    pub x: i32,
    /// current y position relative to zone.
    pub y: i32,
}
impl XxZoneItemV1PositionEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for XxZoneItemV1PositionEvent {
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
impl InterfaceReader for XxZoneItemV1PositionEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxZones(XxZonesObjectInteface::XxZoneItemV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let x = reader.next_i32().await?;
        let y = reader.next_i32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, x, y })
    }
}
impl CommandWriter for XxZoneItemV1PositionEvent {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4), Some(4)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface =
            Self::writer_event_interface(state, self.object_id, XX_ZONE_ITEM_V1_NAME, Self::SINCE)?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxZones(XxZonesObjectInteface::XxZoneItemV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_i32(self.x).await?;
        writer.next_i32(self.y).await?;
        Ok(())
    }
}
