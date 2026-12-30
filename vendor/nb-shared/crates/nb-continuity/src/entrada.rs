//! Control remoto de ratón y teclado con detección del entorno y degradación explicada.
//!
//! | Sistema | Motor preferido | Alternativas |
//! |---|---|---|
//! | Linux Wayland | portal `org.freedesktop.portal.RemoteDesktop` (GNOME, KDE) | `/dev/uinput`, `ydotool` |
//! | Linux X11 | XTest (vía enigo/x11rb) | `/dev/uinput`, `ydotool` |
//! | Windows | `SendInput` (vía enigo) | — |
//! | macOS | `CGEvent` con permiso de Accesibilidad (vía enigo) | — |
//!
//! Algunos escritorios Wayland (por ejemplo COSMIC en Pop!_OS 24.04) aún no publican el portal
//! RemoteDesktop; ahí el diagnóstico lo dice y propone uinput (grupo `input` o regla udev) o
//! el demonio `ydotoold`. Nada se activa sin que la persona lo pida.

use crate::{Boton, Error, Mensaje, Modificador, Result, Tecla};
use serde::Serialize;
use std::sync::{Arc, Mutex, mpsc};

/// Motor de inyección.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motor {
    Portal,
    Uinput,
    Ydotool,
    X11,
    Windows,
    Macos,
}

/// Resultado de examinar el sistema, con avisos como códigos que la interfaz traduce.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostico {
    pub sistema: String,
    pub sesion: String,
    pub escritorio: String,
    pub disponibles: Vec<Motor>,
    pub recomendado: Option<Motor>,
    pub avisos: Vec<String>,
}

/// Evento de entrada ya validado.
#[derive(Clone, Debug, PartialEq)]
pub enum Evento {
    Mover {
        dx: f64,
        dy: f64,
    },
    Desplazar {
        dx: f64,
        dy: f64,
    },
    Boton {
        boton: Boton,
        pulsado: bool,
    },
    Clic {
        boton: Boton,
        veces: u8,
    },
    Tecla {
        tecla: Tecla,
        modificadores: Vec<Modificador>,
    },
    Texto(String),
}

impl Evento {
    /// Convierte un mensaje de entrada en evento; otros mensajes devuelven `None`.
    pub fn desde(m: &Mensaje) -> Option<Self> {
        Some(match m {
            Mensaje::Pointer { dx, dy } => Self::Mover { dx: *dx, dy: *dy },
            Mensaje::Scroll { dx, dy } => Self::Desplazar { dx: *dx, dy: *dy },
            Mensaje::Button { button, pressed } => Self::Boton {
                boton: *button,
                pulsado: *pressed,
            },
            Mensaje::Click { button, count } => Self::Clic {
                boton: *button,
                veces: *count,
            },
            Mensaje::Key { key, modifiers } => Self::Tecla {
                tecla: *key,
                modificadores: modifiers.clone(),
            },
            Mensaje::Text { text } | Mensaje::Dictation { text, .. } => Self::Texto(text.clone()),
            _ => return None,
        })
    }
}

fn entorno(nombre: &str) -> String {
    std::env::var(nombre).unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn uinput_escribible() -> bool {
    std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/uinput")
        .is_ok()
}

#[cfg(target_os = "linux")]
fn en_path(programa: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(programa).is_file()))
}

#[cfg(target_os = "linux")]
fn socket_ydotool() -> bool {
    if let Some(s) = std::env::var_os("YDOTOOL_SOCKET") {
        return std::path::Path::new(&s).exists();
    }
    let runtime = entorno("XDG_RUNTIME_DIR");
    (!runtime.is_empty() && std::path::Path::new(&format!("{runtime}/.ydotool_socket")).exists())
        || std::path::Path::new("/tmp/.ydotool_socket").exists()
}

#[cfg(target_os = "linux")]
async fn portal_disponible() -> bool {
    use ashpd::desktop::remote_desktop::{DeviceType, RemoteDesktop};
    let Ok(Ok(proxy)) =
        tokio::time::timeout(std::time::Duration::from_secs(3), RemoteDesktop::new()).await
    else {
        return false;
    };
    proxy
        .available_device_types()
        .await
        .is_ok_and(|t| t.contains(DeviceType::POINTER) && t.contains(DeviceType::KEYBOARD))
}

