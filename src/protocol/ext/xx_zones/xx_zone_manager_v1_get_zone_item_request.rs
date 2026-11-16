use super::constants::{XX_ZONE_ITEM_V1_MAX_VERSION, XX_ZONE_MANAGER_V1_NAME};

use super::ObjectInteface as XxZonesObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `xx_zone_manager_v1.get_zone_item`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_zone_item">
///       <description summary="create a positionable item representing a toplevel">
///         Create a new positionable zone item from an 'xdg_toplevel'.
///         The resulting wrapper object can then be used to position the
///         toplevel window in a zone.
///       </description>
///       <arg name="id" type="new_id" interface="xx_zone_item_v1" />
///       <arg name="toplevel" type="object" interface="xdg_toplevel" summary="the toplevel window" />
///     </request>
/// ```
#[derive(Debug)]
pub struct XxZoneManagerV1GetZoneItemRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// the toplevel window.
    pub toplevel: u32,
}
impl XxZoneManagerV1GetZoneItemRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for XxZoneManagerV1GetZoneItemRequest {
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
impl InterfaceReader for XxZoneManagerV1GetZoneItemRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxZones(XxZonesObjectInteface::XxZoneManagerV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        let toplevel = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = XxZonesObjectInteface::XxZoneItemV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::XxZones(interface_type),
                interface.version().min(XX_ZONE_ITEM_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self {
            object_id,
            id,
            toplevel,
        })
    }
}
impl CommandWriter for XxZoneManagerV1GetZoneItemRequest {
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
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            XX_ZONE_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxZones(XxZonesObjectInteface::XxZoneManagerV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = XxZonesObjectInteface::XxZoneItemV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::XxZones(interface_type),
                interface.version().min(XX_ZONE_ITEM_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.toplevel).await?;
        Ok(())
    }
}
