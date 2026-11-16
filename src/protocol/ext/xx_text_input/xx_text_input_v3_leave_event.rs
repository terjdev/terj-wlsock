use super::constants::XX_TEXT_INPUT_V3_NAME;

use super::ObjectInteface as XxTextInputObjectInteface;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `xx_text_input_v3.leave`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// ```xml
/// <event name="leave">
///       <description summary="leave event">
///         Notification that this seat's text-input focus is no longer on a
///         certain surface. The client should reset any preedit string previously
///         set.
///
///         The leave notification clears the current surface. It is sent before
///         the enter notification for the new focus. After leave event, compositor
///         must ignore requests from any text input instances until next enter
///         event.
///
///         When the seat has the keyboard capability the text-input focus follows
///         the keyboard focus.
///       </description>
///       <arg name="surface" type="object" interface="wl_surface" />
///     </event>
/// ```
#[derive(Debug)]
pub struct XxTextInputV3LeaveEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `surface`.
    pub surface: u32,
}
impl XxTextInputV3LeaveEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for XxTextInputV3LeaveEvent {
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
impl InterfaceReader for XxTextInputV3LeaveEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxTextInput(XxTextInputObjectInteface::XxTextInputV3)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let surface = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, surface })
    }
}
impl CommandWriter for XxTextInputV3LeaveEvent {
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
            XX_TEXT_INPUT_V3_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::XxTextInput(XxTextInputObjectInteface::XxTextInputV3)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.surface).await?;
        Ok(())
    }
}
