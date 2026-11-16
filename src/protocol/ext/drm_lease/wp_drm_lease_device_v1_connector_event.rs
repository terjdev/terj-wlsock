use super::constants::{WP_DRM_LEASE_CONNECTOR_V1_MAX_VERSION, WP_DRM_LEASE_DEVICE_V1_NAME};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::ext::drm_lease::ObjectInteface as DrmLeaseObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Server event `wp_drm_lease_device_v1.connector`.
///
/// Opcode 1; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <event name="connector">
///       <description summary="advertise connectors available for leases">
///         The compositor will use this event to advertise connectors available for
///         lease by clients. This object may be passed into a lease request to
///         indicate the client would like to lease that connector, see
///         wp_drm_lease_request_v1.request_connector for details. While the
///         compositor will make a best effort to not send disconnected connectors,
///         no guarantees can be made.
///
///         The compositor must send the drm_fd event before sending connectors.
///         After the drm_fd event it will send all available connectors but may
///         send additional connectors at any time.
///       </description>
///       <arg name="id" type="new_id" interface="wp_drm_lease_connector_v1" />
///     </event>
/// ```
#[derive(Debug)]
pub struct WpDrmLeaseDeviceV1ConnectorEvent {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `id`.
    pub id: u32,
}
impl WpDrmLeaseDeviceV1ConnectorEvent {
    /// Opcode in the event namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WpDrmLeaseDeviceV1ConnectorEvent {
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
impl InterfaceReader for WpDrmLeaseDeviceV1ConnectorEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::DrmLease(DrmLeaseObjectInteface::WpDrmLeaseDeviceV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let id = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = DrmLeaseObjectInteface::WpDrmLeaseConnectorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::DrmLease(interface_type),
                interface
                    .version()
                    .min(WP_DRM_LEASE_CONNECTOR_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(id, new_interface, true)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self { object_id, id })
    }
}
impl CommandWriter for WpDrmLeaseDeviceV1ConnectorEvent {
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
            WP_DRM_LEASE_DEVICE_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = DrmLeaseObjectInteface::WpDrmLeaseConnectorV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::DrmLease(interface_type),
                interface
                    .version()
                    .min(WP_DRM_LEASE_CONNECTOR_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.id, new_interface, true)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        Ok(())
    }
}
