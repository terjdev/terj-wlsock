use super::constants::{ZWLR_SCREENCOPY_FRAME_V1_MAX_VERSION, ZWLR_SCREENCOPY_MANAGER_V1_NAME};

use crate::protocol::ObjectIntefaceData;
use crate::protocol::wlr::screencopy::ObjectInteface as WlrScreencopyObjectInteface;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwlr_screencopy_manager_v1.capture_output_region`.
///
/// Opcode 1; available since version 1.
/// Wire framing and receiver metadata are checked; protocol semantics belong to the caller.
/// New IDs are registered before writes; close the connection after a failed or cancelled write.
/// ```xml
/// <request name="capture_output_region">
///       <description summary="capture an output's region">
///         Capture the next frame of an output's region.
///
///         The region is given in output logical coordinates, see
///         xdg_output.logical_size. The region will be clipped to the output's
///         extents.
///       </description>
///       <arg name="frame" type="new_id" interface="zwlr_screencopy_frame_v1" />
///       <arg name="overlay_cursor" type="int" summary="composite cursor onto the frame" />
///       <arg name="output" type="object" interface="wl_output" />
///       <arg name="x" type="int" />
///       <arg name="y" type="int" />
///       <arg name="width" type="int" />
///       <arg name="height" type="int" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwlrScreencopyManagerV1CaptureOutputRegionRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `frame`.
    pub frame: u32,
    /// composite cursor onto the frame.
    pub overlay_cursor: i32,
    /// Wire argument `output`.
    pub output: u32,
    /// Wire argument `x`.
    pub x: i32,
    /// Wire argument `y`.
    pub y: i32,
    /// Wire argument `width`.
    pub width: i32,
    /// Wire argument `height`.
    pub height: i32,
}
impl ZwlrScreencopyManagerV1CaptureOutputRegionRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum supported interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwlrScreencopyManagerV1CaptureOutputRegionRequest {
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
impl InterfaceReader for ZwlrScreencopyManagerV1CaptureOutputRegionRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::WlrScreencopy(WlrScreencopyObjectInteface::ZwlrScreencopyManagerV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let frame = reader.next_u32().await?;
        let overlay_cursor = reader.next_i32().await?;
        let output = reader.next_u32().await?;
        let x = reader.next_i32().await?;
        let y = reader.next_i32().await?;
        let width = reader.next_i32().await?;
        let height = reader.next_i32().await?;
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        {
            let interface_type = WlrScreencopyObjectInteface::ZwlrScreencopyFrameV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrScreencopy(interface_type),
                interface
                    .version()
                    .min(ZWLR_SCREENCOPY_FRAME_V1_MAX_VERSION),
            )
            .ok_or(FdReaderError::InvalidProtocol)?;
            Self::reader_state(state)?
                .register_object(frame, new_interface, false)
                .map_err(|_| FdReaderError::InvalidProtocol)?;
        }
        Ok(Self {
            object_id,
            frame,
            overlay_cursor,
            output,
            x,
            y,
            width,
            height,
        })
    }
}
impl CommandWriter for ZwlrScreencopyManagerV1CaptureOutputRegionRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[
            Some(4),
            Some(4),
            Some(4),
            Some(4),
            Some(4),
            Some(4),
            Some(4),
        ])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            ZWLR_SCREENCOPY_MANAGER_V1_NAME,
            Self::SINCE,
        )?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        {
            let interface_type = WlrScreencopyObjectInteface::ZwlrScreencopyFrameV1;
            let new_interface = ObjectIntefaceData::new(
                ObjectInteface::WlrScreencopy(interface_type),
                interface
                    .version()
                    .min(ZWLR_SCREENCOPY_FRAME_V1_MAX_VERSION),
            )
            .ok_or(FdWriterError::InvalidProtocol)?;
            Self::writer_state(state)?
                .register_object(self.frame, new_interface, false)
                .map_err(|_| FdWriterError::InvalidProtocol)?;
        }
        writer.next_u32(self.frame).await?;
        writer.next_i32(self.overlay_cursor).await?;
        writer.next_u32(self.output).await?;
        writer.next_i32(self.x).await?;
        writer.next_i32(self.y).await?;
        writer.next_i32(self.width).await?;
        writer.next_i32(self.height).await?;
        Ok(())
    }
}
