//! Anvil's GBM path reduced to a fixed panel. The display engine owns KMS,
//! while the Mali render node handles EGL and client DMA-BUF imports.
use crate::{Result, SIZE, Session, input};
use smithay::{
    backend::{
        allocator::{
            Fourcc,
            dmabuf::Dmabuf,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{DrmDevice, DrmDeviceFd, DrmEvent, GbmBufferedSurface},
        egl::{EGLContext, EGLDisplay},
        renderer::{
            Bind, Color32F, Frame, ImportDma, Offscreen, Renderer,
            element::{
                Kind,
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            },
            gles::{GlesRenderer, GlesTarget, GlesTexture, ffi},
            sync::SyncPoint,
            utils::draw_render_elements,
        },
        session::{Session as _, libseat::LibSeatSession},
    },
    reexports::{
        calloop::LoopHandle,
        drm::control::{Device, connector},
        rustix::fs::OFlags,
        wayland_server::{DisplayHandle, protocol::wl_surface::WlSurface},
    },
    utils::{DeviceFd, Rectangle, Transform},
    wayland::dmabuf::{DmabufFeedbackBuilder, DmabufState},
};
use std::{ffi::CStr, fs::File, os::unix::fs::MetadataExt, path::Path, time::Instant};

type Panel = GbmBufferedSurface<GbmAllocator<DrmDeviceFd>, ()>;

enum Target {
    Headless(GlesTexture),
    Panel {
        buffers: Box<Panel>,
        _device: DrmDevice,
    },
}

pub struct Screen {
    pub renderer: GlesRenderer,
    pub refresh: i32,
    pub pending: bool,
    pub ready: bool,
    target: Target,
}

pub fn open_render_node(startup: Instant) -> std::io::Result<(GbmDevice<File>, u128, u128)> {
    let file = File::options()
        .read(true)
        .write(true)
        .open("/dev/dri/renderD128")?;
    let opened = startup.elapsed().as_millis();
    let gbm = GbmDevice::new(file)?;
    Ok((gbm, opened, startup.elapsed().as_millis()))
}

impl Screen {
    pub fn new(
        native: bool,
        events: &LoopHandle<'_, Session>,
        dh: &DisplayHandle,
        dma: &mut DmabufState,
        gbm: GbmDevice<File>,
        mut mark: impl FnMut(&str) -> std::fmt::Result,
    ) -> Result<Self> {
        let device = gbm.metadata()?.rdev();
        // SAFETY: EGL owns this GBM handle and its fd for the display lifetime.
        let display = unsafe { EGLDisplay::new(gbm)? };
        mark("egl_display")?;
        let context = EGLContext::new(&display)?;
        mark("egl_context")?;
        // SAFETY: this new GLES2 context belongs exclusively to the event thread.
        let mut renderer = unsafe { GlesRenderer::new(context)? };
        mark("gles")?;
        renderer.with_context(|gl| {
            for name in [ffi::RENDERER, ffi::VERSION] {
                // SAFETY: the context is current. GL owns each static C string.
                let value = unsafe { gl.GetString(name) };
                if !value.is_null() {
                    // SAFETY: non-null GetString result, copied with a current context.
                    eprintln!(
                        "{}",
                        unsafe { CStr::from_ptr(value.cast()) }.to_string_lossy()
                    );
                }
            }
        })?;
        let feedback = DmabufFeedbackBuilder::new(device, renderer.dmabuf_formats()).build()?;
        dma.create_global_with_default_feedback::<Session>(dh, &feedback);
        let (target, refresh) = if native {
            let seat = input::open(events)?;
            mark("seat")?;
            panel(seat, events, &renderer)?
        } else {
            (
                Target::Headless(renderer.create_buffer(Fourcc::Abgr8888, SIZE.into())?),
                60_000,
            )
        };
        Ok(Self {
            renderer,
            target,
            refresh,
            pending: false,
            ready: !native,
        })
    }

    pub fn draw(&mut self, surface: &WlSurface) -> Result<()> {
        let renderer = &mut self.renderer;
        match &mut self.target {
            Target::Headless(texture) => {
                let mut target = renderer.bind(texture)?;
                paint(renderer, &mut target, surface)?.wait()?;
            }
            Target::Panel { buffers, .. } => {
                let (mut buffer, _) = buffers.next_buffer()?;
                let mut target = renderer.bind(&mut buffer)?;
                let fence = paint(renderer, &mut target, surface)?;
                buffers.queue_buffer(Some(fence), None, ())?;
                self.pending = true;
            }
        }
        Ok(())
    }
}

fn paint(
    renderer: &mut GlesRenderer,
    target: &mut GlesTarget<'_>,
    surface: &WlSurface,
) -> Result<SyncPoint> {
    let elements: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
        render_elements_from_surface_tree(renderer, surface, (0, 0), 1.0, 1.0, Kind::Unspecified);
    if elements.is_empty() {
        return Err("could not import SDL surface".into());
    }
    let damage = [Rectangle::from_size(SIZE.into())];
    let mut frame = renderer.render(target, SIZE.into(), Transform::Normal)?;
    frame.clear(Color32F::BLACK, &damage)?;
    draw_render_elements(&mut frame, 1.0, &elements, &damage)?;
    Ok(frame.finish()?)
}

fn panel(
    mut seat: LibSeatSession,
    events: &LoopHandle<'_, Session>,
    renderer: &GlesRenderer,
) -> Result<(Target, i32)> {
    let fd = seat.open(
        Path::new("/dev/dri/card0"),
        OFlags::RDWR | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY,
    )?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    let (mut drm, notifier) = DrmDevice::new(fd.clone(), false)?;
    let resources = drm.resource_handles()?;
    for &id in resources.connectors() {
        let info = drm.get_connector(id, true)?;
        if info.state() != connector::State::Connected {
            continue;
        }
        let Some(&mode) = info.modes().iter().find(|m| m.size() == (480, 272)) else {
            continue;
        };
        let crtc = info
            .encoders()
            .iter()
            .filter_map(|&id| drm.get_encoder(id).ok())
            .flat_map(|e| resources.filter_crtcs(e.possible_crtcs()))
            .next()
            .ok_or("no CRTC for PocketCHIP panel")?;
        let surface = drm.create_surface(crtc, mode, &[id])?;
        let allocator = GbmAllocator::new(
            GbmDevice::new(fd)?,
            GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT,
        );
        let formats =
            Bind::<Dmabuf>::supported_formats(renderer).ok_or("no DMA-BUF render formats")?;
        let buffers = Panel::new(
            surface,
            allocator,
            &[Fourcc::Xrgb8888, Fourcc::Argb8888],
            formats,
        )?;
        events.insert_source(notifier, move |event, _, state| match event {
            DrmEvent::VBlank(which) if which == crtc => {
                if let Target::Panel { buffers, .. } = &mut state.screen.target {
                    match buffers.frame_submitted() {
                        Ok(Some(())) if !state.screen.ready => {
                            state.screen.ready = true;
                            eprintln!("event=first_page_flip crtc={crtc:?} mode={mode:?}");
                        }
                        Ok(_) => {}
                        Err(error) => state.failure = Some(error.to_string()),
                    }
                    state.screen.pending = false;
                }
            }
            DrmEvent::VBlank(_) => {}
            DrmEvent::Error(error) => state.failure = Some(error.to_string()),
        })?;
        let refresh = i32::try_from(mode.vrefresh())?.saturating_mul(1000);
        return Ok((
            Target::Panel {
                buffers: Box::new(buffers),
                _device: drm,
            },
            refresh,
        ));
    }
    Err("card0 has no connected 480x272 output".into())
}
