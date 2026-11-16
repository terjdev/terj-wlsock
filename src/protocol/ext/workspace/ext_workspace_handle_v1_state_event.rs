use super::constants::EXT_WORKSPACE_HANDLE_V1_NAME;

use super::ExtWorkspaceHandleV1State;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::workspace::ObjectInteface as WorkspaceObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `ext_workspace_handle_v1.state`.
///
/// Opcode 3; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <event name="state">
///       <description summary="the state of the workspace changed">
///         This event is emitted immediately after the ext_workspace_handle_v1 is
///         created and each time the workspace state changes, either because of a
///         compositor action or because of a request in this protocol.
///
///         Missing states convey the opposite meaning, e.g. an unset active bit
///         means the workspace is currently inactive.
///       </description>
///       <arg name="state" type="uint" enum="state" />
///     </event>
/// ```
#[derive(Debug)]
pub struct ExtWorkspaceHandleV1StateEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `state`.
    pub state: ExtWorkspaceHandleV1State,
}
impl ExtWorkspaceHandleV1StateEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 3;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ExtWorkspaceHandleV1StateEvent {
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
impl InterfaceReader for ExtWorkspaceHandleV1StateEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Workspace(WorkspaceObjectInteface::ExtWorkspaceHandleV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let state = ExtWorkspaceHandleV1State(reader.next_u32().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, state })
    }
}
impl CommandWriter for ExtWorkspaceHandleV1StateEvent {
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
            EXT_WORKSPACE_HANDLE_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.state.0).await?;
        Ok(())
    }
}
