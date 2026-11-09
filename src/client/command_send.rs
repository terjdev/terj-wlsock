use crate::protocol;

/// Queues requests for transmission to the Wayland compositor.
///
/// Successful channel submission only queues a request for encoding and writing;
/// it does not acknowledge delivery or processing by the compositor.
#[derive(Debug)]
pub enum CommandSend {
    /// Request containing its receiving object ID and wire arguments.
    Request(protocol::CommandRequest),
    /// Closes the connection when the writer reaches this local command.
    /// Commands queued after it are discarded. Neither mode interrupts a blocked
    /// write; use [`super::Socket::close`] to cancel client I/O instead.
    Close {
        /// If true, skips the final flush and discards buffered output.
        /// If false, flushes preceding requests before closing unless I/O is interrupted.
        force: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::CommandSend;

    #[test]
    fn command_send_size_stays_within_budget() {
        let size = std::mem::size_of::<CommandSend>();
        assert!(
            size <= 128,
            "CommandSend occupies {size} bytes, exceeding the 128-byte queue budget; review large variants"
        );
    }
}
