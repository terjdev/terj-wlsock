use super::constants::{
    WP_LINUX_DRM_SYNCOBJ_MANAGER_V1_NAME, WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_MAX_VERSION,
};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::linux_drm_syncobj::ObjectInteface as LinuxDrmSyncobjObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wp_linux_drm_syncobj_manager_v1.import_timeline`.
///
/// Opcode 2; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="import_timeline">
///       <description summary="import a DRM syncobj timeline">
///         Import a DRM synchronization object timeline.
///
///         If the FD cannot be imported, the invalid_timeline error is raised.
///       </description>
///       <arg name="id" type="new_id" interface="wp_linux_drm_syncobj_timeline_v1" />
///       <arg name="fd" type="fd" summary="drm_syncobj file descriptor" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WpLinuxDrmSyncobjManagerV1ImportTimelineRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
    /// drm_syncobj file descriptor.
    pub fd: std::os::fd::OwnedFd,
}
impl WpLinuxDrmSyncobjManagerV1ImportTimelineRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 2;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpLinuxDrmSyncobjManagerV1ImportTimelineRequest {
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
impl InterfaceReader for WpLinuxDrmSyncobjManagerV1ImportTimelineRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::LinuxDrmSyncobj(
                LinuxDrmSyncobjObjectInteface::WpLinuxDrmSyncobjManagerV1
            )
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        let fd = reader.next_fd().ok_or(FdReaderError::InvalidProtocol)?;
        {
            let interface_type = LinuxDrmSyncobjObjectInteface::WpLinuxDrmSyncobjTimelineV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::LinuxDrmSyncobj(interface_type),
                interface
                    .version()
                    .min(WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self { object_id, id, fd })
    }
}
impl CommandWriter for WpLinuxDrmSyncobjManagerV1ImportTimelineRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4), Some(0)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            WP_LINUX_DRM_SYNCOBJ_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = LinuxDrmSyncobjObjectInteface::WpLinuxDrmSyncobjTimelineV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::LinuxDrmSyncobj(interface_type),
                interface
                    .version()
                    .min(WP_LINUX_DRM_SYNCOBJ_TIMELINE_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_fd(self.fd).await?;
        Ok(())
    }
}
