use super::constants::{EXT_SESSION_LOCK_SURFACE_V1_MAX_VERSION, EXT_SESSION_LOCK_V1_NAME};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::session_lock::ObjectInteface as SessionLockObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `ext_session_lock_v1.get_lock_surface`.
///
/// Opcode 1; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_lock_surface">
///       <description summary="create a lock surface for a given output">
///         The client is expected to create lock surfaces for all outputs
///         currently present and any new outputs as they are advertised. These
///         won't be displayed by the compositor unless the lock is successful
///         and the locked event is sent.
///
///         Providing a wl_surface which already has a role or already has a buffer
///         attached or committed is a protocol error, as is attaching/committing
///         a buffer before the first ext_session_lock_surface_v1.configure event.
///
///         Attempting to create more than one lock surface for a given output
///         is a duplicate_output protocol error.
///       </description>
///       <arg name="id" type="new_id" interface="ext_session_lock_surface_v1" />
///       <arg name="surface" type="object" interface="wl_surface" />
///       <arg name="output" type="object" interface="wl_output" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ExtSessionLockV1GetLockSurfaceRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// Wire argument `surface`.
    pub surface: u32,
    /// Wire argument `output`.
    pub output: u32,
}
impl ExtSessionLockV1GetLockSurfaceRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ExtSessionLockV1GetLockSurfaceRequest {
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
impl InterfaceReader for ExtSessionLockV1GetLockSurfaceRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::SessionLock(SessionLockObjectInteface::ExtSessionLockV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        let surface = reader.next_u32().await?;
        let output = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = SessionLockObjectInteface::ExtSessionLockSurfaceV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::SessionLock(interface_type),
                interface
                    .version()
                    .min(EXT_SESSION_LOCK_SURFACE_V1_MAX_VERSION),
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
            output,
        })
    }
}
impl CommandWriter for ExtSessionLockV1GetLockSurfaceRequest {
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
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            EXT_SESSION_LOCK_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = SessionLockObjectInteface::ExtSessionLockSurfaceV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::SessionLock(interface_type),
                interface
                    .version()
                    .min(EXT_SESSION_LOCK_SURFACE_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.surface).await?;
        writer.next_u32(self.output).await?;
        Ok(())
    }
}
