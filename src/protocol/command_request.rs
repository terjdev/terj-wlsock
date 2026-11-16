use crate::protocol::ObjectIntefaceData;
use crate::protocol::core;
#[cfg(feature = "ext-alpha-modifier")]
use crate::protocol::ext::alpha_modifier;
#[cfg(feature = "ext-background-effect")]
use crate::protocol::ext::background_effect;
#[cfg(feature = "ext-color-management")]
use crate::protocol::ext::color_management;
#[cfg(feature = "ext-color-representation")]
use crate::protocol::ext::color_representation;
#[cfg(feature = "ext-commit-timing")]
use crate::protocol::ext::commit_timing;
#[cfg(feature = "ext-content-type")]
use crate::protocol::ext::content_type;
#[cfg(feature = "ext-cursor-shape")]
use crate::protocol::ext::cursor_shape;
#[cfg(feature = "ext-data-control")]
use crate::protocol::ext::data_control as ext_data_control;
#[cfg(feature = "ext-dmabuf")]
use crate::protocol::ext::dmabuf;
#[cfg(feature = "ext-drm-lease")]
use crate::protocol::ext::drm_lease;
#[cfg(feature = "ext-fifo")]
use crate::protocol::ext::fifo;
#[cfg(feature = "ext-foreign-toplevel-list")]
use crate::protocol::ext::foreign_toplevel_list;
#[cfg(feature = "ext-fractional-scale")]
use crate::protocol::ext::fractional_scale;
#[cfg(feature = "ext-fullscreen-shell")]
use crate::protocol::ext::fullscreen_shell;
#[cfg(feature = "ext-idle-inhibit")]
use crate::protocol::ext::idle_inhibit;
#[cfg(feature = "ext-idle-notify")]
use crate::protocol::ext::idle_notify;
#[cfg(feature = "ext-image-capture-source")]
use crate::protocol::ext::image_capture_source;
#[cfg(feature = "ext-image-copy-capture")]
use crate::protocol::ext::image_copy_capture;
#[cfg(feature = "ext-input-method")]
use crate::protocol::ext::input_method;
#[cfg(feature = "ext-input-timestamps")]
use crate::protocol::ext::input_timestamps;
#[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
use crate::protocol::ext::keyboard_shortcuts_inhibit;
#[cfg(feature = "ext-linux-drm-syncobj")]
use crate::protocol::ext::linux_drm_syncobj;
#[cfg(feature = "ext-linux-explicit-synchronization")]
use crate::protocol::ext::linux_explicit_synchronization;
#[cfg(feature = "ext-pointer-constraints")]
use crate::protocol::ext::pointer_constraints;
#[cfg(feature = "ext-pointer-gestures")]
use crate::protocol::ext::pointer_gestures;
#[cfg(feature = "ext-pointer-warp")]
use crate::protocol::ext::pointer_warp;
#[cfg(feature = "ext-presentation-time")]
use crate::protocol::ext::presentation_time;
#[cfg(feature = "ext-primary-selection")]
use crate::protocol::ext::primary_selection;
#[cfg(feature = "ext-relative-pointer")]
use crate::protocol::ext::relative_pointer;
#[cfg(feature = "ext-security-context")]
use crate::protocol::ext::security_context;
#[cfg(feature = "ext-session-lock")]
use crate::protocol::ext::session_lock;
#[cfg(feature = "ext-single-pixel-buffer")]
use crate::protocol::ext::single_pixel_buffer;
#[cfg(feature = "ext-tablet")]
use crate::protocol::ext::tablet;
#[cfg(feature = "ext-tearing-control")]
use crate::protocol::ext::tearing_control;
#[cfg(feature = "ext-text-input")]
use crate::protocol::ext::text_input;
#[cfg(feature = "ext-transient-seat")]
use crate::protocol::ext::transient_seat;
#[cfg(feature = "ext-viewporter")]
use crate::protocol::ext::viewporter;
#[cfg(feature = "ext-workspace")]
use crate::protocol::ext::workspace;
#[cfg(feature = "ext-xdg-activation")]
use crate::protocol::ext::xdg_activation;
#[cfg(feature = "ext-xdg-decoration")]
use crate::protocol::ext::xdg_decoration;
#[cfg(feature = "ext-xdg-dialog")]
use crate::protocol::ext::xdg_dialog;
#[cfg(feature = "ext-xdg-foreign")]
use crate::protocol::ext::xdg_foreign;
#[cfg(feature = "ext-xdg-output")]
use crate::protocol::ext::xdg_output;
#[cfg(feature = "ext-xdg-session-management")]
use crate::protocol::ext::xdg_session_management;
#[cfg(feature = "ext-xdg-shell")]
use crate::protocol::ext::xdg_shell;
#[cfg(feature = "ext-xdg-system-bell")]
use crate::protocol::ext::xdg_system_bell;
#[cfg(feature = "ext-xdg-toplevel-drag")]
use crate::protocol::ext::xdg_toplevel_drag;
#[cfg(feature = "ext-xdg-toplevel-icon")]
use crate::protocol::ext::xdg_toplevel_icon;
#[cfg(feature = "ext-xdg-toplevel-tag")]
use crate::protocol::ext::xdg_toplevel_tag;
#[cfg(feature = "ext-xwayland-keyboard-grab")]
use crate::protocol::ext::xwayland_keyboard_grab;
#[cfg(feature = "ext-xwayland-shell")]
use crate::protocol::ext::xwayland_shell;
#[cfg(feature = "ext-xx-cutouts")]
use crate::protocol::ext::xx_cutouts;
#[cfg(feature = "ext-xx-fractional-scale")]
use crate::protocol::ext::xx_fractional_scale;
#[cfg(feature = "ext-xx-hotkey")]
use crate::protocol::ext::xx_hotkey;
#[cfg(feature = "ext-xx-image-capture-color-management")]
use crate::protocol::ext::xx_image_capture_color_management;
#[cfg(feature = "ext-xx-input-method")]
use crate::protocol::ext::xx_input_method;
#[cfg(feature = "ext-xx-keyboard-filter")]
use crate::protocol::ext::xx_keyboard_filter;
#[cfg(feature = "ext-xx-session-management")]
use crate::protocol::ext::xx_session_management;
#[cfg(feature = "ext-xx-text-input")]
use crate::protocol::ext::xx_text_input;
#[cfg(feature = "ext-xx-zones")]
use crate::protocol::ext::xx_zones;
#[cfg(feature = "wlr-data-control")]
use crate::protocol::wlr::data_control;
#[cfg(feature = "wlr-export-dmabuf")]
use crate::protocol::wlr::export_dmabuf;
#[cfg(feature = "wlr-foreign-toplevel-management")]
use crate::protocol::wlr::foreign_toplevel_management;
#[cfg(feature = "wlr-gamma-control")]
use crate::protocol::wlr::gamma_control;
#[cfg(feature = "wlr-input-inhibitor")]
use crate::protocol::wlr::input_inhibitor;
#[cfg(feature = "wlr-layer-shell")]
use crate::protocol::wlr::layer_shell;
#[cfg(feature = "wlr-output-management")]
use crate::protocol::wlr::output_management;
#[cfg(feature = "wlr-output-power-management")]
use crate::protocol::wlr::output_power_management;
#[cfg(feature = "wlr-screencopy")]
use crate::protocol::wlr::screencopy;
#[cfg(feature = "wlr-virtual-pointer")]
use crate::protocol::wlr::virtual_pointer;
use crate::protocol::{
    ClientState, CommandReader, CommandReaderExt, CommandWriter, InterfaceReader, ObjectInteface,
};
use crate::utils::reader::{FdPayloadReader, FdReaderError};
use crate::utils::writer::{FdPayloadWriter, FdWriterError};
use std::sync::{Arc, Mutex};