/// Examina el sistema y ordena los motores utilizables de mejor a peor.
pub async fn diagnosticar() -> Diagnostico {
    let mut d = Diagnostico {
        sistema: std::env::consts::OS.into(),
        sesion: String::new(),
        escritorio: entorno("XDG_CURRENT_DESKTOP"),
        disponibles: vec![],
        recomendado: None,
        avisos: vec![],
    };
    #[cfg(target_os = "linux")]
    {
        let wayland =
            entorno("XDG_SESSION_TYPE") == "wayland" || !entorno("WAYLAND_DISPLAY").is_empty();
        let x11 = !wayland && !entorno("DISPLAY").is_empty();
        d.sesion = if wayland {
            "wayland".into()
        } else if x11 {
            "x11".into()
        } else {
            entorno("XDG_SESSION_TYPE")
        };
        if wayland {
            if portal_disponible().await {
                d.disponibles.push(Motor::Portal);
            } else {
                d.avisos
                    .push(if d.escritorio.to_ascii_uppercase().contains("COSMIC") {
                        "INPUT_COSMIC_NO_PORTAL".into()
                    } else {
                        "INPUT_PORTAL_MISSING".into()
                    });
            }
        } else if x11 {
            d.disponibles.push(Motor::X11);
        }
        if uinput_escribible() {
            d.disponibles.push(Motor::Uinput);
        } else {
            d.avisos.push("INPUT_UINPUT_PERMISSION".into());
        }
        if en_path("ydotool") {
            if socket_ydotool() {
                d.disponibles.push(Motor::Ydotool);
            } else {
                d.avisos.push("INPUT_YDOTOOL_DAEMON".into());
            }
        }
        if wayland && !d.disponibles.contains(&Motor::Portal) && !entorno("DISPLAY").is_empty() {
            // XWayland existe pero solo alcanza ventanas X11: se informa, no se usa.
            d.avisos.push("INPUT_XWAYLAND_LIMITED".into());
        }
    }
    #[cfg(windows)]
    {
        d.sesion = "windows".into();
        d.disponibles.push(Motor::Windows);
        // Una app sin elevación no puede controlar ventanas elevadas (UIPI).
        d.avisos.push("INPUT_WINDOWS_UIPI".into());
    }
    #[cfg(target_os = "macos")]
    {
        d.sesion = "macos".into();
        d.disponibles.push(Motor::Macos);
        d.avisos.push("INPUT_MACOS_ACCESSIBILITY".into());
    }
    d.recomendado = d.disponibles.first().copied();
    if d.disponibles.is_empty() {
        d.avisos.push("INPUT_NONE".into());
    }
    d
}

/// Estado público del controlador.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoControl {
    pub motor: Option<Motor>,
    pub activo: bool,
    pub error: Option<String>,
    /// Token del portal para no volver a pedir permiso en el próximo arranque.
    #[serde(skip)]
    pub token_portal: Option<String>,
}

enum Orden {
    Evento(Evento),
    Cerrar,
}

/// Hilo propio con su runtime: los motores no tienen que ser `Send` ni bloquear la app.
pub struct Controlador {
    tx: mpsc::Sender<Orden>,
    estado: Arc<Mutex<EstadoControl>>,
}

