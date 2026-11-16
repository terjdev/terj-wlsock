use super::constants::{WP_COLOR_MANAGER_V1_NAME, WP_IMAGE_DESCRIPTION_V1_MAX_VERSION};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::color_management::ObjectInteface as ColorManagementObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wp_color_manager_v1.get_image_description`.
///
/// Opcode 7; available since version 2.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="get_image_description" since="2">
///       <description summary="create an image description from a reference">
///         This request retrieves the image description backing a reference.
///
///         The get_information request can be used if and only if the request that
///         creates the reference allows it.
///       </description>
///
///       <arg name="image_description" type="new_id" interface="wp_image_description_v1" />
///       <arg name="reference" type="object" interface="wp_image_description_reference_v1" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpColorManagerV1GetImageDescriptionRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `image_description`.
    pub image_description: u32,
    /// Wire argument `reference`.
    pub reference: u32,
}
impl WpColorManagerV1GetImageDescriptionRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 7;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 2;
}
impl CommandReader<Self> for WpColorManagerV1GetImageDescriptionRequest {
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
impl InterfaceReader for WpColorManagerV1GetImageDescriptionRequest {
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
        let image_description = reader.next_u32().await?;
        let reference = reader.next_u32().await?;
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
        Ok(Self {
            object_id,
            image_description,
            reference,
        })
    }
}
impl CommandWriter for WpColorManagerV1GetImageDescriptionRequest {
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
        writer.next_u32(self.reference).await?;
        Ok(())
    }
}
