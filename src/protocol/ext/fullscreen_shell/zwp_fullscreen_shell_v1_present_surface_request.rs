use super::constants::ZWP_FULLSCREEN_SHELL_V1_NAME;

use super::ObjectInteface as FullscreenShellObjectInteface;
use super::ZwpFullscreenShellV1PresentMethod;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, CommandWriterExt, InterfaceReader,
    ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `zwp_fullscreen_shell_v1.present_surface`.
///
/// Framing, receiver protocol and version are checked; semantics belong to the caller.
/// ```xml
/// <request name="present_surface">
///       <description summary="present surface for display">
///     Present a surface on the given output.
///
///     If the output is null, the compositor will present the surface on
///     whatever display (or displays) it thinks best.  In particular, this
///     may replace any or all surfaces currently presented so it should
///     not be used in combination with placing surfaces on specific
///     outputs.
///
///     The method parameter is a hint to the compositor for how the surface
///     is to be presented.  In particular, it tells the compositor how to
///     handle a size mismatch between the presented surface and the
///     output.  The compositor is free to ignore this parameter.
///
///     The "zoom", "zoom_crop", and "stretch" methods imply a scaling
///     operation on the surface.  This will override any kind of output
///     scaling, so the buffer_scale property of the surface is effectively
///     ignored.
///
///     This request gives the surface the role of a fullscreen shell surface.
///     If the surface already has another role, it raises a role protocol
///     error.
///       </description>
///       <arg name="surface" type="object" interface="wl_surface" allow-null="true" />
///       <arg name="method" type="uint" enum="present_method" />
///       <arg name="output" type="object" interface="wl_output" allow-null="true" />
///     </request>
/// ```
#[derive(Debug)]
pub struct ZwpFullscreenShellV1PresentSurfaceRequest {
    /// Wire identifier of the receiver.
    pub object_id: u32,
    /// Wire argument `surface`.
    pub surface: Option<u32>,
    /// Wire argument `method`.
    pub method: ZwpFullscreenShellV1PresentMethod,
    /// Wire argument `output`.
    pub output: Option<u32>,
}
impl ZwpFullscreenShellV1PresentSurfaceRequest {
    /// Opcode in the request namespace.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for ZwpFullscreenShellV1PresentSurfaceRequest {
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
impl InterfaceReader for ZwpFullscreenShellV1PresentSurfaceRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::FullscreenShell(FullscreenShellObjectInteface::ZwpFullscreenShellV1)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let surface = {
            let id = reader.next_u32().await?;
            (id != 0).then_some(id)
        };
        let method = ZwpFullscreenShellV1PresentMethod(reader.next_u32().await?);
        let output = {
            let id = reader.next_u32().await?;
            (id != 0).then_some(id)
        };
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        Ok(Self {
            object_id,
            surface,
            method,
            output,
        })
    }
}
impl CommandWriter for ZwpFullscreenShellV1PresentSurfaceRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[Some(4), Some(4), Some(4)])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        let interface = Self::writer_request_interface(
            state,
            self.object_id,
            ZWP_FULLSCREEN_SHELL_V1_NAME,
            Self::SINCE,
        )?;
        if !matches!(
            interface.interface_type(),
            ObjectInteface::FullscreenShell(FullscreenShellObjectInteface::ZwpFullscreenShellV1)
        ) || self.payload_size() != writer.remaining_quota()
        {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_u32(self.surface.unwrap_or(0)).await?;
        writer.next_u32(self.method.0).await?;
        writer.next_u32(self.output.unwrap_or(0)).await?;
        Ok(())
    }
}
