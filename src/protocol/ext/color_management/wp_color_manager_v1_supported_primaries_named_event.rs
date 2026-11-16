use super::constants::WP_COLOR_MANAGER_V1_NAME;

use super::WpColorManagerV1Primaries;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::color_management::ObjectInteface as ColorManagementObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `wp_color_manager_v1.supported_primaries_named`.
///
/// Opcode 3; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <event name="supported_primaries_named">
///       <description summary="supported named primaries">
///         When this object is created, it shall immediately send this event once
///         for each named set of primaries the compositor supports with the
///         parametric image description creator.
///
///         A compositor must not advertise names that are deprecated in the
///         bound version of the interface.
///       </description>
///
///       <arg name="primaries" type="uint" enum="primaries" summary="Named color primaries" />
///     </event>
/// ```
#[derive(Debug)]
pub struct WpColorManagerV1SupportedPrimariesNamedEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Named color primaries.
    pub primaries: WpColorManagerV1Primaries,
}
impl WpColorManagerV1SupportedPrimariesNamedEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 3;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpColorManagerV1SupportedPrimariesNamedEvent {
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
impl InterfaceReader for WpColorManagerV1SupportedPrimariesNamedEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::ColorManagement(ColorManagementObjectInteface::WpColorManagerV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let primaries = WpColorManagerV1Primaries(reader.next_u32().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self {
            object_id,
            primaries,
        })
    }
}
impl CommandWriter for WpColorManagerV1SupportedPrimariesNamedEvent {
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
        Self::writer_event_interface(state, self.object_id, WP_COLOR_MANAGER_V1_NAME, Self::SINCE)?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.primaries.0).await?;
        Ok(())
    }
}
