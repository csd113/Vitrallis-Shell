//! Anvil's GBM path reduced to a fixed panel. The display engine owns KMS,
//! while the Mali render node handles EGL and client DMA-BUF imports.
use crate::{
    Result, SIZE, Session,
    battery::{self, Warning},
    input,
};
use font8x8::{BASIC_FONTS, UnicodeFonts};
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
            Bind, Color32F, Frame, ImportDma, ImportMem, Offscreen, Renderer,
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
use std::time::Duration;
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
    warning: Option<Warning>,
    checked: Option<Instant>,
    banner: Option<(GlesTexture, Instant)>,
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
            warning: None,
            checked: None,
            banner: None,
        })
    }

    // Poll the small boot-scoped status file at most once a second, even
    // when the foreground app is rendering continuously. Never steal focus.
    pub fn update_warning(&mut self, awake: bool) -> bool {
        if !awake
            || self
                .checked
                .is_some_and(|t| t.elapsed() < Duration::from_secs(1))
        {
            return false;
        }
        self.checked = Some(Instant::now());
        let warning = battery::read().and_then(|state| state.warning);
        if warning != self.warning {
            self.banner = None;
            if let Some(level) = warning {
                match upload(&mut self.renderer, level) {
                    Ok(texture) => self.banner = Some((texture, Instant::now())),
                    Err(error) => {
                        eprintln!("event=battery_banner_failed reason={error}");
                        return true;
                    }
                }
            }
            self.warning = warning;
            return true;
        }
        if self
            .banner
            .as_ref()
            .is_some_and(|(_, shown)| shown.elapsed() >= Duration::from_secs(12))
        {
            self.banner = None;
            return true;
        }
        false
    }

    pub fn draw(&mut self, surface: &WlSurface) -> Result<()> {
        let renderer = &mut self.renderer;
        let banner = self.banner.as_ref().map(|(texture, _)| texture);
        match &mut self.target {
            Target::Headless(texture) => {
                let mut target = renderer.bind(texture)?;
                paint(renderer, &mut target, surface, banner, None)?.wait()?;
            }
            Target::Panel { buffers, .. } => {
                let (mut buffer, _) = buffers.next_buffer()?;
                let mut target = renderer.bind(&mut buffer)?;
                let fence = paint(renderer, &mut target, surface, banner, None)?;
                buffers.queue_buffer(Some(fence), None, ())?;
                self.pending = true;
            }
        }
        Ok(())
    }

    // Read back the native GPU result over an actual fullscreen Wayland
    // surface. This check never binds the physical panel or simulates power.
    pub fn check_banners(&mut self, surface: &WlSurface) -> Result<()> {
        let Target::Headless(texture) = &mut self.target else {
            return Err("overlay check requires headless output".into());
        };
        let renderer = &mut self.renderer;
        let mut capture = |level: Option<Warning>| -> Result<Vec<u8>> {
            let banner = level.map(|w| upload(renderer, w)).transpose()?;
            let mut target = renderer.bind(&mut *texture)?;
            let mut pixels = Vec::new();
            paint(
                renderer,
                &mut target,
                surface,
                banner.as_ref(),
                Some(&mut pixels),
            )?
            .wait()?;
            Ok(pixels)
        };
        let original = capture(None)?;
        for level in [Warning::Low, Warning::Critical] {
            let pixels = capture(Some(level))?;
            let expected = banner_pixels(level);
            // Smithay maps output row zero to GL row zero for normal outputs.
            let (top, rest) = pixels.split_at(expected.len());
            // Mali GLES2 linear sampling rounds some glyph edges. Bound
            // every channel independently and require an exact background.
            let error = top
                .iter()
                .zip(&expected)
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .ok_or("empty banner")?;
            if error > 3 || rest != &original[expected.len()..] {
                return Err(
                    format!("{level:?} overlay mismatch, max channel error {error}").into(),
                );
            }
            eprintln!("event=battery_overlay_verified level={level:?} max_channel_error={error}");
        }
        if capture(None)? != original {
            return Err("foreground did not recover after overlay".into());
        }
        Ok(())
    }
}

const WIDTH: usize = SIZE.0 as usize;
const HEIGHT: usize = 28;

fn banner_pixels(level: Warning) -> Vec<u8> {
    let (text, background, ink) = match level {
        Warning::Low => (
            "Low battery - plug in now",
            [255, 205, 75, 255],
            [32, 23, 0, 255],
        ),
        Warning::Critical => ("Critical battery - plug in", [164, 20, 35, 255], [255; 4]),
    };
    let mut pixels = background.repeat(WIDTH * HEIGHT);
    let left = (WIDTH - text.len() * 16) / 2;
    for (index, c) in text.chars().enumerate() {
        if let Some(rows) = BASIC_FONTS.get(c) {
            for (y, row) in rows.iter().enumerate() {
                for x in 0..8 {
                    if row & (1 << x) != 0 {
                        for dy in 0..2 {
                            let offset = ((6 + y * 2 + dy) * WIDTH + left + index * 16 + x * 2) * 4;
                            pixels[offset..offset + 4].copy_from_slice(&ink);
                            pixels[offset + 4..offset + 8].copy_from_slice(&ink);
                        }
                    }
                }
            }
        }
    }
    pixels
}

fn upload(renderer: &mut GlesRenderer, level: Warning) -> Result<GlesTexture> {
    Ok(renderer.import_memory(
        &banner_pixels(level),
        Fourcc::Abgr8888,
        (SIZE.0, HEIGHT as i32).into(),
        false,
    )?)
}

fn paint(
    renderer: &mut GlesRenderer,
    target: &mut GlesTarget<'_>,
    surface: &WlSurface,
    banner: Option<&GlesTexture>,
    capture: Option<&mut Vec<u8>>,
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
    if let Some(texture) = banner {
        frame.render_texture_at(
            texture,
            (0, 0).into(),
            1,
            1.0,
            Transform::Normal,
            &[Rectangle::from_size((SIZE.0, HEIGHT as i32).into())],
            &[],
            1.0,
        )?;
    }
    if let Some(pixels) = capture {
        // The Mali GLES2 driver lacks the pixel pack buffers used by ExportMem.
        pixels.resize(WIDTH * SIZE.1 as usize * 4, 0);
        // SAFETY: The headless frame is current. RGBA8 rows are multiples of
        // eight bytes, tightly packed, and the full output is allocated above.
        let error = frame.with_context(|gl| unsafe {
            gl.ReadPixels(
                0,
                0,
                SIZE.0,
                SIZE.1,
                ffi::RGBA,
                ffi::UNSIGNED_BYTE,
                pixels.as_mut_ptr().cast(),
            );
            gl.GetError()
        })?;
        if error != ffi::NO_ERROR {
            return Err(format!("overlay readback failed with GL error {error:#x}").into());
        }
    }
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