impl Controlador {
    /// Abre el motor indicado (o el recomendado) en un hilo dedicado.
    ///
    /// `token_portal` reutiliza el permiso guardado del portal para no repetir el diálogo.
    pub fn iniciar(motor: Option<Motor>, token_portal: Option<String>) -> Self {
        let (tx, rx) = mpsc::channel::<Orden>();
        let estado = Arc::new(Mutex::new(EstadoControl::default()));
        let compartido = estado.clone();
        std::thread::Builder::new()
            .name("nb-entrada".into())
            .spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                rt.block_on(async move {
                    let motor = match motor {
                        Some(m) => Some(m),
                        None => diagnosticar().await.recomendado,
                    };
                    let abierto = match motor {
                        Some(m) => Inyector::abrir(m, token_portal).await,
                        None => Err(Error::EntradaNoDisponible),
                    };
                    let mut inyector = match abierto {
                        Ok(i) => {
                            if let Ok(mut e) = compartido.lock() {
                                e.motor = motor;
                                e.activo = true;
                                e.token_portal = i.token();
                            }
                            i
                        }
                        Err(error) => {
                            if let Ok(mut e) = compartido.lock() {
                                e.motor = motor;
                                e.error = Some(error.to_string());
                            }
                            return;
                        }
                    };
                    while let Ok(orden) = rx.recv() {
                        match orden {
                            Orden::Cerrar => break,
                            Orden::Evento(ev) => {
                                if let Err(error) = inyector.aplicar(&ev).await
                                    && let Ok(mut e) = compartido.lock()
                                {
                                    e.error = Some(error.to_string());
                                }
                            }
                        }
                    }
                    if let Ok(mut e) = compartido.lock() {
                        e.activo = false;
                    }
                });
            })
            .ok();
        Self { tx, estado }
    }

    /// Encola un evento; nunca bloquea.
    pub fn enviar(&self, evento: Evento) {
        let _ = self.tx.send(Orden::Evento(evento));
    }

    /// Instantánea del estado.
    pub fn estado(&self) -> EstadoControl {
        self.estado.lock().map(|e| e.clone()).unwrap_or_default()
    }

    /// Token del portal concedido, para guardarlo.
    pub fn token_portal(&self) -> Option<String> {
        self.estado.lock().ok().and_then(|e| e.token_portal.clone())
    }
}

impl Drop for Controlador {
    fn drop(&mut self) {
        let _ = self.tx.send(Orden::Cerrar);
    }
}

#[cfg(target_os = "linux")]
struct Portal {
    proxy: ashpd::desktop::remote_desktop::RemoteDesktop,
    sesion: ashpd::desktop::Session<ashpd::desktop::remote_desktop::RemoteDesktop>,
    token: Option<String>,
}

enum Inyector {
    #[cfg(target_os = "linux")]
    Portal(Box<Portal>),
    #[cfg(target_os = "linux")]
    Uinput(Box<evdev::uinput::VirtualDevice>),
    #[cfg(target_os = "linux")]
    Ydotool,
    Enigo(Box<enigo::Enigo>),
}

impl Inyector {
    async fn abrir(motor: Motor, token: Option<String>) -> Result<Self> {
        match motor {
            #[cfg(target_os = "linux")]
            Motor::Portal => abrir_portal(token).await,
            #[cfg(target_os = "linux")]
            Motor::Uinput => abrir_uinput(),
            #[cfg(target_os = "linux")]
            Motor::Ydotool => Ok(Self::Ydotool),
            #[cfg(target_os = "linux")]
            Motor::X11 => abrir_enigo(),
            #[cfg(windows)]
            Motor::Windows => abrir_enigo(),
            #[cfg(target_os = "macos")]
            Motor::Macos => abrir_enigo(),
            #[allow(unreachable_patterns)]
            _ => {
                let _ = token;
                Err(Error::EntradaNoDisponible)
            }
        }
    }

    fn token(&self) -> Option<String> {
        match self {
            #[cfg(target_os = "linux")]
            Self::Portal(p) => p.token.clone(),
            _ => None,
        }
    }

    async fn aplicar(&mut self, e: &Evento) -> Result<()> {
        match self {
            #[cfg(target_os = "linux")]
            Self::Portal(p) => portal_aplicar(p, e).await,
            #[cfg(target_os = "linux")]
            Self::Uinput(d) => uinput_aplicar(d, e),
            #[cfg(target_os = "linux")]
            Self::Ydotool => ydotool_aplicar(e).await,
            Self::Enigo(en) => enigo_aplicar(en, e),
        }
    }
}

fn abrir_enigo() -> Result<Inyector> {
    let ajustes = enigo::Settings {
        // macOS: abre el diálogo de Accesibilidad si falta el permiso.
        open_prompt_to_get_permissions: true,
        ..enigo::Settings::default()
    };
    enigo::Enigo::new(&ajustes)
        .map(|e| Inyector::Enigo(Box::new(e)))
        .map_err(|_| Error::EntradaPermiso)
}

