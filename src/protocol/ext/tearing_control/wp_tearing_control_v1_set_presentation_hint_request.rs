use super::constants::WP_TEARING_CONTROL_V1_NAME;

use super::WpTearingControlV1PresentationHint;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::tearing_control::ObjectInteface as TearingControlObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wp_tearing_control_v1.set_presentation_hint`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <request name="set_presentation_hint">
///       <description summary="set presentation hint">
///         Set the presentation hint for the associated wl_surface. This state is
///         double-buffered, see wl_surface.commit.
///
///         The compositor is free to dynamically respect or ignore this hint based
///         on various conditions like hardware capabilities, surface state and
///         user preferences.
///       </description>
///       <arg name="hint" type="uint" enum="presentation_hint" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpTearingControlV1SetPresentationHintRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `hint`.
    pub hint: WpTearingControlV1PresentationHint,
}
impl WpTearingControlV1SetPresentationHintRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpTearingControlV1SetPresentationHintRequest {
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
impl InterfaceReader for WpTearingControlV1SetPresentationHintRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::TearingControl(TearingControlObjectInteface::WpTearingControlV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let hint = WpTearingControlV1PresentationHint(reader.next_u32().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, hint })
    }
}
impl CommandWriter for WpTearingControlV1SetPresentationHintRequest {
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
        Self::writer_request_interface(
            state,
            self.object_id,
            WP_TEARING_CONTROL_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.hint.0).await?;
        Ok(())
    }
}
