use super::constants::{
    WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_NAME, WP_IMAGE_DESCRIPTION_V1_MAX_VERSION,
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

/// Client request `wp_image_description_creator_params_v1.create`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="create" type="destructor">
///       <description summary="Create the image description object using params">
///         Create an image description object based on the parameters previously
///         set on this object.
///
///         The completeness of the parameter set is verified. If the set is not
///         complete, the protocol error incomplete_set is raised. For the
///         definition of a complete set, see the description of this interface.
///
///         When both max_cll and max_fall are set, max_fall must be less or equal
///         to max_cll otherwise the invalid_luminance protocol error is raised.
///
///         In version 1, these following conditions also result in the
///         invalid_luminance protocol error. Version 2 and later do not have this
///         requirement.
///         - When max_cll is set, it must be greater than min L and less or equal
///           to max L of the mastering luminance range.
///         - When max_fall is set, it must be greater than min L and less or equal
///           to max L of the mastering luminance range.
///
///         If the particular combination of the parameter set is not supported
///         by the compositor, the resulting image description object shall
///         immediately deliver the wp_image_description_v1.failed event with the
///         'unsupported' cause. If a valid image description was created from the
///         parameter set, the wp_image_description_v1.ready event will eventually
///         be sent instead.
///
///         This request destroys the wp_image_description_creator_params_v1
///         object.
///
///         The resulting image description object does not allow get_information
///         request.
///       </description>
///
///       <arg name="image_description" type="new_id" interface="wp_image_description_v1" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpImageDescriptionCreatorParamsV1CreateRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `image_description`.
    pub image_description: u32,
}
impl WpImageDescriptionCreatorParamsV1CreateRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpImageDescriptionCreatorParamsV1CreateRequest {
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
impl InterfaceReader for WpImageDescriptionCreatorParamsV1CreateRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::ColorManagement(
                ColorManagementObjectInteface::WpImageDescriptionCreatorParamsV1
            )
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let image_description = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = ColorManagementObjectInteface::WpImageDescriptionV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface.version().min(WP_IMAGE_DESCRIPTION_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(image_description, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Self::reader_state(state)?.release_server_id(object_id);
        Ok(Self {
            object_id,
            image_description,
        })
    }
}
impl CommandWriter for WpImageDescriptionCreatorParamsV1CreateRequest {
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
            WP_IMAGE_DESCRIPTION_CREATOR_PARAMS_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = ColorManagementObjectInteface::WpImageDescriptionV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::ColorManagement(interface_type),
                interface.version().min(WP_IMAGE_DESCRIPTION_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.image_description, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.image_description).await?;
        Self::writer_state(state)?.release_server_id(self.object_id);
        Ok(())
    }
}
