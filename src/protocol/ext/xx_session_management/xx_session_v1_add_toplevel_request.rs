use std::borrow::Cow;

use super::constants::{XX_SESSION_V1_NAME, XX_TOPLEVEL_SESSION_V1_MAX_VERSION};

use super::ObjectInteface as XxSessionManagementObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::FdWriter;
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `xx_session_v1.add_toplevel`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="add_toplevel">
///       <description summary="add a new surface to the session">
///         Attempt to add a given surface to the session. The passed name is used
///         to identify what window is being restored, and may be used store window
///         specific state within the session.
///
///         Calling this with a toplevel that is already managed by the session with
///         the same associated will raise an in_use error.
///       </description>
///       <arg name="id" type="new_id" interface="xx_toplevel_session_v1" />
///       <arg name="toplevel" type="object" interface="xdg_toplevel" />
///       <arg name="name" type="string" />
///     </request>
/// ```
#[derive(Debug)]
pub struct XxSessionV1AddToplevelRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// Wire argument `toplevel`.
    pub toplevel: u32,
    /// Wire argument `name`.
    /// Use `Cow::Borrowed` for static text or `String::into()` for owned text.
    pub name: Cow<'static, str>,
}
impl XxSessionV1AddToplevelRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 2;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for XxSessionV1AddToplevelRequest {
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
impl InterfaceReader for XxSessionV1AddToplevelRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxSessionManagement(XxSessionManagementObjectInteface::XxSessionV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        let toplevel = reader.next_u32().await?;
        let name = Cow::Owned(reader.next_string().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = XxSessionManagementObjectInteface::XxToplevelSessionV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::XxSessionManagement(interface_type),
                interface.version().min(XX_TOPLEVEL_SESSION_V1_MAX_VERSION),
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
            name,
        })
    }
}
impl CommandWriter for XxSessionV1AddToplevelRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[
            Some(4),
            Some(4),
            FdWriter::encoded_string_size(Some(&self.name)),
        ])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface =
            Self::writer_request_interface(state, self.object_id, XX_SESSION_V1_NAME, Self::SINCE)?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxSessionManagement(XxSessionManagementObjectInteface::XxSessionV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        if !FdWriter::is_valid_string(&self.name) {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = XxSessionManagementObjectInteface::XxToplevelSessionV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::XxSessionManagement(interface_type),
                interface.version().min(XX_TOPLEVEL_SESSION_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.toplevel).await?;
        writer.next_string(&self.name).await?;
        Ok(())
    }
}
