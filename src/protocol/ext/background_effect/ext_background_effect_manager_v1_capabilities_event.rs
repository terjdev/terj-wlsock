use super::constants::EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME;

use super::ExtBackgroundEffectManagerV1Capability;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::background_effect::ObjectInteface as BackgroundEffectObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `ext_background_effect_manager_v1.capabilities`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <event name="capabilities">
///       <description summary="capabilities of the compositor" />
///       <arg name="flags" type="uint" enum="capability" />
///     </event>
/// ```
#[derive(Debug)]
pub struct ExtBackgroundEffectManagerV1CapabilitiesEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `flags`.
    pub flags: ExtBackgroundEffectManagerV1Capability,
}
impl ExtBackgroundEffectManagerV1CapabilitiesEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ExtBackgroundEffectManagerV1CapabilitiesEvent {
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
impl InterfaceReader for ExtBackgroundEffectManagerV1CapabilitiesEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::BackgroundEffect(
                BackgroundEffectObjectInteface::ExtBackgroundEffectManagerV1
            )
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let flags = ExtBackgroundEffectManagerV1Capability(reader.next_u32().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, flags })
    }
}
impl CommandWriter for ExtBackgroundEffectManagerV1CapabilitiesEvent {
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
            EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.flags.0).await?;
        Ok(())
    }
}
