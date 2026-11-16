use super::constants::{WP_FRACTIONAL_SCALE_MANAGER_V1_NAME, WP_FRACTIONAL_SCALE_V1_MAX_VERSION};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::fractional_scale::ObjectInteface as FractionalScaleObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wp_fractional_scale_manager_v1.get_fractional_scale`.
///
/// Opcode 1; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_fractional_scale">
///       <description summary="extend surface interface for scale information">
///         Create an add-on object for the wl_surface to let the compositor
///         request fractional scales. If the given wl_surface already has a
///         wp_fractional_scale_v1 object associated, the fractional_scale_exists
///         protocol error is raised.
///       </description>
///       <arg name="id" type="new_id" interface="wp_fractional_scale_v1" summary="the new surface scale info interface id" />
///       <arg name="surface" type="object" interface="wl_surface" summary="the surface" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpFractionalScaleManagerV1GetFractionalScaleRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// the new surface scale info interface id.
    pub id: u32,
    /// the surface.
    pub surface: u32,
}
impl WpFractionalScaleManagerV1GetFractionalScaleRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpFractionalScaleManagerV1GetFractionalScaleRequest {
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
impl InterfaceReader for WpFractionalScaleManagerV1GetFractionalScaleRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::FractionalScale(
                FractionalScaleObjectInteface::WpFractionalScaleManagerV1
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
            let interface_type = FractionalScaleObjectInteface::WpFractionalScaleV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::FractionalScale(interface_type),
                interface.version().min(WP_FRACTIONAL_SCALE_V1_MAX_VERSION),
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
impl CommandWriter for WpFractionalScaleManagerV1GetFractionalScaleRequest {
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
            WP_FRACTIONAL_SCALE_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = FractionalScaleObjectInteface::WpFractionalScaleV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::FractionalScale(interface_type),
                interface.version().min(WP_FRACTIONAL_SCALE_V1_MAX_VERSION),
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
