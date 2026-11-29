use std::borrow::Cow;

use super::constants::EXT_WORKSPACE_GROUP_HANDLE_V1_NAME;

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::workspace::ObjectInteface as WorkspaceObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::FdWriter;
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `ext_workspace_group_handle_v1.create_workspace`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <request name="create_workspace">
///       <description summary="create a new workspace">
///         Request that the compositor create a new workspace with the given name
///         and assign it to this group.
///
///         There is no guarantee that the compositor will create a new workspace,
///         or that the created workspace will have the provided name.
///       </description>
///       <arg name="workspace" type="string" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ExtWorkspaceGroupHandleV1CreateWorkspaceRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `workspace`.
    /// Use `Cow::Borrowed` for static text or `String::into()` for owned text.
    pub workspace: Cow<'static, str>,
}
impl ExtWorkspaceGroupHandleV1CreateWorkspaceRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ExtWorkspaceGroupHandleV1CreateWorkspaceRequest {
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
impl InterfaceReader for ExtWorkspaceGroupHandleV1CreateWorkspaceRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Workspace(WorkspaceObjectInteface::ExtWorkspaceGroupHandleV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let workspace = Cow::Owned(reader.next_string().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self {
            object_id,
            workspace,
        })
    }
}
impl CommandWriter for ExtWorkspaceGroupHandleV1CreateWorkspaceRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[FdWriter::encoded_string_size(Some(&self.workspace))])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        Self::writer_request_interface(
            state,
            self.object_id,
            EXT_WORKSPACE_GROUP_HANDLE_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        if !FdWriter::is_valid_string(&self.workspace) {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_string(&self.workspace).await?;
        Ok(())
    }
}