fn boton_enigo(b: Boton) -> enigo::Button {
    match b {
        Boton::Izquierdo => enigo::Button::Left,
        Boton::Derecho => enigo::Button::Right,
        Boton::Central => enigo::Button::Middle,
    }
}

fn tecla_enigo(t: Tecla) -> enigo::Key {
    use enigo::Key as K;
    match t {
        Tecla::Enter => K::Return,
        Tecla::Retroceso => K::Backspace,
        Tecla::Tab => K::Tab,
        Tecla::Escape => K::Escape,
        Tecla::Izquierda => K::LeftArrow,
        Tecla::Derecha => K::RightArrow,
        Tecla::Arriba => K::UpArrow,
        Tecla::Abajo => K::DownArrow,
        Tecla::Inicio => K::Home,
        Tecla::Fin => K::End,
        Tecla::RePag => K::PageUp,
        Tecla::AvPag => K::PageDown,
        Tecla::Suprimir => K::Delete,
        Tecla::Espacio => K::Space,
        Tecla::Super => K::Meta,
        Tecla::F5 => K::F5,
        Tecla::F11 => K::F11,
        Tecla::ReproducirPausar => K::MediaPlayPause,
        Tecla::Siguiente => K::MediaNextTrack,
        Tecla::Anterior => K::MediaPrevTrack,
        Tecla::SubirVolumen => K::VolumeUp,
        Tecla::BajarVolumen => K::VolumeDown,
        Tecla::Silenciar => K::VolumeMute,
    }
}

fn modificador_enigo(m: Modificador) -> enigo::Key {
    match m {
        Modificador::Ctrl => enigo::Key::Control,
        Modificador::Shift => enigo::Key::Shift,
        Modificador::Alt => enigo::Key::Alt,
        Modificador::Super => enigo::Key::Meta,
    }
}

fn enigo_aplicar(en: &mut enigo::Enigo, e: &Evento) -> Result<()> {
    use enigo::{Axis, Coordinate, Direction, Keyboard, Mouse};
    let r = match e {
        Evento::Mover { dx, dy } => {
            en.move_mouse(dx.round() as i32, dy.round() as i32, Coordinate::Rel)
        }
        Evento::Desplazar { dx, dy } => {
            let v = dy.round() as i32;
            let h = dx.round() as i32;
            let r = if v != 0 {
                en.scroll(v, Axis::Vertical)
            } else {
                Ok(())
            };
            r.and_then(|()| {
                if h != 0 {
                    en.scroll(h, Axis::Horizontal)
                } else {
                    Ok(())
                }
            })
        }
        Evento::Boton { boton, pulsado } => en.button(
            boton_enigo(*boton),
            if *pulsado {
                Direction::Press
            } else {
                Direction::Release
            },
        ),
        Evento::Clic { boton, veces } => {
            let mut r = Ok(());
            for _ in 0..*veces {
                r = r.and_then(|()| en.button(boton_enigo(*boton), Direction::Click));
            }
            r
        }
        Evento::Tecla {
            tecla,
            modificadores,
        } => {
            let mut r = Ok(());
            for m in modificadores {
                r = r.and_then(|()| en.key(modificador_enigo(*m), Direction::Press));
            }
            r = r.and_then(|()| en.key(tecla_enigo(*tecla), Direction::Click));
            for m in modificadores.iter().rev() {
                let _ = en.key(modificador_enigo(*m), Direction::Release);
            }
            r
        }
        Evento::Texto(t) => en.text(t),
    };
    r.map_err(|_| Error::EntradaPermiso)
}

// ---------------------------------------------------------------- Linux: portal RemoteDesktop

