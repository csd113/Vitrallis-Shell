use crate::{Result, SIZE, display::Screen};
use smithay::{
    backend::{
        allocator::dmabuf::Dmabuf,
        renderer::{
            ImportDma,
            utils::{on_commit_buffer_handler, with_renderer_surface_state},
        },
    },
    delegate_compositor, delegate_data_device, delegate_dmabuf, delegate_output, delegate_seat,
    delegate_shm, delegate_xdg_activation, delegate_xdg_shell,
    input::{
        Seat, SeatHandler, SeatState, keyboard::KeyboardHandle, pointer::CursorImageStatus,
        touch::TouchHandle,
    },
    output::Output,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel::State,
        wayland_server::{
            Client, Resource,
            backend::ClientData,
            protocol::{wl_buffer::WlBuffer, wl_seat::WlSeat, wl_surface::WlSurface},
        },
    },
    utils::{SERIAL_COUNTER, Serial},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes,
            with_states,
        },
        dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier},
        output::OutputHandler,
        selection::{
            SelectionHandler,
            data_device::{
                ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
            },
        },
        shell::xdg::{
            PopupSurface, PositionerState, SurfaceCachedState, ToplevelSurface, XdgShellHandler,
            XdgShellState,
        },
        shm::{ShmHandler, ShmState},
        xdg_activation::{
            XdgActivationHandler, XdgActivationState, XdgActivationToken, XdgActivationTokenData,
        },
    },
};
use std::{os::fd::OwnedFd, time::Duration};

#[derive(Default)]
pub struct ClientState {
    pub shell: bool,
    pub group: Option<u32>,
    pub compositor: CompositorClientState,
}
impl ClientData for ClientState {}

pub struct Session {
    pub compositor: CompositorState,
    pub xdg: XdgShellState,
    pub activation: XdgActivationState,
    pub shm: ShmState,
    pub dma: DmabufState,
    pub data: DataDeviceState,
    pub seats: SeatState<Self>,
    pub keyboard: KeyboardHandle<Self>,
    pub touch: TouchHandle<Self>,
    pub output: Output,
    pub screen: Screen,
    pub idle: crate::input::Idle,
    pub shell_pid: u32,
    pub mapped: Vec<ToplevelSurface>,
    pub home: Option<WlSurface>,
    pub active: Option<WlSurface>,
    pub dirty: bool,
    pub failure: Option<String>,
}

impl Session {
    pub fn application(&mut self, group: u32, activate: bool) -> bool {
        let Some(window) = self.mapped.iter().rev().find(|window| {
            window.wl_surface().client().is_some_and(|client| {
                client
                    .get_data::<ClientState>()
                    .is_some_and(|data| !data.shell && data.group == Some(group))
            })
        }) else {
            return false;
        };
        if activate {
            let surface = window.wl_surface().clone();
            if self.active != self.home && self.active.as_ref() != Some(&surface) {
                return false;
            }
            self.focus(Some(surface));
        }
        true
    }

    pub fn focus(&mut self, next: Option<WlSurface>) {
        if self.active == next {
            return;
        }
        self.touch.clone().cancel(self);
        self.active = next;
        for window in &self.mapped {
            let selected = Some(window.wl_surface()) == self.active.as_ref();
            window.with_pending_state(|state| {
                if selected {
                    state.states.set(State::Activated);
                } else {
                    state.states.unset(State::Activated);
                }
            });
            window.send_pending_configure();
        }
        self.keyboard
            .clone()
            .set_focus(self, self.active.clone(), SERIAL_COUNTER.next_serial());
        self.dirty = true;
        eprintln!("focus={:?}", self.active.as_ref().map(Resource::id));
    }

    fn unmap(&mut self, surface: &WlSurface) {
        self.mapped.retain(|w| w.wl_surface() != surface);
        if self.home.as_ref() == Some(surface) {
            self.home = None;
        }
        if self.active.as_ref() == Some(surface) {
            self.focus(self.home.clone());
        }
    }

    pub fn present(&mut self, elapsed: Duration) -> Result<()> {
        if self.screen.pending {
            return Ok(());
        }
        if self.dirty
            && let Some(surface) = &self.active
        {
            self.screen.draw(surface)?;
        }
        self.dirty = false;
        // A hidden SDL app can block in swap before processing a resume
        // request. Release outstanding callbacks without painting hidden clients.
        let time = u32::try_from(elapsed.as_millis() & u128::from(u32::MAX)).unwrap_or_default();
        for window in &self.mapped {
            with_states(window.wl_surface(), |states| {
                for callback in states
                    .cached_state
                    .get::<SurfaceAttributes>()
                    .current()
                    .frame_callbacks
                    .drain(..)
                {
                    callback.done(time);
                }
            });
        }
        Ok(())
    }
}

