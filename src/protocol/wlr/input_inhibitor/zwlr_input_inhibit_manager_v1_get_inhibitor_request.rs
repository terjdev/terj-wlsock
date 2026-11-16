use super::constants::{ZWLR_INPUT_INHIBIT_MANAGER_V1_NAME, ZWLR_INPUT_INHIBITOR_V1_MAX_VERSION};

use super::ObjectInteface as WlrInputInhibitorObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwlr_input_inhibit_manager_v1.get_inhibitor`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_inhibitor">
///       <description summary="inhibit input to other clients">
///         Activates the input inhibitor. As long as the inhibitor is active, the
///         compositor will not send input events to other clients.
///       </description>
///       <arg name="id" type="new_id" interface="zwlr_input_inhibitor_v1" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwlrInputInhibitManagerV1GetInhibitorRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
}
impl ZwlrInputInhibitManagerV1GetInhibitorRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwlrInputInhibitManagerV1GetInhibitorRequest {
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
impl InterfaceReader for ZwlrInputInhibitManagerV1GetInhibitorRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::WlrInputInhibitor(
                WlrInputInhibitorObjectInteface::ZwlrInputInhibitManagerV1
            )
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
            let interface_type = WlrInputInhibitorObjectInteface::ZwlrInputInhibitorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrInputInhibitor(interface_type),
                interface.version().min(ZWLR_INPUT_INHIBITOR_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self { object_id, id })
    }
}
impl CommandWriter for ZwlrInputInhibitManagerV1GetInhibitorRequest {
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
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            ZWLR_INPUT_INHIBIT_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::WlrInputInhibitor(
                WlrInputInhibitorObjectInteface::ZwlrInputInhibitManagerV1
            )
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = WlrInputInhibitorObjectInteface::ZwlrInputInhibitorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrInputInhibitor(interface_type),
                interface.version().min(ZWLR_INPUT_INHIBITOR_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        Ok(())
    }
}