/// Groups enabled protocol requests by their defining protocol.
#[derive(Debug)]
pub enum CommandRequest {
    /// Core Wayland protocol commands.
    Core(core::CommandRequest),
    /// xx text input messages.
    #[cfg(feature = "ext-xx-text-input")]
    XxTextInput(xx_text_input::CommandRequest),
    /// xx input method messages.
    #[cfg(feature = "ext-xx-input-method")]
    XxInputMethod(xx_input_method::CommandRequest),
    /// xx fractional scale messages.
    #[cfg(feature = "ext-xx-fractional-scale")]
    XxFractionalScale(xx_fractional_scale::CommandRequest),
    /// zones messages.
    #[cfg(feature = "ext-xx-zones")]
    XxZones(xx_zones::CommandRequest),
    /// session management messages.
    #[cfg(feature = "ext-xx-session-management")]
    XxSessionManagement(xx_session_management::CommandRequest),
    /// keyboard filter messages.
    #[cfg(feature = "ext-xx-keyboard-filter")]
    XxKeyboardFilter(xx_keyboard_filter::CommandRequest),
    /// image capture color management messages.
    #[cfg(feature = "ext-xx-image-capture-color-management")]
    XxImageCaptureColorManagement(xx_image_capture_color_management::CommandRequest),
    /// hotkey messages.
    #[cfg(feature = "ext-xx-hotkey")]
    XxHotkey(xx_hotkey::CommandRequest),
    /// cutouts messages.
    #[cfg(feature = "ext-xx-cutouts")]
    XxCutouts(xx_cutouts::CommandRequest),
    /// output power management messages.
    #[cfg(feature = "wlr-output-power-management")]
    WlrOutputPowerManagement(output_power_management::CommandRequest),
    /// output management messages.
    #[cfg(feature = "wlr-output-management")]
    WlrOutputManagement(output_management::CommandRequest),
    /// input inhibitor messages.
    #[cfg(feature = "wlr-input-inhibitor")]
    WlrInputInhibitor(input_inhibitor::CommandRequest),
    /// gamma control messages.
    #[cfg(feature = "wlr-gamma-control")]
    WlrGammaControl(gamma_control::CommandRequest),
    /// foreign toplevel management messages.
    #[cfg(feature = "wlr-foreign-toplevel-management")]
    WlrForeignToplevelManagement(foreign_toplevel_management::CommandRequest),
    /// export dmabuf messages.
    #[cfg(feature = "wlr-export-dmabuf")]
    WlrExportDmabuf(export_dmabuf::CommandRequest),
    /// xwayland keyboard grab messages.
    #[cfg(feature = "ext-xwayland-keyboard-grab")]
    XwaylandKeyboardGrab(xwayland_keyboard_grab::CommandRequest),
    /// xdg output messages.
    #[cfg(feature = "ext-xdg-output")]
    XdgOutput(xdg_output::CommandRequest),
    /// xdg foreign messages.
    #[cfg(feature = "ext-xdg-foreign")]
    XdgForeign(xdg_foreign::CommandRequest),
    /// xdg decoration messages.
    #[cfg(feature = "ext-xdg-decoration")]
    XdgDecoration(xdg_decoration::CommandRequest),
    /// text input messages.
    #[cfg(feature = "ext-text-input")]
    TextInput(text_input::CommandRequest),
    /// relative pointer messages.
    #[cfg(feature = "ext-relative-pointer")]
    RelativePointer(relative_pointer::CommandRequest),
    /// primary selection messages.
    #[cfg(feature = "ext-primary-selection")]
    PrimarySelection(primary_selection::CommandRequest),
    /// pointer gestures messages.
    #[cfg(feature = "ext-pointer-gestures")]
    PointerGestures(pointer_gestures::CommandRequest),
    /// pointer constraints messages.
    #[cfg(feature = "ext-pointer-constraints")]
    PointerConstraints(pointer_constraints::CommandRequest),
    /// linux explicit synchronization messages.
    #[cfg(feature = "ext-linux-explicit-synchronization")]
    LinuxExplicitSynchronization(linux_explicit_synchronization::CommandRequest),
    /// keyboard shortcuts inhibit messages.
    #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
    KeyboardShortcutsInhibit(keyboard_shortcuts_inhibit::CommandRequest),
    /// input timestamps messages.
    #[cfg(feature = "ext-input-timestamps")]
    InputTimestamps(input_timestamps::CommandRequest),
    /// input method messages.
    #[cfg(feature = "ext-input-method")]
    InputMethod(input_method::CommandRequest),
    /// idle inhibit messages.
    #[cfg(feature = "ext-idle-inhibit")]
    IdleInhibit(idle_inhibit::CommandRequest),
    /// fullscreen shell messages.
    #[cfg(feature = "ext-fullscreen-shell")]
    FullscreenShell(fullscreen_shell::CommandRequest),
    /// Xwayland shell extension commands.
    #[cfg(feature = "ext-xwayland-shell")]
    XwaylandShell(xwayland_shell::CommandRequest),
    /// Xdg toplevel tag extension commands.
    #[cfg(feature = "ext-xdg-toplevel-tag")]
    XdgToplevelTag(xdg_toplevel_tag::CommandRequest),
    /// Xdg toplevel icon extension commands.
    #[cfg(feature = "ext-xdg-toplevel-icon")]
    XdgToplevelIcon(xdg_toplevel_icon::CommandRequest),
    /// Xdg toplevel drag extension commands.
    #[cfg(feature = "ext-xdg-toplevel-drag")]
    XdgToplevelDrag(xdg_toplevel_drag::CommandRequest),
    /// Xdg system bell extension commands.
    #[cfg(feature = "ext-xdg-system-bell")]
    XdgSystemBell(xdg_system_bell::CommandRequest),
    /// Xdg session management extension commands.
    #[cfg(feature = "ext-xdg-session-management")]
    XdgSessionManagement(xdg_session_management::CommandRequest),
    /// Xdg dialog extension commands.
    #[cfg(feature = "ext-xdg-dialog")]
    XdgDialog(xdg_dialog::CommandRequest),
    /// Xdg activation extension commands.
    #[cfg(feature = "ext-xdg-activation")]
    XdgActivation(xdg_activation::CommandRequest),
    /// Tearing control extension commands.
    #[cfg(feature = "ext-tearing-control")]
    TearingControl(tearing_control::CommandRequest),
    /// Single pixel buffer extension commands.
    #[cfg(feature = "ext-single-pixel-buffer")]
    SinglePixelBuffer(single_pixel_buffer::CommandRequest),
    /// Security context extension commands.
    #[cfg(feature = "ext-security-context")]
    SecurityContext(security_context::CommandRequest),
    /// Pointer warp extension commands.
    #[cfg(feature = "ext-pointer-warp")]
    PointerWarp(pointer_warp::CommandRequest),
    /// Linux drm syncobj extension commands.
    #[cfg(feature = "ext-linux-drm-syncobj")]
    LinuxDrmSyncobj(linux_drm_syncobj::CommandRequest),
    /// Fractional scale extension commands.
    #[cfg(feature = "ext-fractional-scale")]
    FractionalScale(fractional_scale::CommandRequest),
    /// Fifo extension commands.
    #[cfg(feature = "ext-fifo")]
    Fifo(fifo::CommandRequest),
    /// Workspace extension commands.
    #[cfg(feature = "ext-workspace")]
    Workspace(workspace::CommandRequest),
    /// Transient seat extension commands.
    #[cfg(feature = "ext-transient-seat")]
    TransientSeat(transient_seat::CommandRequest),
    /// Session lock extension commands.
    #[cfg(feature = "ext-session-lock")]
    SessionLock(session_lock::CommandRequest),
    /// Image copy capture extension commands.
    #[cfg(feature = "ext-image-copy-capture")]
    ImageCopyCapture(image_copy_capture::CommandRequest),
    /// Image capture source extension commands.
    #[cfg(feature = "ext-image-capture-source")]
    ImageCaptureSource(image_capture_source::CommandRequest),
    /// Idle notify extension commands.
    #[cfg(feature = "ext-idle-notify")]
    IdleNotify(idle_notify::CommandRequest),
    /// Foreign toplevel list extension commands.
    #[cfg(feature = "ext-foreign-toplevel-list")]
    ForeignToplevelList(foreign_toplevel_list::CommandRequest),
    /// Color representation extension commands.
    #[cfg(feature = "ext-color-representation")]
    ColorRepresentation(color_representation::CommandRequest),
    /// Color management extension commands.
    #[cfg(feature = "ext-color-management")]
    ColorManagement(color_management::CommandRequest),
    /// Data control extension commands.
    #[cfg(feature = "ext-data-control")]
    DataControl(ext_data_control::CommandRequest),
    /// Background effect extension commands.
    #[cfg(feature = "ext-background-effect")]
    BackgroundEffect(background_effect::CommandRequest),
    /// DRM lease extension commands.
    #[cfg(feature = "ext-drm-lease")]
    DrmLease(drm_lease::CommandRequest),
    /// Cursor shape extension commands.
    #[cfg(feature = "ext-cursor-shape")]
    CursorShape(cursor_shape::CommandRequest),
    /// Content type extension commands.
    #[cfg(feature = "ext-content-type")]
    ContentType(content_type::CommandRequest),
    /// Commit timing extension commands.
    #[cfg(feature = "ext-commit-timing")]
    CommitTiming(commit_timing::CommandRequest),
    /// Alpha modifier extension commands.
    #[cfg(feature = "ext-alpha-modifier")]
    AlphaModifier(alpha_modifier::CommandRequest),
    /// WLR screencopy extension commands.
    #[cfg(feature = "wlr-screencopy")]
    WlrScreencopy(screencopy::CommandRequest),
    /// WLR virtual pointer extension commands.
    #[cfg(feature = "wlr-virtual-pointer")]
    WlrVirtualPointer(virtual_pointer::CommandRequest),
    /// WLR data control extension commands.
    #[cfg(feature = "wlr-data-control")]
    WlrDataControl(data_control::CommandRequest),
    /// WLR layer shell extension commands.
    #[cfg(feature = "wlr-layer-shell")]
    WlrLayerShell(layer_shell::CommandRequest),
    /// Tablet extension commands.
    #[cfg(feature = "ext-tablet")]
    Tablet(tablet::CommandRequest),
    /// XDG shell extension commands.
    #[cfg(feature = "ext-xdg-shell")]
    XdgShell(xdg_shell::CommandRequest),
    /// Linux DMA-BUF extension commands.
    #[cfg(feature = "ext-dmabuf")]
    Dmabuf(dmabuf::CommandRequest),
    /// Presentation time extension commands.
    #[cfg(feature = "ext-presentation-time")]
    PresentationTime(presentation_time::CommandRequest),
    /// Viewporter extension commands.
    #[cfg(feature = "ext-viewporter")]
    Viewporter(viewporter::CommandRequest),
}

