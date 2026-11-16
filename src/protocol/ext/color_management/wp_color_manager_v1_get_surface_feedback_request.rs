use super::constants::{
    WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_MAX_VERSION, WP_COLOR_MANAGER_V1_NAME,
};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::color_management::ObjectInteface as ColorManagementObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wp_color_manager_v1.get_surface_feedback`.
///
/// Opcode 3; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_surface_feedback">
///       <description summary="create a color management feedback interface">
///         This creates a new color wp_color_management_surface_feedback_v1 object
///         for the given wl_surface.
///
///         See the wp_color_management_surface_feedback_v1 interface for more
///         details.
///       </description>
///
///       <arg name="id" type="new_id" interface="wp_color_management_surface_feedback_v1" />
///       <arg name="surface" type="object" interface="wl_surface" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpColorManagerV1GetSurfaceFeedbackRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// Wire argument `surface`.
    pub surface: u32,
}
impl WpColorManagerV1GetSurfaceFeedbackRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 3;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpColorManagerV1GetSurfaceFeedbackRequest {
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
impl InterfaceReader for WpColorManagerV1GetSurfaceFeedbackRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::ColorManagement(ColorManagementObjectInteface::WpColorManagerV1)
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
            let interface_type = ColorManagementObjectInteface::WpColorManagementSurfaceFeedbackV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface
                    .version()
                    .min(WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_MAX_VERSION),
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
impl CommandWriter for WpColorManagerV1GetSurfaceFeedbackRequest {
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
            WP_COLOR_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = ColorManagementObjectInteface::WpColorManagementSurfaceFeedbackV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface
                    .version()
                    .min(WP_COLOR_MANAGEMENT_SURFACE_FEEDBACK_V1_MAX_VERSION),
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
