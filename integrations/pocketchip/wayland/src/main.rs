//! One PocketCHIP panel and one foreground SDL client. Based on Smithay's
//! Anvil udev backend and minimal example (see LICENSE-Smithay).
#[path = "../../../../src/platform/linux_handheld/battery/state.rs"]
mod battery;
mod display;
mod input;
mod protocol;

use std::{
    env,
    fmt::Write as _,
    fs, io,
    os::{fd::AsFd, unix::fs::MetadataExt},
    path::PathBuf,
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    input::{SeatState, keyboard::XkbConfig},
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{EventLoop, Interest, Mode as PollMode, PostAction, generic::Generic},
        rustix::process::getuid,
        wayland_server::Display,
    },
    wayland::{
        compositor::CompositorState, dmabuf::DmabufState, selection::data_device::DataDeviceState,
        shell::xdg::XdgShellState, shm::ShmState, socket::ListeningSocketSource,
        xdg_activation::XdgActivationState,
    },
};

use protocol::{ClientState, Session};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SIZE: (i32, i32) = (480, 272);

fn main() -> Result<()> {
    let startup = Instant::now();
    let (native, check_banners) = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [mode] if mode == "--version" => {
            let version = include_str!("../../../../Cargo.toml")
                .split_once("[workspace.package]")
                .and_then(|(_, package)| {
                    package
                        .lines()
                        .take_while(|line| !line.starts_with('['))
                        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
                })
                .ok_or("missing shell workspace version")?;
            println!("vitrallis-wayland {version}");
            return Ok(());
        }
        [mode] if mode == "--drm" => (true, false),
        [mode] if mode == "--headless" => (false, false),
        [mode, check] if mode == "--headless" && check == "--check-battery-overlay" => {
            (false, true)
        }
        _ => {
            return Err(
                "usage: vitrallis-wayland --headless [--check-battery-overlay] | --drm".into(),
            );
        }
    };
    let runtime = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or("missing XDG_RUNTIME_DIR")?);
    let meta = fs::symlink_metadata(&runtime)?;
    if !runtime.is_absolute()
        || !meta.is_dir()
        || meta.uid() != getuid().as_raw()
        || meta.mode() & 0o077 != 0
        || getuid().is_root()
    {
        return Err("use a private runtime directory as an unprivileged user".into());
    }
    // GBM loads the Mesa driver from NAND. Overlap that independent work
    // with Wayland and XKB setup, keeping EGL on the event thread.
    let render = std::thread::Builder::new().spawn(move || display::open_render_node(startup))?;
    let mut events = EventLoop::<Session>::try_new()?;
    let handle = events.handle();
    let mut server = Display::<Session>::new()?;
    let dh = server.handle();
    let listener = ListeningSocketSource::new_auto()?;
    let socket = listener.socket_name().to_owned();
    let mut clients = dh.clone();
    handle.insert_source(listener, move |stream, _, state| {
        let Ok(peer) = smithay::reexports::rustix::net::sockopt::socket_peercred(&stream) else {
            return;
        };
        let group = fs::read_to_string(format!("/proc/{}/stat", peer.pid.as_raw_pid()))
            .ok()
            .and_then(|stat| {
                stat.rsplit_once(')')?
                    .1
                    .split_whitespace()
                    .nth(2)?
                    .parse()
                    .ok()
            });
        let client = ClientState {
            group,
            shell: u32::try_from(peer.pid.as_raw_pid()) == Ok(state.shell_pid),
            ..Default::default()
        };
        if let Err(error) = clients.insert_client(stream, Arc::new(client)) {
            eprintln!("Wayland client rejected: {error}");
        }
    })?;
    // Dispatch after all ready sources, before drawing and flushing.
    let poll = server.as_fd().try_clone_to_owned()?;
    handle.insert_source(
        Generic::new(poll, Interest::READ, PollMode::Level),
        |_, _, _| Ok(PostAction::Continue),
    )?;

    // Use the private logind runtime directory; clients identify their own
    // process group through SO_PEERCRED when opening the Wayland connection.
    let endpoint = runtime.join(format!("vitrallis-focus-{}", std::process::id()));
    let control = std::os::unix::net::UnixDatagram::bind(&endpoint)?;
    control.set_nonblocking(true)?;
    handle.insert_source(
        Generic::new(control, Interest::READ, PollMode::Level),
        |_, socket, state| {
            let mut request = [0; 6];
            if let Ok((5, peer)) = socket.recv_from(&mut request) {
                let [action, a, b, c, d, _] = request;
                let found =
                    action <= 1 && state.application(u32::from_le_bytes([a, b, c, d]), action == 1);
                let _ = socket.send_to_addr(&[u8::from(found)], &peer);
            }
            Ok(PostAction::Continue)
        },
    )?;
    let idle = input::Idle::new(native)?;
    let mut seats = SeatState::new();
    let mut seat = seats.new_wl_seat(&dh, "seat0");
    // Accumulate monotonic offsets in memory. The supervisor opens the
    // session log for each chunk, so emit one record after spawning the shell.
    let mut phases = String::with_capacity(256);
    let mut mark = |phase: &str| write!(phases, " {phase}_ms={}", startup.elapsed().as_millis());
    mark("xkb_start")?;
    let keyboard = seat.add_keyboard(
        XkbConfig {
            layout: "pocketchip",
            ..Default::default()
        },
        400,
        25,
    )?;
    mark("xkb_ready")?;
    let touch = seat.add_touch();
    let mut dma = DmabufState::new();
    let (gbm, opened, loaded) = render.join().map_err(|_| "GBM worker failed")??;
    mark("gbm_join")?;
    let screen = display::Screen::new(native, &handle, &dh, &mut dma, gbm, &mut mark)?;
    mark("output_ready")?;
    let output = Output::new(
        "PocketCHIP".into(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Next Thing Co.".into(),
            model: "PocketCHIP".into(),
        },
    );
    let mode = Mode {
        size: SIZE.into(),
        refresh: screen.refresh,
    };
    output.change_current_state(Some(mode), None, None, Some((0, 0).into()));
    output.set_preferred(mode);
    output.create_global::<Session>(&dh);

    let mut launch = Command::new(env::current_exe()?.with_file_name("vitrallis"));
    if native {
        launch.arg("--linux-handheld");
    } else {
        launch.args(["--size", "480x272"]);
        if check_banners {
            launch.arg("--demo");
        }
    }
    let mut shell = launch
        .args(["--renderer", "hardware"])
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env("XDG_SESSION_TYPE", "wayland")
        .env("GDK_BACKEND", "wayland")
        .env("QT_QPA_PLATFORM", "wayland")
        .env("VITRALLIS_FOCUS", &endpoint)
        .env_remove("WAYLAND_SOCKET")
        .env("WAYLAND_DISPLAY", &socket)
        .env("SDL_VIDEODRIVER", "wayland")
        .env("SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR", "0")
        .env("SDL_RENDER_DRIVER", "opengles2")
        .env("VITRALLIS_SESSION", "wayland")
        .spawn()?;
    mark("shell_spawned")?;
    eprintln!("event=compositor_startup render_node_ms={opened} gbm_ms={loaded}{phases}");
    eprintln!("WAYLAND_DISPLAY={} shell={}", socket.display(), shell.id());
    let mut state = Session {
        compositor: CompositorState::new::<Session>(&dh),
        xdg: XdgShellState::new::<Session>(&dh),
        activation: XdgActivationState::new::<Session>(&dh),
        shm: ShmState::new::<Session>(&dh, vec![]),
        data: DataDeviceState::new::<Session>(&dh),
        dma,
        seats,
        keyboard,
        touch,
        screen,
        idle,
        output,
        shell_pid: shell.id(),
        mapped: Vec::new(),
        home: None,
        active: None,
        dirty: false,
        failure: None,
    };
    let start = Instant::now();
    let result = (|| -> Result<()> {
        loop {
            events.dispatch(Duration::from_secs(1), &mut state)?;
            if let Some(error) = state.failure.take() {
                return Err(error.into());
            }
            server.dispatch_clients(&mut state)?;
            if native && state.active.is_some() && state.screen.update_warning(state.idle.awake()) {
                state.dirty = true;
            }
            state.present(start.elapsed())?;
            if check_banners {
                if let Some(surface) = state.active.as_ref() {
                    return state.screen.check_banners(surface);
                }
                if start.elapsed() > Duration::from_secs(45) {
                    return Err("no fullscreen client for overlay check".into());
                }
            }
            server.flush_clients()?;
            if !state.screen.ready && start.elapsed() > Duration::from_secs(20) {
                return Err("no completed KMS page flip within 20 seconds".into());
            }
            state.idle.tick()?;
            if let Some(status) = shell.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(io::Error::other(format!("shell exited with {status}")).into())
                };
            }
        }
    })();
    if shell.try_wait()?.is_none() {
        shell.kill()?;
        shell.wait()?;
    }
    let _ = fs::remove_file(endpoint);
    result
}
