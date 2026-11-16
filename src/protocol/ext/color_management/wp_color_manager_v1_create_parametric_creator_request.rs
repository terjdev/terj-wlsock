use super::constants::{
    WP_COLOR_MANAGER_V1_NAME, WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_MAX_VERSION,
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

/// Client request `wp_color_manager_v1.create_parametric_creator`.
///
/// Opcode 5; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="create_parametric_creator">
///       <description summary="make a new parametric image description creator object">
///         Makes a new parametric image description creator object with all
///         properties initially unset. The client can then use the object's
///         interface to define all the required properties for an image description
///         and finally create a wp_image_description_v1 object.
///
///         This request can be used when the compositor advertises
///         wp_color_manager_v1.feature.parametric.
///         Otherwise this request raises the protocol error unsupported_feature.
///       </description>
///
///       <arg name="obj" type="new_id" interface="wp_image_description_creator_params_v1" summary="the new creator object" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpColorManagerV1CreateParametricCreatorRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// the new creator object.
    pub obj: u32,
}
impl WpColorManagerV1CreateParametricCreatorRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 5;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpColorManagerV1CreateParametricCreatorRequest {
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
impl InterfaceReader for WpColorManagerV1CreateParametricCreatorRequest {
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
        let obj = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = ColorManagementObjectInteface::WpImageDescriptionCreatorParamsV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface
                    .version()
                    .min(WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(obj, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self { object_id, obj })
    }
}
impl CommandWriter for WpColorManagerV1CreateParametricCreatorRequest {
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
            let interface_type = ColorManagementObjectInteface::WpImageDescriptionCreatorParamsV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface
                    .version()
                    .min(WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.obj, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.obj).await?;
        Ok(())
    }
}