#[cfg(target_os = "linux")]
async fn abrir_portal(token: Option<String>) -> Result<Inyector> {
    use ashpd::desktop::{
        PersistMode,
        remote_desktop::{DeviceType, RemoteDesktop, SelectDevicesOptions, StartOptions},
    };
    let proxy = RemoteDesktop::new()
        .await
        .map_err(|_| Error::EntradaNoDisponible)?;
    let sesion = proxy
        .create_session(Default::default())
        .await
        .map_err(|_| Error::EntradaNoDisponible)?;
    let persistente = proxy.version() >= 2;
    let mut opciones =
        SelectDevicesOptions::default().set_devices(DeviceType::KEYBOARD | DeviceType::POINTER);
    if persistente {
        opciones = opciones
            .set_persist_mode(PersistMode::ExplicitlyRevoked)
            .set_restore_token(token.as_deref());
    }
    proxy
        .select_devices(&sesion, opciones)
        .await
        .map_err(|_| Error::EntradaNoDisponible)?;
    // Muestra el diálogo del sistema (salvo que el token siga vigente).
    let elegido = proxy
        .start(&sesion, None, StartOptions::default())
        .await
        .map_err(|_| Error::EntradaPermiso)?
        .response()
        .map_err(|_| Error::EntradaPermiso)?;
    if !elegido.devices().contains(DeviceType::POINTER) {
        return Err(Error::EntradaPermiso);
    }
    let token = elegido.restore_token().map(str::to_owned);
    Ok(Inyector::Portal(Box::new(Portal {
        proxy,
        sesion,
        token,
    })))
}

/// Códigos evdev de los botones (`BTN_LEFT`, `BTN_RIGHT`, `BTN_MIDDLE`).
#[cfg(target_os = "linux")]
fn boton_linux(b: Boton) -> u16 {
    match b {
        Boton::Izquierdo => 0x110,
        Boton::Derecho => 0x111,
        Boton::Central => 0x112,
    }
}

/// Keysyms X11 de las teclas especiales (el portal y XKB los entienden igual).
#[cfg(target_os = "linux")]
pub(crate) fn keysym(t: Tecla) -> i32 {
    match t {
        Tecla::Enter => 0xff0d,
        Tecla::Retroceso => 0xff08,
        Tecla::Tab => 0xff09,
        Tecla::Escape => 0xff1b,
        Tecla::Izquierda => 0xff51,
        Tecla::Arriba => 0xff52,
        Tecla::Derecha => 0xff53,
        Tecla::Abajo => 0xff54,
        Tecla::Inicio => 0xff50,
        Tecla::Fin => 0xff57,
        Tecla::RePag => 0xff55,
        Tecla::AvPag => 0xff56,
        Tecla::Suprimir => 0xffff,
        Tecla::Espacio => 0x20,
        Tecla::Super => 0xffeb,
        Tecla::F5 => 0xffc2,
        Tecla::F11 => 0xffc8,
        Tecla::ReproducirPausar => 0x1008_ff14,
        Tecla::Siguiente => 0x1008_ff17,
        Tecla::Anterior => 0x1008_ff16,
        Tecla::SubirVolumen => 0x1008_ff13,
        Tecla::BajarVolumen => 0x1008_ff11,
        Tecla::Silenciar => 0x1008_ff12,
    }
}

#[cfg(target_os = "linux")]
fn keysym_modificador(m: Modificador) -> i32 {
    match m {
        Modificador::Ctrl => 0xffe3,
        Modificador::Shift => 0xffe1,
        Modificador::Alt => 0xffe9,
        Modificador::Super => 0xffeb,
    }
}

/// Keysym de un carácter Unicode: Latin-1 directo, el resto con el prefijo 0x0100_0000.
#[cfg(target_os = "linux")]
pub(crate) fn keysym_caracter(c: char) -> i32 {
    let u = c as u32;
    let k = match c {
        '\n' => 0xff0d,
        '\t' => 0xff09,
        _ if (0x20..=0x7e).contains(&u) || (0xa0..=0xff).contains(&u) => u,
        _ => 0x0100_0000 + u,
    };
    k as i32
}

