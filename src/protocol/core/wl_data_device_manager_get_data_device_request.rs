use super::constants::{WL_DATA_DEVICE_MANAGER_NAME, WL_DATA_DEVICE_MAX_VERSION};

use crate::protocol::ClientState;
use crate::protocol::InterfaceReader;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::core::ObjectInteface as CoreObjectInteface;
use crate::protocol::{CommandReader, CommandReaderExt, ObjectInteface};
use crate::protocol::{CommandWriter, CommandWriterExt};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wl_data_device_manager.get_data_device`.
///
/// Opcode 1; available since version 1. The structure contains the receiver and arguments in XML order.
/// Encoding and decoding check wire framing and receiver metadata; object semantics belong to the compositor.
/// The caller handles compositor policy and message contents.
/// Client encoding checks the complete payload quota before writing arguments.
/// New object IDs are registered before payload I/O; client IDs remain reserved
/// after destruction until the server acknowledges them with delete_id.
/// ```xml
/// <request name="get_data_device">
///       <description summary="create a new data device">
///         Create a new data device for a given seat.
///       </description>
///       <arg name="id" type="new_id" interface="wl_data_device" summary="data device to create" />
///       <arg name="seat" type="object" interface="wl_seat" summary="seat associated with the data device" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WlDataDeviceManagerGetDataDeviceRequest {
    /// Wire identifier of the object receiving the message.
    pub object_id: u32,
    /// Argument `id`: data device to create.
    /// Object implementing interface wl_data_device.
    pub id: u32,
    /// Argument `seat`: seat associated with the data device.
    /// Object implementing interface wl_seat.
    pub seat: u32,
}
impl WlDataDeviceManagerGetDataDeviceRequest {
    /// Opcode in the request namespace of interface wl_data_device_manager.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version supporting this message.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WlDataDeviceManagerGetDataDeviceRequest {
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

impl InterfaceReader for WlDataDeviceManagerGetDataDeviceRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Core(CoreObjectInteface::WlDataDeviceManager)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let receiver_interface = interface;
        let id = reader.next_u32().await?;
        let seat = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let mut state = Self::reader_state(state)?;
            let interface_type = CoreObjectInteface::WlDataDevice;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::Core(interface_type),
                receiver_interface.version().min(WL_DATA_DEVICE_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            state
                .register_object(id, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self {
            object_id,
            id,
            seat,
        })
    }
}

impl CommandWriter for WlDataDeviceManagerGetDataDeviceRequest {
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
        let receiver_interface = Self::writer_request_interface(
            state,
            self.object_id,
            WL_DATA_DEVICE_MANAGER_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let mut state = Self::writer_state(state)?;
            let interface_type = CoreObjectInteface::WlDataDevice;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::Core(interface_type),
                receiver_interface.version().min(WL_DATA_DEVICE_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            state
                .register_object(self.id, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.id).await?;
        writer.next_u32(self.seat).await?;
        Ok(())
    }
}
