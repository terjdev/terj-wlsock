use super::constants::ZWLR_SCREENCOPY_FRAME_V1_NAME;

use crate::protocol::ObjectIntefaceData;
use crate::protocol::wlr::screencopy::ObjectInteface as WlrScreencopyObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwlr_screencopy_frame_v1.copy`.
///
/// Opcode 0; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// ```xml
/// <request name="copy">
///       <description summary="copy the frame">
///         Copy the frame to the supplied buffer. The buffer must have the
///         correct size, see zwlr_screencopy_frame_v1.buffer and
///         zwlr_screencopy_frame_v1.linux_dmabuf. The buffer needs to have a
///         supported format.
///
///         If the frame is successfully copied, "flags" and "ready" events are
///         sent. Otherwise, a "failed" event is sent.
///       </description>
///       <arg name="buffer" type="object" interface="wl_buffer" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwlrScreencopyFrameV1CopyRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `buffer`.
    pub buffer: u32,
}
impl ZwlrScreencopyFrameV1CopyRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 0;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwlrScreencopyFrameV1CopyRequest {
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
impl InterfaceReader for ZwlrScreencopyFrameV1CopyRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::WlrScreencopy(WlrScreencopyObjectInteface::ZwlrScreencopyFrameV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let buffer = reader.next_u32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self { object_id, buffer })
    }
}
impl CommandWriter for ZwlrScreencopyFrameV1CopyRequest {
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
        Self::writer_request_interface(
            state,
            self.object_id,
            ZWLR_SCREENCOPY_FRAME_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.buffer).await?;
        Ok(())
    }
}
