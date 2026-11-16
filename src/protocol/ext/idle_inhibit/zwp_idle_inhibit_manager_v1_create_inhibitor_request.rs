use super::constants::{ZWP_IDLE_INHIBIT_MANAGER_V1_NAME, ZWP_IDLE_INHIBITOR_V1_MAX_VERSION};

use super::ObjectInteface as IdleInhibitObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwp_idle_inhibit_manager_v1.create_inhibitor`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="create_inhibitor">
///       <description summary="create a new inhibitor object">
///     Create a new inhibitor object associated with the given surface.
///       </description>
///       <arg name="id" type="new_id" interface="zwp_idle_inhibitor_v1" />
///       <arg name="surface" type="object" interface="wl_surface" summary="the surface that inhibits the idle behavior" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwpIdleInhibitManagerV1CreateInhibitorRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// the surface that inhibits the idle behavior.
    pub surface: u32,
}
impl ZwpIdleInhibitManagerV1CreateInhibitorRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwpIdleInhibitManagerV1CreateInhibitorRequest {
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
impl InterfaceReader for ZwpIdleInhibitManagerV1CreateInhibitorRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::IdleInhibit(IdleInhibitObjectInteface::ZwpIdleInhibitManagerV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        let surface = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = IdleInhibitObjectInteface::ZwpIdleInhibitorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::IdleInhibit(interface_type),
                interface.version().min(ZWP_IDLE_INHIBITOR_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self {
            object_id,
            id,
            surface,
        })
    }
}
impl CommandWriter for ZwpIdleInhibitManagerV1CreateInhibitorRequest {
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
            ZWP_IDLE_INHIBIT_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::IdleInhibit(IdleInhibitObjectInteface::ZwpIdleInhibitManagerV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = IdleInhibitObjectInteface::ZwpIdleInhibitorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::IdleInhibit(interface_type),
                interface.version().min(ZWP_IDLE_INHIBITOR_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.surface).await?;
        Ok(())
    }
}
