use super::constants::ZWP_FULLSCREEN_SHELL_V1_NAME;

use super::ObjectInteface as FullscreenShellObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwp_fullscreen_shell_v1.release`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// ```xml
/// <request name="release" type="destructor">
///       <description summary="release the wl_fullscreen_shell interface">
///     Release the binding from the wl_fullscreen_shell interface.
///
///     This destroys the server-side object and frees this binding.  If
///     the client binds to wl_fullscreen_shell multiple times, it may wish
///     to free some of those bindings.
///       </description>
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwpFullscreenShellV1ReleaseRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
}
impl ZwpFullscreenShellV1ReleaseRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwpFullscreenShellV1ReleaseRequest {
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
impl InterfaceReader for ZwpFullscreenShellV1ReleaseRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::FullscreenShell(FullscreenShellObjectInteface::ZwpFullscreenShellV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Self::reader_state(state)?.release_server_id(object_id);
        Ok(Self { object_id })
    }
}
impl CommandWriter for ZwpFullscreenShellV1ReleaseRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            ZWP_FULLSCREEN_SHELL_V1_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::FullscreenShell(FullscreenShellObjectInteface::ZwpFullscreenShellV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        Self::writer_state(state)?.release_server_id(self.object_id);
        Ok(())
    }
}