#[cfg(target_os = "linux")]
async fn portal_aplicar(p: &Portal, e: &Evento) -> Result<()> {
    use ashpd::desktop::remote_desktop::{Axis, KeyState};
    let f = |r: std::result::Result<(), ashpd::Error>| r.map_err(|_| Error::EntradaNoDisponible);
    let pulsar = |k: i32, s: KeyState| {
        p.proxy
            .notify_keyboard_keysym(&p.sesion, k, s, Default::default())
    };
    match e {
        Evento::Mover { dx, dy } => f(p
            .proxy
            .notify_pointer_motion(&p.sesion, *dx, *dy, Default::default())
            .await),
        Evento::Desplazar { dx, dy } => {
            if dy.round() != 0.0 {
                f(p.proxy
                    .notify_pointer_axis_discrete(
                        &p.sesion,
                        Axis::Vertical,
                        dy.round() as i32,
                        Default::default(),
                    )
                    .await)?;
            }
            if dx.round() != 0.0 {
                f(p.proxy
                    .notify_pointer_axis_discrete(
                        &p.sesion,
                        Axis::Horizontal,
                        dx.round() as i32,
                        Default::default(),
                    )
                    .await)?;
            }
            Ok(())
        }
        Evento::Boton { boton, pulsado } => f(p
            .proxy
            .notify_pointer_button(
                &p.sesion,
                i32::from(boton_linux(*boton)),
                if *pulsado {
                    KeyState::Pressed
                } else {
                    KeyState::Released
                },
                Default::default(),
            )
            .await),
        Evento::Clic { boton, veces } => {
            for _ in 0..*veces {
                for s in [KeyState::Pressed, KeyState::Released] {
                    f(p.proxy
                        .notify_pointer_button(
                            &p.sesion,
                            i32::from(boton_linux(*boton)),
                            s,
                            Default::default(),
                        )
                        .await)?;
                }
            }
            Ok(())
        }
        Evento::Tecla {
            tecla,
            modificadores,
        } => {
            for m in modificadores {
                f(pulsar(keysym_modificador(*m), KeyState::Pressed).await)?;
            }
            f(pulsar(keysym(*tecla), KeyState::Pressed).await)?;
            f(pulsar(keysym(*tecla), KeyState::Released).await)?;
            for m in modificadores.iter().rev() {
                f(pulsar(keysym_modificador(*m), KeyState::Released).await)?;
            }
            Ok(())
        }
        Evento::Texto(t) => {
            for c in t.chars() {
                let k = keysym_caracter(c);
                f(pulsar(k, KeyState::Pressed).await)?;
                f(pulsar(k, KeyState::Released).await)?;
            }
            Ok(())
        }
    }
}

// ---------------------------------------------------------------- Linux: uinput

#[cfg(target_os = "linux")]
fn abrir_uinput() -> Result<Inyector> {
    use evdev::{AttributeSet, KeyCode, RelativeAxisCode, uinput::VirtualDevice};
    let mut teclas = AttributeSet::<KeyCode>::new();
    for code in 1..=248_u16 {
        teclas.insert(KeyCode::new(code));
    }
    for b in [0x110_u16, 0x111, 0x112] {
        teclas.insert(KeyCode::new(b));
    }
    let mut ejes = AttributeSet::<RelativeAxisCode>::new();
    for a in [
        RelativeAxisCode::REL_X,
        RelativeAxisCode::REL_Y,
        RelativeAxisCode::REL_WHEEL,
        RelativeAxisCode::REL_HWHEEL,
    ] {
        ejes.insert(a);
    }
    let dispositivo = VirtualDevice::builder()
        .map_err(|_| Error::EntradaPermiso)?
        .name("NB Hub remote input")
        .with_keys(&teclas)
        .map_err(|_| Error::EntradaPermiso)?
        .with_relative_axes(&ejes)
        .map_err(|_| Error::EntradaPermiso)?
        .build()
        .map_err(|_| Error::EntradaPermiso)?;
    Ok(Inyector::Uinput(Box::new(dispositivo)))
}

/// Códigos evdev (`KEY_*`) de las teclas especiales.
#[cfg(target_os = "linux")]
pub(crate) fn codigo_evdev(t: Tecla) -> u16 {
    match t {
        Tecla::Enter => 28,
        Tecla::Retroceso => 14,
        Tecla::Tab => 15,
        Tecla::Escape => 1,
        Tecla::Izquierda => 105,
        Tecla::Derecha => 106,
        Tecla::Arriba => 103,
        Tecla::Abajo => 108,
        Tecla::Inicio => 102,
        Tecla::Fin => 107,
        Tecla::RePag => 104,
        Tecla::AvPag => 109,
        Tecla::Suprimir => 111,
        Tecla::Espacio => 57,
        Tecla::Super => 125,
        Tecla::F5 => 63,
        Tecla::F11 => 87,
        Tecla::ReproducirPausar => 164,
        Tecla::Siguiente => 163,
        Tecla::Anterior => 165,
        Tecla::SubirVolumen => 115,
        Tecla::BajarVolumen => 114,
        Tecla::Silenciar => 113,
    }
}

