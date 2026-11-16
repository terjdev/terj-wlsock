use super::constants::{ZWLR_DATA_CONTROL_DEVICE_V1_NAME, ZWLR_DATA_CONTROL_OFFER_V1_MAX_VERSION};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::wlr::data_control::ObjectInteface as WlrDataControlObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `zwlr_data_control_device_v1.data_offer`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <event name="data_offer">
///       <description summary="introduce a new wlr_data_control_offer">
///         The data_offer event introduces a new wlr_data_control_offer object,
///         which will subsequently be used in either the
///         wlr_data_control_device.selection event (for the regular clipboard
///         selections) or the wlr_data_control_device.primary_selection event (for
///         the primary clipboard selections). Immediately following the
///         wlr_data_control_device.data_offer event, the new data_offer object
///         will send out wlr_data_control_offer.offer events to describe the MIME
///         types it offers.
///       </description>
///       <arg name="id" type="new_id" interface="zwlr_data_control_offer_v1" />
///     </event>
/// ```
#[derive(Debug)]
pub struct ZwlrDataControlDeviceV1DataOfferEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
}
impl ZwlrDataControlDeviceV1DataOfferEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwlrDataControlDeviceV1DataOfferEvent {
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
impl InterfaceReader for ZwlrDataControlDeviceV1DataOfferEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::WlrDataControl(WlrDataControlObjectInteface::ZwlrDataControlDeviceV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = WlrDataControlObjectInteface::ZwlrDataControlOfferV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrDataControl(interface_type),
                interface
                    .version()
                    .min(ZWLR_DATA_CONTROL_OFFER_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, true)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self { object_id, id })
    }
}
impl CommandWriter for ZwlrDataControlDeviceV1DataOfferEvent {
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
        let interface = Self::writer_event_interface(
            state,
            self.object_id,
            ZWLR_DATA_CONTROL_DEVICE_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = WlrDataControlObjectInteface::ZwlrDataControlOfferV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrDataControl(interface_type),
                interface
                    .version()
                    .min(ZWLR_DATA_CONTROL_OFFER_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, true)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        Ok(())
    }
}