impl CommandReader<Self> for CommandRequest {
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

impl InterfaceReader for CommandRequest {
    async fn read_with_interface(
        object_id: u32,
        opcode: u16,
        interface: ObjectIntefaceData,
        reader: &mut FdPayloadReader<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<Self, FdReaderError> {
        match interface.interface_type() {
            #[cfg(feature = "ext-dmabuf")]
            ObjectInteface::Dmabuf(_) => Ok(Self::Dmabuf(
                dmabuf::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-shell")]
            ObjectInteface::XdgShell(_) => Ok(Self::XdgShell(
                xdg_shell::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-tablet")]
            ObjectInteface::Tablet(_) => Ok(Self::Tablet(
                tablet::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-layer-shell")]
            ObjectInteface::WlrLayerShell(_) => Ok(Self::WlrLayerShell(
                layer_shell::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-data-control")]
            ObjectInteface::WlrDataControl(_) => Ok(Self::WlrDataControl(
                data_control::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-virtual-pointer")]
            ObjectInteface::WlrVirtualPointer(_) => Ok(Self::WlrVirtualPointer(
                virtual_pointer::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-screencopy")]
            ObjectInteface::WlrScreencopy(_) => Ok(Self::WlrScreencopy(
                screencopy::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-alpha-modifier")]
            ObjectInteface::AlphaModifier(_) => Ok(Self::AlphaModifier(
                alpha_modifier::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-commit-timing")]
            ObjectInteface::CommitTiming(_) => Ok(Self::CommitTiming(
                commit_timing::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-content-type")]
            ObjectInteface::ContentType(_) => Ok(Self::ContentType(
                content_type::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-cursor-shape")]
            ObjectInteface::CursorShape(_) => Ok(Self::CursorShape(
                cursor_shape::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-drm-lease")]
            ObjectInteface::DrmLease(_) => Ok(Self::DrmLease(
                drm_lease::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-background-effect")]
            ObjectInteface::BackgroundEffect(_) => Ok(Self::BackgroundEffect(
                background_effect::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-data-control")]
            ObjectInteface::DataControl(_) => Ok(Self::DataControl(
                ext_data_control::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-color-management")]
            ObjectInteface::ColorManagement(_) => Ok(Self::ColorManagement(
                color_management::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-color-representation")]
            ObjectInteface::ColorRepresentation(_) => Ok(Self::ColorRepresentation(
                color_representation::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-foreign-toplevel-list")]
            ObjectInteface::ForeignToplevelList(_) => Ok(Self::ForeignToplevelList(
                foreign_toplevel_list::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-idle-notify")]
            ObjectInteface::IdleNotify(_) => Ok(Self::IdleNotify(
                idle_notify::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-image-capture-source")]
            ObjectInteface::ImageCaptureSource(_) => Ok(Self::ImageCaptureSource(
                image_capture_source::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-image-copy-capture")]
            ObjectInteface::ImageCopyCapture(_) => Ok(Self::ImageCopyCapture(
                image_copy_capture::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-session-lock")]
            ObjectInteface::SessionLock(_) => Ok(Self::SessionLock(
                session_lock::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-transient-seat")]
            ObjectInteface::TransientSeat(_) => Ok(Self::TransientSeat(
                transient_seat::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-workspace")]
            ObjectInteface::Workspace(_) => Ok(Self::Workspace(
                workspace::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-fifo")]
            ObjectInteface::Fifo(_) => Ok(Self::Fifo(
                fifo::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-fractional-scale")]
            ObjectInteface::FractionalScale(_) => Ok(Self::FractionalScale(
                fractional_scale::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-linux-drm-syncobj")]
            ObjectInteface::LinuxDrmSyncobj(_) => Ok(Self::LinuxDrmSyncobj(
                linux_drm_syncobj::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-pointer-warp")]
            ObjectInteface::PointerWarp(_) => Ok(Self::PointerWarp(
                pointer_warp::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-security-context")]
            ObjectInteface::SecurityContext(_) => Ok(Self::SecurityContext(
                security_context::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-single-pixel-buffer")]
            ObjectInteface::SinglePixelBuffer(_) => Ok(Self::SinglePixelBuffer(
                single_pixel_buffer::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-tearing-control")]
            ObjectInteface::TearingControl(_) => Ok(Self::TearingControl(
                tearing_control::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-activation")]
            ObjectInteface::XdgActivation(_) => Ok(Self::XdgActivation(
                xdg_activation::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-dialog")]
            ObjectInteface::XdgDialog(_) => Ok(Self::XdgDialog(
                xdg_dialog::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-session-management")]
            ObjectInteface::XdgSessionManagement(_) => Ok(Self::XdgSessionManagement(
                xdg_session_management::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-system-bell")]
            ObjectInteface::XdgSystemBell(_) => Ok(Self::XdgSystemBell(
                xdg_system_bell::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-toplevel-drag")]
            ObjectInteface::XdgToplevelDrag(_) => Ok(Self::XdgToplevelDrag(
                xdg_toplevel_drag::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-toplevel-icon")]
            ObjectInteface::XdgToplevelIcon(_) => Ok(Self::XdgToplevelIcon(
                xdg_toplevel_icon::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-toplevel-tag")]
            ObjectInteface::XdgToplevelTag(_) => Ok(Self::XdgToplevelTag(
                xdg_toplevel_tag::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xwayland-shell")]
            ObjectInteface::XwaylandShell(_) => Ok(Self::XwaylandShell(
                xwayland_shell::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-fullscreen-shell")]
            ObjectInteface::FullscreenShell(_) => Ok(Self::FullscreenShell(
                fullscreen_shell::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-idle-inhibit")]
            ObjectInteface::IdleInhibit(_) => Ok(Self::IdleInhibit(
                idle_inhibit::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-input-method")]
            ObjectInteface::InputMethod(_) => Ok(Self::InputMethod(
                input_method::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-input-timestamps")]
            ObjectInteface::InputTimestamps(_) => Ok(Self::InputTimestamps(
                input_timestamps::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
            ObjectInteface::KeyboardShortcutsInhibit(_) => Ok(Self::KeyboardShortcutsInhibit(
                keyboard_shortcuts_inhibit::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-linux-explicit-synchronization")]
            ObjectInteface::LinuxExplicitSynchronization(_) => {
                Ok(Self::LinuxExplicitSynchronization(
                    linux_explicit_synchronization::CommandRequest::read_with_interface(
                        object_id, opcode, interface, reader, state,
                    )
                    .await?,
                ))
            }
            #[cfg(feature = "ext-pointer-constraints")]
            ObjectInteface::PointerConstraints(_) => Ok(Self::PointerConstraints(
                pointer_constraints::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-pointer-gestures")]
            ObjectInteface::PointerGestures(_) => Ok(Self::PointerGestures(
                pointer_gestures::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-primary-selection")]
            ObjectInteface::PrimarySelection(_) => Ok(Self::PrimarySelection(
                primary_selection::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-relative-pointer")]
            ObjectInteface::RelativePointer(_) => Ok(Self::RelativePointer(
                relative_pointer::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-text-input")]
            ObjectInteface::TextInput(_) => Ok(Self::TextInput(
                text_input::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-decoration")]
            ObjectInteface::XdgDecoration(_) => Ok(Self::XdgDecoration(
                xdg_decoration::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-foreign")]
            ObjectInteface::XdgForeign(_) => Ok(Self::XdgForeign(
                xdg_foreign::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xdg-output")]
            ObjectInteface::XdgOutput(_) => Ok(Self::XdgOutput(
                xdg_output::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xwayland-keyboard-grab")]
            ObjectInteface::XwaylandKeyboardGrab(_) => Ok(Self::XwaylandKeyboardGrab(
                xwayland_keyboard_grab::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-export-dmabuf")]
            ObjectInteface::WlrExportDmabuf(_) => Ok(Self::WlrExportDmabuf(
                export_dmabuf::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-foreign-toplevel-management")]
            ObjectInteface::WlrForeignToplevelManagement(_) => {
                Ok(Self::WlrForeignToplevelManagement(
                    foreign_toplevel_management::CommandRequest::read_with_interface(
                        object_id, opcode, interface, reader, state,
                    )
                    .await?,
                ))
            }
            #[cfg(feature = "wlr-gamma-control")]
            ObjectInteface::WlrGammaControl(_) => Ok(Self::WlrGammaControl(
                gamma_control::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-input-inhibitor")]
            ObjectInteface::WlrInputInhibitor(_) => Ok(Self::WlrInputInhibitor(
                input_inhibitor::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-output-management")]
            ObjectInteface::WlrOutputManagement(_) => Ok(Self::WlrOutputManagement(
                output_management::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "wlr-output-power-management")]
            ObjectInteface::WlrOutputPowerManagement(_) => Ok(Self::WlrOutputPowerManagement(
                output_power_management::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-cutouts")]
            ObjectInteface::XxCutouts(_) => Ok(Self::XxCutouts(
                xx_cutouts::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-hotkey")]
            ObjectInteface::XxHotkey(_) => Ok(Self::XxHotkey(
                xx_hotkey::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-image-capture-color-management")]
            ObjectInteface::XxImageCaptureColorManagement(_) => {
                Ok(Self::XxImageCaptureColorManagement(
                    xx_image_capture_color_management::CommandRequest::read_with_interface(
                        object_id, opcode, interface, reader, state,
                    )
                    .await?,
                ))
            }
            #[cfg(feature = "ext-xx-keyboard-filter")]
            ObjectInteface::XxKeyboardFilter(_) => Ok(Self::XxKeyboardFilter(
                xx_keyboard_filter::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-session-management")]
            ObjectInteface::XxSessionManagement(_) => Ok(Self::XxSessionManagement(
                xx_session_management::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-zones")]
            ObjectInteface::XxZones(_) => Ok(Self::XxZones(
                xx_zones::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-fractional-scale")]
            ObjectInteface::XxFractionalScale(_) => Ok(Self::XxFractionalScale(
                xx_fractional_scale::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-input-method")]
            ObjectInteface::XxInputMethod(_) => Ok(Self::XxInputMethod(
                xx_input_method::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-xx-text-input")]
            ObjectInteface::XxTextInput(_) => Ok(Self::XxTextInput(
                xx_text_input::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            ObjectInteface::Core(_) => Ok(Self::Core(
                core::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-presentation-time")]
            ObjectInteface::PresentationTime(_) => Ok(Self::PresentationTime(
                presentation_time::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
            #[cfg(feature = "ext-viewporter")]
            ObjectInteface::Viewporter(_) => Ok(Self::Viewporter(
                viewporter::CommandRequest::read_with_interface(
                    object_id, opcode, interface, reader, state,
                )
                .await?,
            )),
        }
    }
}

impl CommandWriter for CommandRequest {
    fn object_id(&self) -> u32 {
        match self {
            Self::Core(command) => command.object_id(),
            #[cfg(feature = "ext-xx-text-input")]
            Self::XxTextInput(command) => command.object_id(),
            #[cfg(feature = "ext-xx-input-method")]
            Self::XxInputMethod(command) => command.object_id(),
            #[cfg(feature = "ext-xx-fractional-scale")]
            Self::XxFractionalScale(command) => command.object_id(),
            #[cfg(feature = "ext-xx-zones")]
            Self::XxZones(command) => command.object_id(),
            #[cfg(feature = "ext-xx-session-management")]
            Self::XxSessionManagement(command) => command.object_id(),
            #[cfg(feature = "ext-xx-keyboard-filter")]
            Self::XxKeyboardFilter(command) => command.object_id(),
            #[cfg(feature = "ext-xx-image-capture-color-management")]
            Self::XxImageCaptureColorManagement(command) => command.object_id(),
            #[cfg(feature = "ext-xx-hotkey")]
            Self::XxHotkey(command) => command.object_id(),
            #[cfg(feature = "ext-xx-cutouts")]
            Self::XxCutouts(command) => command.object_id(),
            #[cfg(feature = "wlr-output-power-management")]
            Self::WlrOutputPowerManagement(command) => command.object_id(),
            #[cfg(feature = "wlr-output-management")]
            Self::WlrOutputManagement(command) => command.object_id(),
            #[cfg(feature = "wlr-input-inhibitor")]
            Self::WlrInputInhibitor(command) => command.object_id(),
            #[cfg(feature = "wlr-gamma-control")]
            Self::WlrGammaControl(command) => command.object_id(),
            #[cfg(feature = "wlr-foreign-toplevel-management")]
            Self::WlrForeignToplevelManagement(command) => command.object_id(),
            #[cfg(feature = "wlr-export-dmabuf")]
            Self::WlrExportDmabuf(command) => command.object_id(),
            #[cfg(feature = "ext-xwayland-keyboard-grab")]
            Self::XwaylandKeyboardGrab(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-output")]
            Self::XdgOutput(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-foreign")]
            Self::XdgForeign(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-decoration")]
            Self::XdgDecoration(command) => command.object_id(),
            #[cfg(feature = "ext-text-input")]
            Self::TextInput(command) => command.object_id(),
            #[cfg(feature = "ext-relative-pointer")]
            Self::RelativePointer(command) => command.object_id(),
            #[cfg(feature = "ext-primary-selection")]
            Self::PrimarySelection(command) => command.object_id(),
            #[cfg(feature = "ext-pointer-gestures")]
            Self::PointerGestures(command) => command.object_id(),
            #[cfg(feature = "ext-pointer-constraints")]
            Self::PointerConstraints(command) => command.object_id(),
            #[cfg(feature = "ext-linux-explicit-synchronization")]
            Self::LinuxExplicitSynchronization(command) => command.object_id(),
            #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
            Self::KeyboardShortcutsInhibit(command) => command.object_id(),
            #[cfg(feature = "ext-input-timestamps")]
            Self::InputTimestamps(command) => command.object_id(),
            #[cfg(feature = "ext-input-method")]
            Self::InputMethod(command) => command.object_id(),
            #[cfg(feature = "ext-idle-inhibit")]
            Self::IdleInhibit(command) => command.object_id(),
            #[cfg(feature = "ext-fullscreen-shell")]
            Self::FullscreenShell(command) => command.object_id(),
            #[cfg(feature = "ext-xwayland-shell")]
            Self::XwaylandShell(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-toplevel-tag")]
            Self::XdgToplevelTag(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-toplevel-icon")]
            Self::XdgToplevelIcon(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-toplevel-drag")]
            Self::XdgToplevelDrag(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-system-bell")]
            Self::XdgSystemBell(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-session-management")]
            Self::XdgSessionManagement(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-dialog")]
            Self::XdgDialog(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-activation")]
            Self::XdgActivation(command) => command.object_id(),
            #[cfg(feature = "ext-tearing-control")]
            Self::TearingControl(command) => command.object_id(),
            #[cfg(feature = "ext-single-pixel-buffer")]
            Self::SinglePixelBuffer(command) => command.object_id(),
            #[cfg(feature = "ext-security-context")]
            Self::SecurityContext(command) => command.object_id(),
            #[cfg(feature = "ext-pointer-warp")]
            Self::PointerWarp(command) => command.object_id(),
            #[cfg(feature = "ext-linux-drm-syncobj")]
            Self::LinuxDrmSyncobj(command) => command.object_id(),
            #[cfg(feature = "ext-fractional-scale")]
            Self::FractionalScale(command) => command.object_id(),
            #[cfg(feature = "ext-fifo")]
            Self::Fifo(command) => command.object_id(),
            #[cfg(feature = "ext-workspace")]
            Self::Workspace(command) => command.object_id(),
            #[cfg(feature = "ext-transient-seat")]
            Self::TransientSeat(command) => command.object_id(),
            #[cfg(feature = "ext-session-lock")]
            Self::SessionLock(command) => command.object_id(),
            #[cfg(feature = "ext-image-copy-capture")]
            Self::ImageCopyCapture(command) => command.object_id(),
            #[cfg(feature = "ext-image-capture-source")]
            Self::ImageCaptureSource(command) => command.object_id(),
            #[cfg(feature = "ext-idle-notify")]
            Self::IdleNotify(command) => command.object_id(),
            #[cfg(feature = "ext-foreign-toplevel-list")]
            Self::ForeignToplevelList(command) => command.object_id(),
            #[cfg(feature = "ext-color-representation")]
            Self::ColorRepresentation(command) => command.object_id(),
            #[cfg(feature = "ext-color-management")]
            Self::ColorManagement(command) => command.object_id(),
            #[cfg(feature = "ext-data-control")]
            Self::DataControl(command) => command.object_id(),
            #[cfg(feature = "ext-background-effect")]
            Self::BackgroundEffect(command) => command.object_id(),
            #[cfg(feature = "ext-drm-lease")]
            Self::DrmLease(command) => command.object_id(),
            #[cfg(feature = "ext-cursor-shape")]
            Self::CursorShape(command) => command.object_id(),
            #[cfg(feature = "ext-content-type")]
            Self::ContentType(command) => command.object_id(),
            #[cfg(feature = "ext-commit-timing")]
            Self::CommitTiming(command) => command.object_id(),
            #[cfg(feature = "ext-alpha-modifier")]
            Self::AlphaModifier(command) => command.object_id(),
            #[cfg(feature = "wlr-screencopy")]
            Self::WlrScreencopy(command) => command.object_id(),
            #[cfg(feature = "wlr-virtual-pointer")]
            Self::WlrVirtualPointer(command) => command.object_id(),
            #[cfg(feature = "wlr-data-control")]
            Self::WlrDataControl(command) => command.object_id(),
            #[cfg(feature = "wlr-layer-shell")]
            Self::WlrLayerShell(command) => command.object_id(),
            #[cfg(feature = "ext-tablet")]
            Self::Tablet(command) => command.object_id(),
            #[cfg(feature = "ext-xdg-shell")]
            Self::XdgShell(command) => command.object_id(),
            #[cfg(feature = "ext-dmabuf")]
            Self::Dmabuf(command) => command.object_id(),
            #[cfg(feature = "ext-presentation-time")]
            Self::PresentationTime(command) => command.object_id(),
            #[cfg(feature = "ext-viewporter")]
            Self::Viewporter(command) => command.object_id(),
        }
    }
    fn opcode(&self) -> u16 {
        match self {
            Self::Core(command) => command.opcode(),
            #[cfg(feature = "ext-xx-text-input")]
            Self::XxTextInput(command) => command.opcode(),
            #[cfg(feature = "ext-xx-input-method")]
            Self::XxInputMethod(command) => command.opcode(),
            #[cfg(feature = "ext-xx-fractional-scale")]
            Self::XxFractionalScale(command) => command.opcode(),
            #[cfg(feature = "ext-xx-zones")]
            Self::XxZones(command) => command.opcode(),
            #[cfg(feature = "ext-xx-session-management")]
            Self::XxSessionManagement(command) => command.opcode(),
            #[cfg(feature = "ext-xx-keyboard-filter")]
            Self::XxKeyboardFilter(command) => command.opcode(),
            #[cfg(feature = "ext-xx-image-capture-color-management")]
            Self::XxImageCaptureColorManagement(command) => command.opcode(),
            #[cfg(feature = "ext-xx-hotkey")]
            Self::XxHotkey(command) => command.opcode(),
            #[cfg(feature = "ext-xx-cutouts")]
            Self::XxCutouts(command) => command.opcode(),
            #[cfg(feature = "wlr-output-power-management")]
            Self::WlrOutputPowerManagement(command) => command.opcode(),
            #[cfg(feature = "wlr-output-management")]
            Self::WlrOutputManagement(command) => command.opcode(),
            #[cfg(feature = "wlr-input-inhibitor")]
            Self::WlrInputInhibitor(command) => command.opcode(),
            #[cfg(feature = "wlr-gamma-control")]
            Self::WlrGammaControl(command) => command.opcode(),
            #[cfg(feature = "wlr-foreign-toplevel-management")]
            Self::WlrForeignToplevelManagement(command) => command.opcode(),
            #[cfg(feature = "wlr-export-dmabuf")]
            Self::WlrExportDmabuf(command) => command.opcode(),
            #[cfg(feature = "ext-xwayland-keyboard-grab")]
            Self::XwaylandKeyboardGrab(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-output")]
            Self::XdgOutput(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-foreign")]
            Self::XdgForeign(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-decoration")]
            Self::XdgDecoration(command) => command.opcode(),
            #[cfg(feature = "ext-text-input")]
            Self::TextInput(command) => command.opcode(),
            #[cfg(feature = "ext-relative-pointer")]
            Self::RelativePointer(command) => command.opcode(),
            #[cfg(feature = "ext-primary-selection")]
            Self::PrimarySelection(command) => command.opcode(),
            #[cfg(feature = "ext-pointer-gestures")]
            Self::PointerGestures(command) => command.opcode(),
            #[cfg(feature = "ext-pointer-constraints")]
            Self::PointerConstraints(command) => command.opcode(),
            #[cfg(feature = "ext-linux-explicit-synchronization")]
            Self::LinuxExplicitSynchronization(command) => command.opcode(),
            #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
            Self::KeyboardShortcutsInhibit(command) => command.opcode(),
            #[cfg(feature = "ext-input-timestamps")]
            Self::InputTimestamps(command) => command.opcode(),
            #[cfg(feature = "ext-input-method")]
            Self::InputMethod(command) => command.opcode(),
            #[cfg(feature = "ext-idle-inhibit")]
            Self::IdleInhibit(command) => command.opcode(),
            #[cfg(feature = "ext-fullscreen-shell")]
            Self::FullscreenShell(command) => command.opcode(),
            #[cfg(feature = "ext-xwayland-shell")]
            Self::XwaylandShell(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-toplevel-tag")]
            Self::XdgToplevelTag(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-toplevel-icon")]
            Self::XdgToplevelIcon(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-toplevel-drag")]
            Self::XdgToplevelDrag(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-system-bell")]
            Self::XdgSystemBell(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-session-management")]
            Self::XdgSessionManagement(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-dialog")]
            Self::XdgDialog(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-activation")]
            Self::XdgActivation(command) => command.opcode(),
            #[cfg(feature = "ext-tearing-control")]
            Self::TearingControl(command) => command.opcode(),
            #[cfg(feature = "ext-single-pixel-buffer")]
            Self::SinglePixelBuffer(command) => command.opcode(),
            #[cfg(feature = "ext-security-context")]
            Self::SecurityContext(command) => command.opcode(),
            #[cfg(feature = "ext-pointer-warp")]
            Self::PointerWarp(command) => command.opcode(),
            #[cfg(feature = "ext-linux-drm-syncobj")]
            Self::LinuxDrmSyncobj(command) => command.opcode(),
            #[cfg(feature = "ext-fractional-scale")]
            Self::FractionalScale(command) => command.opcode(),
            #[cfg(feature = "ext-fifo")]
            Self::Fifo(command) => command.opcode(),
            #[cfg(feature = "ext-workspace")]
            Self::Workspace(command) => command.opcode(),
            #[cfg(feature = "ext-transient-seat")]
            Self::TransientSeat(command) => command.opcode(),
            #[cfg(feature = "ext-session-lock")]
            Self::SessionLock(command) => command.opcode(),
            #[cfg(feature = "ext-image-copy-capture")]
            Self::ImageCopyCapture(command) => command.opcode(),
            #[cfg(feature = "ext-image-capture-source")]
            Self::ImageCaptureSource(command) => command.opcode(),
            #[cfg(feature = "ext-idle-notify")]
            Self::IdleNotify(command) => command.opcode(),
            #[cfg(feature = "ext-foreign-toplevel-list")]
            Self::ForeignToplevelList(command) => command.opcode(),
            #[cfg(feature = "ext-color-representation")]
            Self::ColorRepresentation(command) => command.opcode(),
            #[cfg(feature = "ext-color-management")]
            Self::ColorManagement(command) => command.opcode(),
            #[cfg(feature = "ext-data-control")]
            Self::DataControl(command) => command.opcode(),
            #[cfg(feature = "ext-background-effect")]
            Self::BackgroundEffect(command) => command.opcode(),
            #[cfg(feature = "ext-drm-lease")]
            Self::DrmLease(command) => command.opcode(),
            #[cfg(feature = "ext-cursor-shape")]
            Self::CursorShape(command) => command.opcode(),
            #[cfg(feature = "ext-content-type")]
            Self::ContentType(command) => command.opcode(),
            #[cfg(feature = "ext-commit-timing")]
            Self::CommitTiming(command) => command.opcode(),
            #[cfg(feature = "ext-alpha-modifier")]
            Self::AlphaModifier(command) => command.opcode(),
            #[cfg(feature = "wlr-screencopy")]
            Self::WlrScreencopy(command) => command.opcode(),
            #[cfg(feature = "wlr-virtual-pointer")]
            Self::WlrVirtualPointer(command) => command.opcode(),
            #[cfg(feature = "wlr-data-control")]
            Self::WlrDataControl(command) => command.opcode(),
            #[cfg(feature = "wlr-layer-shell")]
            Self::WlrLayerShell(command) => command.opcode(),
            #[cfg(feature = "ext-tablet")]
            Self::Tablet(command) => command.opcode(),
            #[cfg(feature = "ext-xdg-shell")]
            Self::XdgShell(command) => command.opcode(),
            #[cfg(feature = "ext-dmabuf")]
            Self::Dmabuf(command) => command.opcode(),
            #[cfg(feature = "ext-presentation-time")]
            Self::PresentationTime(command) => command.opcode(),
            #[cfg(feature = "ext-viewporter")]
            Self::Viewporter(command) => command.opcode(),
        }
    }
    fn payload_size(&self) -> usize {
        match self {
            Self::Core(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-text-input")]
            Self::XxTextInput(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-input-method")]
            Self::XxInputMethod(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-fractional-scale")]
            Self::XxFractionalScale(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-zones")]
            Self::XxZones(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-session-management")]
            Self::XxSessionManagement(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-keyboard-filter")]
            Self::XxKeyboardFilter(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-image-capture-color-management")]
            Self::XxImageCaptureColorManagement(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-hotkey")]
            Self::XxHotkey(command) => command.payload_size(),
            #[cfg(feature = "ext-xx-cutouts")]
            Self::XxCutouts(command) => command.payload_size(),
            #[cfg(feature = "wlr-output-power-management")]
            Self::WlrOutputPowerManagement(command) => command.payload_size(),
            #[cfg(feature = "wlr-output-management")]
            Self::WlrOutputManagement(command) => command.payload_size(),
            #[cfg(feature = "wlr-input-inhibitor")]
            Self::WlrInputInhibitor(command) => command.payload_size(),
            #[cfg(feature = "wlr-gamma-control")]
            Self::WlrGammaControl(command) => command.payload_size(),
            #[cfg(feature = "wlr-foreign-toplevel-management")]
            Self::WlrForeignToplevelManagement(command) => command.payload_size(),
            #[cfg(feature = "wlr-export-dmabuf")]
            Self::WlrExportDmabuf(command) => command.payload_size(),
            #[cfg(feature = "ext-xwayland-keyboard-grab")]
            Self::XwaylandKeyboardGrab(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-output")]
            Self::XdgOutput(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-foreign")]
            Self::XdgForeign(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-decoration")]
            Self::XdgDecoration(command) => command.payload_size(),
            #[cfg(feature = "ext-text-input")]
            Self::TextInput(command) => command.payload_size(),
            #[cfg(feature = "ext-relative-pointer")]
            Self::RelativePointer(command) => command.payload_size(),
            #[cfg(feature = "ext-primary-selection")]
            Self::PrimarySelection(command) => command.payload_size(),
            #[cfg(feature = "ext-pointer-gestures")]
            Self::PointerGestures(command) => command.payload_size(),
            #[cfg(feature = "ext-pointer-constraints")]
            Self::PointerConstraints(command) => command.payload_size(),
            #[cfg(feature = "ext-linux-explicit-synchronization")]
            Self::LinuxExplicitSynchronization(command) => command.payload_size(),
            #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
            Self::KeyboardShortcutsInhibit(command) => command.payload_size(),
            #[cfg(feature = "ext-input-timestamps")]
            Self::InputTimestamps(command) => command.payload_size(),
            #[cfg(feature = "ext-input-method")]
            Self::InputMethod(command) => command.payload_size(),
            #[cfg(feature = "ext-idle-inhibit")]
            Self::IdleInhibit(command) => command.payload_size(),
            #[cfg(feature = "ext-fullscreen-shell")]
            Self::FullscreenShell(command) => command.payload_size(),
            #[cfg(feature = "ext-xwayland-shell")]
            Self::XwaylandShell(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-toplevel-tag")]
            Self::XdgToplevelTag(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-toplevel-icon")]
            Self::XdgToplevelIcon(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-toplevel-drag")]
            Self::XdgToplevelDrag(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-system-bell")]
            Self::XdgSystemBell(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-session-management")]
            Self::XdgSessionManagement(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-dialog")]
            Self::XdgDialog(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-activation")]
            Self::XdgActivation(command) => command.payload_size(),
            #[cfg(feature = "ext-tearing-control")]
            Self::TearingControl(command) => command.payload_size(),
            #[cfg(feature = "ext-single-pixel-buffer")]
            Self::SinglePixelBuffer(command) => command.payload_size(),
            #[cfg(feature = "ext-security-context")]
            Self::SecurityContext(command) => command.payload_size(),
            #[cfg(feature = "ext-pointer-warp")]
            Self::PointerWarp(command) => command.payload_size(),
            #[cfg(feature = "ext-linux-drm-syncobj")]
            Self::LinuxDrmSyncobj(command) => command.payload_size(),
            #[cfg(feature = "ext-fractional-scale")]
            Self::FractionalScale(command) => command.payload_size(),
            #[cfg(feature = "ext-fifo")]
            Self::Fifo(command) => command.payload_size(),
            #[cfg(feature = "ext-workspace")]
            Self::Workspace(command) => command.payload_size(),
            #[cfg(feature = "ext-transient-seat")]
            Self::TransientSeat(command) => command.payload_size(),
            #[cfg(feature = "ext-session-lock")]
            Self::SessionLock(command) => command.payload_size(),
            #[cfg(feature = "ext-image-copy-capture")]
            Self::ImageCopyCapture(command) => command.payload_size(),
            #[cfg(feature = "ext-image-capture-source")]
            Self::ImageCaptureSource(command) => command.payload_size(),
            #[cfg(feature = "ext-idle-notify")]
            Self::IdleNotify(command) => command.payload_size(),
            #[cfg(feature = "ext-foreign-toplevel-list")]
            Self::ForeignToplevelList(command) => command.payload_size(),
            #[cfg(feature = "ext-color-representation")]
            Self::ColorRepresentation(command) => command.payload_size(),
            #[cfg(feature = "ext-color-management")]
            Self::ColorManagement(command) => command.payload_size(),
            #[cfg(feature = "ext-data-control")]
            Self::DataControl(command) => command.payload_size(),
            #[cfg(feature = "ext-background-effect")]
            Self::BackgroundEffect(command) => command.payload_size(),
            #[cfg(feature = "ext-drm-lease")]
            Self::DrmLease(command) => command.payload_size(),
            #[cfg(feature = "ext-cursor-shape")]
            Self::CursorShape(command) => command.payload_size(),
            #[cfg(feature = "ext-content-type")]
            Self::ContentType(command) => command.payload_size(),
            #[cfg(feature = "ext-commit-timing")]
            Self::CommitTiming(command) => command.payload_size(),
            #[cfg(feature = "ext-alpha-modifier")]
            Self::AlphaModifier(command) => command.payload_size(),
            #[cfg(feature = "wlr-screencopy")]
            Self::WlrScreencopy(command) => command.payload_size(),
            #[cfg(feature = "wlr-virtual-pointer")]
            Self::WlrVirtualPointer(command) => command.payload_size(),
            #[cfg(feature = "wlr-data-control")]
            Self::WlrDataControl(command) => command.payload_size(),
            #[cfg(feature = "wlr-layer-shell")]
            Self::WlrLayerShell(command) => command.payload_size(),
            #[cfg(feature = "ext-tablet")]
            Self::Tablet(command) => command.payload_size(),
            #[cfg(feature = "ext-xdg-shell")]
            Self::XdgShell(command) => command.payload_size(),
            #[cfg(feature = "ext-dmabuf")]
            Self::Dmabuf(command) => command.payload_size(),
            #[cfg(feature = "ext-presentation-time")]
            Self::PresentationTime(command) => command.payload_size(),
            #[cfg(feature = "ext-viewporter")]
            Self::Viewporter(command) => command.payload_size(),
        }
    }
    async fn write(
        self,
        writer: &mut FdPayloadWriter<'_>,
        state: &Arc<Mutex<ClientState>>,
    ) -> Result<(), FdWriterError> {
        match self {
            Self::Core(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-text-input")]
            Self::XxTextInput(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-input-method")]
            Self::XxInputMethod(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-fractional-scale")]
            Self::XxFractionalScale(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-zones")]
            Self::XxZones(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-session-management")]
            Self::XxSessionManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-keyboard-filter")]
            Self::XxKeyboardFilter(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-image-capture-color-management")]
            Self::XxImageCaptureColorManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-hotkey")]
            Self::XxHotkey(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xx-cutouts")]
            Self::XxCutouts(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-output-power-management")]
            Self::WlrOutputPowerManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-output-management")]
            Self::WlrOutputManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-input-inhibitor")]
            Self::WlrInputInhibitor(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-gamma-control")]
            Self::WlrGammaControl(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-foreign-toplevel-management")]
            Self::WlrForeignToplevelManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-export-dmabuf")]
            Self::WlrExportDmabuf(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xwayland-keyboard-grab")]
            Self::XwaylandKeyboardGrab(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-output")]
            Self::XdgOutput(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-foreign")]
            Self::XdgForeign(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-decoration")]
            Self::XdgDecoration(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-text-input")]
            Self::TextInput(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-relative-pointer")]
            Self::RelativePointer(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-primary-selection")]
            Self::PrimarySelection(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-pointer-gestures")]
            Self::PointerGestures(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-pointer-constraints")]
            Self::PointerConstraints(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-linux-explicit-synchronization")]
            Self::LinuxExplicitSynchronization(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-keyboard-shortcuts-inhibit")]
            Self::KeyboardShortcutsInhibit(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-input-timestamps")]
            Self::InputTimestamps(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-input-method")]
            Self::InputMethod(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-idle-inhibit")]
            Self::IdleInhibit(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-fullscreen-shell")]
            Self::FullscreenShell(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xwayland-shell")]
            Self::XwaylandShell(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-toplevel-tag")]
            Self::XdgToplevelTag(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-toplevel-icon")]
            Self::XdgToplevelIcon(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-toplevel-drag")]
            Self::XdgToplevelDrag(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-system-bell")]
            Self::XdgSystemBell(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-session-management")]
            Self::XdgSessionManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-dialog")]
            Self::XdgDialog(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-activation")]
            Self::XdgActivation(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-tearing-control")]
            Self::TearingControl(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-single-pixel-buffer")]
            Self::SinglePixelBuffer(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-security-context")]
            Self::SecurityContext(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-pointer-warp")]
            Self::PointerWarp(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-linux-drm-syncobj")]
            Self::LinuxDrmSyncobj(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-fractional-scale")]
            Self::FractionalScale(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-fifo")]
            Self::Fifo(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-workspace")]
            Self::Workspace(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-transient-seat")]
            Self::TransientSeat(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-session-lock")]
            Self::SessionLock(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-image-copy-capture")]
            Self::ImageCopyCapture(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-image-capture-source")]
            Self::ImageCaptureSource(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-idle-notify")]
            Self::IdleNotify(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-foreign-toplevel-list")]
            Self::ForeignToplevelList(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-color-representation")]
            Self::ColorRepresentation(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-color-management")]
            Self::ColorManagement(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-data-control")]
            Self::DataControl(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-background-effect")]
            Self::BackgroundEffect(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-drm-lease")]
            Self::DrmLease(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-cursor-shape")]
            Self::CursorShape(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-content-type")]
            Self::ContentType(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-commit-timing")]
            Self::CommitTiming(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-alpha-modifier")]
            Self::AlphaModifier(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-screencopy")]
            Self::WlrScreencopy(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-virtual-pointer")]
            Self::WlrVirtualPointer(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-data-control")]
            Self::WlrDataControl(command) => command.write(writer, state).await,
            #[cfg(feature = "wlr-layer-shell")]
            Self::WlrLayerShell(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-tablet")]
            Self::Tablet(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-xdg-shell")]
            Self::XdgShell(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-dmabuf")]
            Self::Dmabuf(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-presentation-time")]
            Self::PresentationTime(command) => command.write(writer, state).await,
            #[cfg(feature = "ext-viewporter")]
            Self::Viewporter(command) => command.write(writer, state).await,
        }
    }
}