#[cfg(target_os = "linux")]
fn codigo_modificador(m: Modificador) -> u16 {
    match m {
        Modificador::Ctrl => 29,
        Modificador::Shift => 42,
        Modificador::Alt => 56,
        Modificador::Super => 125,
    }
}

/// uinput solo emite códigos físicos: el texto se traduce con la distribución US.
/// Devuelve (código, requiere Shift) o `None` para caracteres fuera de ASCII imprimible.
#[cfg(target_os = "linux")]
pub(crate) fn ascii_us(c: char) -> Option<(u16, bool)> {
    const FILA_NUM: &[u8] = b"1234567890";
    const NUM_SHIFT: &[u8] = b"!@#$%^&*()";
    let letras: &[(char, u16)] = &[
        ('q', 16),
        ('w', 17),
        ('e', 18),
        ('r', 19),
        ('t', 20),
        ('y', 21),
        ('u', 22),
        ('i', 23),
        ('o', 24),
        ('p', 25),
        ('a', 30),
        ('s', 31),
        ('d', 32),
        ('f', 33),
        ('g', 34),
        ('h', 35),
        ('j', 36),
        ('k', 37),
        ('l', 38),
        ('z', 44),
        ('x', 45),
        ('c', 46),
        ('v', 47),
        ('b', 48),
        ('n', 49),
        ('m', 50),
    ];
    if let Some((_, k)) = letras.iter().find(|(l, _)| *l == c.to_ascii_lowercase()) {
        return Some((*k, c.is_ascii_uppercase()));
    }
    if let Some(i) = FILA_NUM.iter().position(|b| char::from(*b) == c) {
        return Some((2 + i as u16, false));
    }
    if let Some(i) = NUM_SHIFT.iter().position(|b| char::from(*b) == c) {
        return Some((2 + i as u16, true));
    }
    Some(match c {
        ' ' => (57, false),
        '\n' => (28, false),
        '\t' => (15, false),
        '-' => (12, false),
        '_' => (12, true),
        '=' => (13, false),
        '+' => (13, true),
        '[' => (26, false),
        '{' => (26, true),
        ']' => (27, false),
        '}' => (27, true),
        ';' => (39, false),
        ':' => (39, true),
        '\'' => (40, false),
        '"' => (40, true),
        '`' => (41, false),
        '~' => (41, true),
        '\\' => (43, false),
        '|' => (43, true),
        ',' => (51, false),
        '<' => (51, true),
        '.' => (52, false),
        '>' => (52, true),
        '/' => (53, false),
        '?' => (53, true),
        _ => return None,
    })
}

