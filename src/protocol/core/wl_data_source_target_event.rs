use std::borrow::Cow;

use super::constants::WL_DATA_SOURCE_NAME;

use crate::protocol::ClientState;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::core::ObjectInteface as CoreObjectInteface;
use crate::protocol::{CommandReader, CommandReaderExt};
use crate::protocol::{CommandWriter, CommandWriterExt};
use crate::protocol::{InterfaceReader, ObjectInteface};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `wl_data_source.target`.
///
/// Opcode 0; available since version 1. The structure contains the receiver and arguments in XML order.
/// Encoding and decoding check wire values and receiver metadata; compositor semantics are not validated.
/// Decoding consumes the complete payload and updates wire object metadata when needed.
/// The caller handles compositor policy and message contents.
/// ```xml
/// <event name="target">
///       <description summary="a target accepts an offered mime type">
///         Sent when a target accepts pointer_focus or motion events.  If
///         a target does not accept any of the offered types, type is NULL.
///
///         Used for feedback during drag-and-drop.
///       </description>
///       <arg name="mime_type" type="string" allow-null="true" summary="mime type accepted by the target" />
///     </event>
/// ```
#[derive(Debug)]
pub struct WlDataSourceTargetEvent {
    /// Wire identifier of the object receiving the message.
    pub object_id: u32,
    /// Argument `mime_type`: mime type accepted by the target.
    /// The protocol permits NULL.
    /// Use `Cow::Borrowed` for static text or `String::into()` for owned text.
    pub mime_type: Option<Cow<'static, str>>,
}
impl WlDataSourceTargetEvent {
    /// Opcode in the event namespace of interface wl_data_source.
    pub const OPCODE: u16 = 0;
    /// Minimum interface version supporting this message.
    pub const SINCE: u32 = 1;
}
impl CommandWriter for WlDataSourceTargetEvent {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[FdWriter::encoded_string_size(self.mime_type.as_deref())])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        Self::writer_event_interface(state, self.object_id, WL_DATA_SOURCE_NAME, Self::SINCE)?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        if self
            .mime_type
            .as_deref()
            .is_some_and(|s| !FdWriter::is_valid_string(s))
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer
            .next_nullable_string(self.mime_type.as_deref())
            .await?;
        Ok(())
    }
}

impl CommandReader<Self> for WlDataSourceTargetEvent {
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

impl InterfaceReader for WlDataSourceTargetEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Core(CoreObjectInteface::WlDataSource)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let mime_type = reader.next_nullable_string().await?.map(Cow::Owned);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self {
            object_id,
            mime_type,
        })
    }
}
