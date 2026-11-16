use super::constants::{
    EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME, EXT_BACKGROUND_EFFECT_SURFACE_V1_MAX_VERSION,
};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::background_effect::ObjectInteface as BackgroundEffectObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `ext_background_effect_manager_v1.get_background_effect`.
///
/// Opcode 1; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_background_effect">
///       <description summary="get a background effects object">
///         Instantiate an interface extension for the given wl_surface to add
///         effects like blur for the background behind it.
///
///         If the given wl_surface already has a ext_background_effect_surface_v1
///         object associated, the background_effect_exists protocol error will be
///         raised.
///       </description>
///       <arg name="id" type="new_id" interface="ext_background_effect_surface_v1" summary="the new ext_background_effect_surface_v1 object" />
///       <arg name="surface" type="object" interface="wl_surface" summary="the surface" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ExtBackgroundEffectManagerV1GetBackgroundEffectRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// the new ext_background_effect_surface_v1 object.
    pub id: u32,
    /// the surface.
    pub surface: u32,
}
impl ExtBackgroundEffectManagerV1GetBackgroundEffectRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ExtBackgroundEffectManagerV1GetBackgroundEffectRequest {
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
impl InterfaceReader for ExtBackgroundEffectManagerV1GetBackgroundEffectRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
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
        let id = reader.next_u32().await?;
        let surface = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = BackgroundEffectObjectInteface::ExtBackgroundEffectSurfaceV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::BackgroundEffect(interface_type),
                interface
                    .version()
                    .min(EXT_BACKGROUND_EFFECT_SURFACE_V1_MAX_VERSION),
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
        })
    }
}
impl CommandWriter for ExtBackgroundEffectManagerV1GetBackgroundEffectRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4), Some(4)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            EXT_BACKGROUND_EFFECT_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = BackgroundEffectObjectInteface::ExtBackgroundEffectSurfaceV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::BackgroundEffect(interface_type),
                interface
                    .version()
                    .min(EXT_BACKGROUND_EFFECT_SURFACE_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.surface).await?;
        Ok(())
    }
}