impl CompositorHandler for Session {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        // The only insert_client call always supplies ClientState.
        &client
            .get_data::<ClientState>()
            .expect("session-owned client")
            .compositor
    }
    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);
        let Some(window) = self
            .xdg
            .toplevel_surfaces()
            .iter()
            .find(|w| w.wl_surface() == surface)
            .cloned()
        else {
            return;
        };
        if !window.is_initial_configure_sent() {
            // SDL creates the diagnostic GL drawable before showing its fixed
            // window. Resizing it here breaks first-frame pixel readback.
            let (size, maximum) = with_states(surface, |states| {
                let mut cache = states.cached_state.get::<SurfaceCachedState>();
                let bounds = cache.current();
                (bounds.min_size, bounds.max_size)
            });
            if size == maximum
                && size.w > 0
                && size.h > 0
                && size.w <= SIZE.0
                && size.h <= SIZE.1
                && size != SIZE.into()
            {
                window.with_pending_state(|state| {
                    state.size = Some(size);
                    state.states.unset(State::Fullscreen);
                });
            }
            window.send_configure();
        }
        if !with_renderer_surface_state(surface, |s| s.buffer().is_some()).unwrap_or(false) {
            self.unmap(surface);
            return;
        }
        if !self.mapped.contains(&window) {
            self.output.enter(surface);
            self.mapped.push(window);
            if surface
                .client()
                .is_some_and(|c| c.get_data::<ClientState>().is_some_and(|d| d.shell))
            {
                self.home = Some(surface.clone());
            }
            self.focus(Some(surface.clone()));
        }
        self.dirty |= self.active.as_ref() == Some(surface);
    }
}

impl XdgShellHandler for Session {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg
    }
    fn new_toplevel(&mut self, window: ToplevelSurface) {
        window.with_pending_state(|state| {
            state.size = Some(SIZE.into());
            state.states.set(State::Fullscreen);
        });
    }
    fn toplevel_destroyed(&mut self, window: ToplevelSurface) {
        self.unmap(window.wl_surface());
    }
    fn new_popup(&mut self, popup: PopupSurface, _: PositionerState) {
        popup.send_popup_done();
    }
    fn grab(&mut self, _: PopupSurface, _: WlSeat, _: Serial) {}
    fn reposition_request(&mut self, _: PopupSurface, _: PositionerState, _: u32) {}
}

// SDL_RaiseWindow on a running app follows the shell's native focus IPC.
impl XdgActivationHandler for Session {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.activation
    }
    fn request_activation(
        &mut self,
        token: XdgActivationToken,
        data: XdgActivationTokenData,
        surface: WlSurface,
    ) {
        if self.activation.remove_token(&token)
            && data.timestamp.elapsed() < Duration::from_secs(2)
            && surface
                .client()
                .is_some_and(|c| Some(c.id()) == data.client_id)
            && self.mapped.iter().any(|w| w.wl_surface() == &surface)
        {
            self.focus(Some(surface));
        }
    }
}

impl DmabufHandler for Session {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dma
    }
    fn dmabuf_imported(&mut self, _: &DmabufGlobal, buffer: Dmabuf, notifier: ImportNotifier) {
        if self.screen.renderer.import_dmabuf(&buffer, None).is_ok() {
            if let Err(error) = notifier.successful::<Self>() {
                eprintln!("DMA-BUF client disconnected: {error}");
            }
        } else {
            notifier.failed();
        }
    }
}
impl BufferHandler for Session {
    fn buffer_destroyed(&mut self, _: &WlBuffer) {}
}
impl ShmHandler for Session {
    fn shm_state(&self) -> &ShmState {
        &self.shm
    }
}
impl SeatHandler for Session {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;
    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seats
    }
    fn cursor_image(&mut self, _: &Seat<Self>, _: CursorImageStatus) {}
}
impl OutputHandler for Session {}
impl SelectionHandler for Session {
    type SelectionUserData = ();
}
impl DataDeviceHandler for Session {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data
    }
}
impl ClientDndGrabHandler for Session {}
impl ServerDndGrabHandler for Session {
    fn send(&mut self, _: String, _: OwnedFd, _: Seat<Self>) {}
}
delegate_compositor!(Session);
delegate_shm!(Session);
delegate_seat!(Session);
delegate_output!(Session);
delegate_xdg_shell!(Session);
delegate_xdg_activation!(Session);
delegate_dmabuf!(Session);
delegate_data_device!(Session);