#[cfg(target_os = "linux")]
fn uinput_aplicar(d: &mut evdev::uinput::VirtualDevice, e: &Evento) -> Result<()> {
    use evdev::{EventType, InputEvent, RelativeAxisCode};
    let tecla = |c: u16, v: i32| InputEvent::new(EventType::KEY.0, c, v);
    let rel = |a: RelativeAxisCode, v: i32| InputEvent::new(EventType::RELATIVE.0, a.0, v);
    let mut ev = vec![];
    match e {
        Evento::Mover { dx, dy } => {
            ev.push(rel(RelativeAxisCode::REL_X, dx.round() as i32));
            ev.push(rel(RelativeAxisCode::REL_Y, dy.round() as i32));
        }
        Evento::Desplazar { dx, dy } => {
            // REL_WHEEL positivo sube; el mensaje usa positivo hacia abajo.
            ev.push(rel(RelativeAxisCode::REL_WHEEL, -(dy.round() as i32)));
            ev.push(rel(RelativeAxisCode::REL_HWHEEL, dx.round() as i32));
        }
        Evento::Boton { boton, pulsado } => {
            ev.push(tecla(boton_linux(*boton), i32::from(*pulsado)))
        }
        Evento::Clic { boton, veces } => {
            for _ in 0..*veces {
                d.emit(&[tecla(boton_linux(*boton), 1)])
                    .map_err(|_| Error::EntradaPermiso)?;
                d.emit(&[tecla(boton_linux(*boton), 0)])
                    .map_err(|_| Error::EntradaPermiso)?;
            }
        }
        Evento::Tecla {
            tecla: t,
            modificadores,
        } => {
            for m in modificadores {
                ev.push(tecla(codigo_modificador(*m), 1));
            }
            ev.push(tecla(codigo_evdev(*t), 1));
            ev.push(tecla(codigo_evdev(*t), 0));
            for m in modificadores.iter().rev() {
                ev.push(tecla(codigo_modificador(*m), 0));
            }
        }
        Evento::Texto(t) => {
            let mut pendientes = vec![];
            for c in t.chars() {
                pendientes.push(ascii_us(c).ok_or(Error::EntradaTexto)?);
            }
            for (k, shift) in pendientes {
                let mut grupo = vec![];
                if shift {
                    grupo.push(tecla(42, 1));
                }
                grupo.push(tecla(k, 1));
                grupo.push(tecla(k, 0));
                if shift {
                    grupo.push(tecla(42, 0));
                }
                d.emit(&grupo).map_err(|_| Error::EntradaPermiso)?;
            }
        }
    }
    if !ev.is_empty() {
        d.emit(&ev).map_err(|_| Error::EntradaPermiso)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- Linux: ydotool

#[cfg(target_os = "linux")]
async fn ydotool(args: &[String]) -> Result<()> {
    let estado = tokio::process::Command::new("ydotool")
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .await
        .map_err(|_| Error::EntradaNoDisponible)?;
    if estado.success() {
        Ok(())
    } else {
        Err(Error::EntradaPermiso)
    }
}

#[cfg(target_os = "linux")]
fn ydotool_boton(b: Boton) -> u8 {
    match b {
        Boton::Izquierdo => 0,
        Boton::Derecho => 1,
        Boton::Central => 2,
    }
}

/// Argumentos de ydotool para un evento (separado para poder probarlo sin ejecutar nada).
#[cfg(target_os = "linux")]
pub(crate) fn ydotool_args(e: &Evento) -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    match e {
        Evento::Mover { dx, dy } => vec![s(&[
            "mousemove",
            "-x",
            &(dx.round() as i32).to_string(),
            "-y",
            &(dy.round() as i32).to_string(),
        ])],
        Evento::Desplazar { dx, dy } => vec![s(&[
            "mousemove",
            "-w",
            "-x",
            &(dx.round() as i32).to_string(),
            "-y",
            &(-(dy.round() as i32)).to_string(),
        ])],
        Evento::Boton { boton, pulsado } => {
            let base = if *pulsado { 0x40 } else { 0x80 };
            vec![s(&[
                "click",
                &format!("0x{:02X}", base | ydotool_boton(*boton)),
            ])]
        }
        Evento::Clic { boton, veces } => vec![s(&[
            "click",
            "-r",
            &veces.to_string(),
            &format!("0x{:02X}", 0xC0 | ydotool_boton(*boton)),
        ])],
        Evento::Tecla {
            tecla,
            modificadores,
        } => {
            let mut a = vec!["key".to_owned()];
            for m in modificadores {
                a.push(format!("{}:1", codigo_modificador(*m)));
            }
            a.push(format!("{}:1", codigo_evdev(*tecla)));
            a.push(format!("{}:0", codigo_evdev(*tecla)));
            for m in modificadores.iter().rev() {
                a.push(format!("{}:0", codigo_modificador(*m)));
            }
            vec![a]
        }
        Evento::Texto(t) => vec![vec!["type".into(), "--".into(), t.clone()]],
    }
}

#[cfg(target_os = "linux")]
async fn ydotool_aplicar(e: &Evento) -> Result<()> {
    for args in ydotool_args(e) {
        ydotool(&args).await?;
    }
    Ok(())
}
