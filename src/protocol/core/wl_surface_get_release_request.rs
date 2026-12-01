use super::constants::{WL_CALLBACK_FIXED_VERSION, WL_SURFACE_NAME};

use crate::protocol::ClientState;
use crate::protocol::InterfaceReader;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::core::ObjectInteface as CoreObjectInteface;
use crate::protocol::{CommandReader, CommandReaderExt, ObjectInteface};
use crate::protocol::{CommandWriter, CommandWriterExt};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wl_surface.get_release`.
///
/// Opcode 11; available since version 7. The structure contains the receiver and arguments in XML order.
/// Encoding and decoding check wire framing and receiver metadata; object semantics belong to the compositor.
/// The caller handles compositor policy and message contents.
/// Client encoding checks the complete payload quota before writing arguments.
/// New object IDs are registered before payload I/O; client IDs remain reserved
/// after destruction until the server acknowledges them with delete_id.
/// ```xml
/// <request name="get_release" since="7">
///       <description summary="get a release callback">
///         Create a callback for the release of the buffer attached by the client
///         with wl_surface.attach.
///
///         The compositor will release the buffer when it has finished its usage of
///         the underlying storage for the relevant commit. Once the client receives
///         this event, and assuming the associated buffer is not pending release
///         from other wl_surface.commit requests, the client can safely re-use the
///         buffer.
///
///         Release callbacks are double-buffered state, and will be associated
///         with the pending buffer at wl_surface.commit time.
///
///         The callback_data passed in the wl_callback.done event is unused and
///         is always zero.
///
///         Sending this request without attaching a non-null buffer in the same
///         content update is a protocol error. The compositor will send the
///         no_buffer error in this case.
///       </description>
///       <arg name="callback" type="new_id" interface="wl_callback" summary="callback object for the release" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WlSurfaceGetReleaseRequest {
    /// Wire identifier of the object receiving the message.
    pub object_id: u32,
    /// Argument `callback`: callback object for the release.
    /// Object implementing interface wl_callback.
    pub callback: u32,
}
impl WlSurfaceGetReleaseRequest {
    /// Opcode in the request namespace of interface wl_surface.
    pub const OPCODE: u16 = 11;
    /// Minimum interface version supporting this message.
    pub const SINCE: u32 = 7;
}
impl CommandReader<Self> for WlSurfaceGetReleaseRequest {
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

impl InterfaceReader for WlSurfaceGetReleaseRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Core(CoreObjectInteface::WlSurface)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let receiver_interface = interface;
        let callback = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let mut state = Self::reader_state(state)?;
            let interface_type = CoreObjectInteface::WlCallback;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::Core(interface_type),
                receiver_interface.version().min(WL_CALLBACK_FIXED_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            state
                .register_object(callback, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self {
            object_id,
            callback,
        })
    }
}

impl CommandWriter for WlSurfaceGetReleaseRequest {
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
        let receiver_interface =
            Self::writer_request_interface(state, self.object_id, WL_SURFACE_NAME, Self::SINCE)?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let mut state = Self::writer_state(state)?;
            let interface_type = CoreObjectInteface::WlCallback;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::Core(interface_type),
                receiver_interface.version().min(WL_CALLBACK_FIXED_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            state
                .register_object(self.callback, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.callback).await?;
        Ok(())
    }
}
