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

/// Client request `wl_surface.frame`.
///
/// Opcode 3; available since version 1. The structure contains the receiver and arguments in XML order.
/// Encoding and decoding check wire framing and receiver metadata; object semantics belong to the compositor.
/// The caller handles compositor policy and message contents.
/// Client encoding checks the complete payload quota before writing arguments.
/// New object IDs are registered before payload I/O; client IDs remain reserved
/// after destruction until the server acknowledges them with delete_id.
/// ```xml
/// <request name="frame">
///       <description summary="request a frame throttling hint">
///         Request a notification when it is a good time to start drawing a new
///         frame, by creating a frame callback. This is useful for throttling
///         redrawing operations, and driving animations.
///
///         When a client is animating on a wl_surface, it can use the 'frame'
///         request to get notified when it is a good time to draw and commit the
///         next frame of animation. If the client commits an update earlier than
///         that, it is likely that some updates will not make it to the display,
///         and the client is wasting resources by drawing too often.
///
///         The frame request will take effect on the next wl_surface.commit.
///         The notification will only be posted for one frame unless
///         requested again. For a wl_surface, the notifications are posted in
///         the order the frame requests were committed.
///
///         The server must send the notifications so that a client
///         will not send excessive updates, while still allowing
///         the highest possible update rate for clients that wait for the reply
///         before drawing again. The server should give some time for the client
///         to draw and commit after sending the frame callback events to let it
///         hit the next output refresh.
///
///         A server should avoid signaling the frame callbacks if the
///         surface is not visible in any way, e.g. the surface is off-screen,
///         or completely obscured by other opaque surfaces.
///
///         The object returned by this request will be destroyed by the
///         compositor after the callback is fired and as such the client must not
///         attempt to use it after that point.
///
///         The callback_data passed in the callback is the current time, in
///         milliseconds, with an undefined base.
///       </description>
///       <arg name="callback" type="new_id" interface="wl_callback" summary="callback object for the frame request" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WlSurfaceFrameRequest {
    /// Wire identifier of the object receiving the message.
    pub object_id: u32,
    /// Argument `callback`: callback object for the frame request.
    /// Object implementing interface wl_callback.
    pub callback: u32,
}
impl WlSurfaceFrameRequest {
    /// Opcode in the request namespace of interface wl_surface.
    pub const OPCODE: u16 = 3;
    /// Minimum interface version supporting this message.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WlSurfaceFrameRequest {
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

impl InterfaceReader for WlSurfaceFrameRequest {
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

impl CommandWriter for WlSurfaceFrameRequest {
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
