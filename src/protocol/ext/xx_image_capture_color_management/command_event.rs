use super::ObjectInteface as XxImageCaptureColorManagementObjectInteface;
use super::XxImageCaptureSourceColorsV1PreferredChangedEvent;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, InterfaceReader, ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};
/// Dispatches image capture color management events.
#[derive(Debug)]
pub enum CommandEvent {
    /// Message [XxImageCaptureSourceColorsV1PreferredChangedEvent].
    XxImageCaptureSourceColorsV1PreferredChanged(XxImageCaptureSourceColorsV1PreferredChangedEvent),
}
impl CommandReader<Self> for CommandEvent {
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
impl InterfaceReader for CommandEvent {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        match interface.interface_type() {
            ObjectInteface::XxImageCaptureColorManagement(
                XxImageCaptureColorManagementObjectInteface::XxImageCaptureSourceColorsV1,
            ) => match opcode {
                XxImageCaptureSourceColorsV1PreferredChangedEvent::OPCODE => {
                    Ok(Self::XxImageCaptureSourceColorsV1PreferredChanged(
                        XxImageCaptureSourceColorsV1PreferredChangedEvent::read_with_interface(
                            object_id, opcode, interface, reader, state,
                        )
                        .await?,
                    ))
                }
                _ => Err(FdReaderError::InvalidProtocol),
            },
            _ => Err(FdReaderError::InvalidProtocol),
        }
    }
}
impl CommandWriter for CommandEvent {
    fn object_id(&self) -> u32 {
        match self {
            Self::XxImageCaptureSourceColorsV1PreferredChanged(m) => m.object_id(),
        }
    }
    fn opcode(&self) -> u16 {
        match self {
            Self::XxImageCaptureSourceColorsV1PreferredChanged(m) => m.opcode(),
        }
    }
    fn payload_size(&self) -> usize {
        match self {
            Self::XxImageCaptureSourceColorsV1PreferredChanged(m) => m.payload_size(),
        }
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        match self {
            Self::XxImageCaptureSourceColorsV1PreferredChanged(m) => m.write(writer, state).await,
        }
    }
}
