use std::borrow::Cow;

use super::constants::WL_DATA_OFFER_NAME;

use crate::protocol::ClientState;
use crate::protocol::ObjectIntefaceData;
use crate::protocol::core::ObjectInteface as CoreObjectInteface;
use crate::protocol::{CommandReader, CommandReaderExt};
use crate::protocol::{CommandWriter, CommandWriterExt};
use crate::protocol::{InterfaceReader, ObjectInteface};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Client request `wl_data_offer.receive`.
///
/// Opcode 1; available since version 1. The structure contains the receiver and arguments in XML order.
/// Encoding and decoding check wire framing and receiver metadata; object semantics belong to the compositor.
/// The caller handles compositor policy and message contents.
/// Client encoding checks the complete payload quota before writing arguments.
/// New object IDs are registered before payload I/O; client IDs remain reserved
/// after destruction until the server acknowledges them with delete_id.
/// ```xml
/// <request name="receive">
///       <description summary="request that the data is transferred">
///         To transfer the offered data, the client issues this request
///         and indicates the mime type it wants to receive.  The transfer
///         happens through the passed file descriptor (typically created
///         with the pipe system call).  The source client writes the data
///         in the mime type representation requested and then closes the
///         file descriptor.
///
///         The receiving client reads from the read end of the pipe until
///         EOF and then closes its end, at which point the transfer is
///         complete.
///
///         This request may happen multiple times for different mime types,
///         both before and after wl_data_device.drop. Drag-and-drop destination
///         clients may preemptively fetch data or examine it more closely to
///         determine acceptance.
///       </description>
///       <arg name="mime_type" type="string" summary="mime type desired by receiver" />
///       <arg name="fd" type="fd" summary="file descriptor for data transfer" />
///     </request>
/// ```
#[derive(Debug)]
pub struct WlDataOfferReceiveRequest {
    /// Wire identifier of the object receiving the message.
    pub object_id: u32,
    /// Argument `mime_type`: mime type desired by receiver.
    /// Use `Cow::Borrowed` for static text or `String::into()` for owned text.
    pub mime_type: Cow<'static, str>,
    /// Argument `fd`: file descriptor for data transfer.
    pub fd: std::os::fd::OwnedFd,
}
impl WlDataOfferReceiveRequest {
    /// Opcode in the request namespace of interface wl_data_offer.
    pub const OPCODE: u16 = 1;
    /// Minimum interface version supporting this message.
    pub const SINCE: u32 = 1;
}
impl CommandReader<Self> for WlDataOfferReceiveRequest {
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

impl InterfaceReader for WlDataOfferReceiveRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        _state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        if !matches!(
            interface.interface_type(),
            ObjectInteface::Core(CoreObjectInteface::WlDataOffer)
        ) || opcode != Self::OPCODE
            || interface.version() < Self::SINCE
        {
            return Err(FdReaderError::InvalidProtocol);
        }
        let mime_type = Cow::Owned(reader.next_string().await?);
        if reader.remaining_quota() != 0 {
            return Err(FdReaderError::InvalidProtocol);
        }
        let fd = reader.next_fd().ok_or(FdReaderError::InvalidProtocol)?;
        Ok(Self {
            object_id,
            mime_type,
            fd,
        })
    }
}

impl CommandWriter for WlDataOfferReceiveRequest {
    fn object_id(&self) -> u32 {
        self.object_id
    }
    fn opcode(&self) -> u16 {
        Self::OPCODE
    }
    fn payload_size(&self) -> usize {
        Self::total_payload_size(&[
            FdWriter::encoded_string_size(Some(&self.mime_type)),
            Some(0),
        ])
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        Self::writer_request_interface(state, self.object_id, WL_DATA_OFFER_NAME, Self::SINCE)?;
        if self.payload_size() != writer.remaining_quota() {
            return Err(FdWriterError::InvalidProtocol);
        }
        if !FdWriter::is_valid_string(&self.mime_type) {
            return Err(FdWriterError::InvalidProtocol);
        }
        writer.next_string(&self.mime_type).await?;
        writer.next_fd(self.fd).await?;
        Ok(())
    }
}
