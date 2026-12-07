//! Partie Windows du moteur.
//!
//! Tout se passe sur un fil dédié, qui fait tourner sa propre boucle de messages :
//! - hook clavier de bas niveau (`WH_KEYBOARD_LL`) et envoi des touches par `SendInput` en
//!   scancodes, méthode validée en phase 0 ;
//! - suivi de la fenêtre au premier plan (`EVENT_SYSTEM_FOREGROUND`) pour choisir le profil ;
//! - chien de garde : Windows retire silencieusement un hook qui répond trop lentement. Toutes
//!   les 2 secondes, si une saisie a eu lieu depuis le dernier appel du hook, le hook est
//!   réinstallé (sans interruption : le nouveau est posé avant de retirer l'ancien).

use std::cell::RefCell;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;
use std::time::Instant;

use sinistra_core::{Error, Profile, Sc};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, LASTINPUTINFO, VK_F12,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId,
    KillTimer, PeekMessageW, PostThreadMessageW, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx,
    EVENT_SYSTEM_FOREGROUND, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED,
    LLKHF_UP, MSG, PM_NOREMOVE, WH_KEYBOARD_LL, WINEVENT_OUTOFCONTEXT, WM_APP, WM_QUIT, WM_TIMER,
    WM_USER,
};

use crate::remap::{Action, PhysicalMods, Remapper, Stats};
use crate::select::{choose_profile, display_name, exe_name, mapping};
use crate::{Command, Event};

/// Marque posée sur nos propres frappes envoyées (« SNST »), pour ne jamais les retraiter.
const MARK: usize = 0x534E_5354;
/// Période du chien de garde.
const WATCHDOG_MS: u32 = 2000;
/// Délai toléré entre une saisie et l'appel du hook avant de le considérer comme retiré.
const GRACE_MS: u32 = 500;

struct Ctx {
    remap: Remapper,
    mods: PhysicalMods,
    profiles: Vec<Profile>,
    excluded: Vec<String>,
    active: Option<usize>,
    exe: String,
    events: Sender<Event>,
    journal: bool,
    stats: Stats,
    hook: HHOOK,
    last_hook_tick: u32,
}

thread_local! {
    // Le hook et le suivi du premier plan sont appelés sur le fil du moteur, pendant
    // GetMessageW : pas de verrou nécessaire.
    static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
}

/// Moteur en cours d'exécution. Il s'arrête à l'appel de [`Handle::stop`] ou quand le
/// `Handle` est détruit.
pub struct Handle {
    thread_id: u32,
    commands: Sender<Command>,
    join: Option<JoinHandle<Stats>>,
}

impl Handle {
    /// Envoie une commande au moteur. Renvoie `false` si le moteur est arrêté.
    pub fn send(&self, command: Command) -> bool {
        self.commands.send(command).is_ok()
            && unsafe { PostThreadMessageW(self.thread_id, WM_APP, 0, 0) } != 0
    }

    /// Arrête le moteur : relâche les touches envoyées encore enfoncées, retire les hooks,
    /// et renvoie les mesures.
    pub fn stop(mut self) -> Stats {
        self.shutdown()
    }

    fn shutdown(&mut self) -> Stats {
        match self.join.take() {
            Some(join) => {
                unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
                join.join().unwrap_or_default()
            }
            None => Stats::default(),
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Démarre le moteur avec ces profils. Les événements sont envoyés sur `events`.
pub fn start(profiles: Vec<Profile>, events: Sender<Event>) -> Result<Handle, Error> {
    let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, String>>();
    let (cmd_tx, cmd_rx) = mpsc::channel::<Command>();
    let join = std::thread::Builder::new()
        .name("sinistra-moteur".into())
        .spawn(move || run(profiles, events, cmd_rx, ready_tx))
        .map_err(|e| Error(format!("impossible de démarrer le moteur : {e}")))?;
    match ready_rx.recv() {
        Ok(Ok(thread_id)) => Ok(Handle {
            thread_id,
            commands: cmd_tx,
            join: Some(join),
        }),
        Ok(Err(e)) => {
            let _ = join.join();
            Err(Error(e))
        }
        Err(_) => {
            let _ = join.join();
            Err(Error("le moteur s'est arrêté pendant son démarrage".into()))
        }
    }
}

fn install_hook() -> HHOOK {
    unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_proc),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    }
}

fn run(
    profiles: Vec<Profile>,
    events: Sender<Event>,
    commands: Receiver<Command>,
    ready: Sender<Result<u32, String>>,
) -> Stats {
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        // Crée la file de messages du fil avant de donner son identifiant.
        PeekMessageW(
            &mut msg,
            std::ptr::null_mut(),
            WM_USER,
            WM_USER,
            PM_NOREMOVE,
        );

        let hook = install_hook();
        if hook.is_null() {
            let code = windows_sys::Win32::Foundation::GetLastError();
            let _ = ready.send(Err(format!(
                "impossible d'installer le hook clavier (code {code})"
            )));
            return Stats::default();
        }
        CTX.with(|c| {
            *c.borrow_mut() = Some(Ctx {
                remap: Remapper::default(),
                mods: PhysicalMods::default(),
                profiles,
                excluded: Vec::new(),
                active: None,
                exe: String::new(),
                events,
                journal: false,
                stats: Stats::default(),
                hook,
                last_hook_tick: GetTickCount(),
            })
        });

        let fg_hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(on_foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        let timer = SetTimer(std::ptr::null_mut(), 0, WATCHDOG_MS, None);
        apply_foreground(GetForegroundWindow(), true);
        let _ = ready.send(Ok(GetCurrentThreadId()));

        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            match msg.message {
                WM_APP => {
                    while let Ok(c) = commands.try_recv() {
                        handle_command(c);
                    }
                }
                WM_TIMER => watchdog(),
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }

        KillTimer(std::ptr::null_mut(), timer);
        if !fg_hook.is_null() {
            UnhookWinEvent(fg_hook);
        }
        CTX.with(|c| match c.borrow_mut().take() {
            Some(mut ctx) => {
                for sc in ctx.remap.release_all() {
                    send(sc, true);
                }
                UnhookWindowsHookEx(ctx.hook);
                ctx.stats
            }
            None => Stats::default(),
        })
    }
}

fn with_ctx<R>(f: impl FnOnce(&mut Ctx) -> R) -> Option<R> {
    CTX.with(|c| c.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn emit(ctx: &Ctx, event: Event) {
    let _ = ctx.events.send(event);
}

fn set_enabled(ctx: &mut Ctx, on: bool) {
    if ctx.remap.enabled() == on {
        return;
    }
    for sc in ctx.remap.set_enabled(on) {
        send(sc, true);
    }
    emit(ctx, Event::Enabled(on));
}

fn handle_command(c: Command) {
    match c {
        Command::SetProfiles(profiles) => {
            with_ctx(|ctx| ctx.profiles = profiles);
            unsafe { apply_foreground(GetForegroundWindow(), true) };
        }
        Command::SetEnabled(on) => {
            with_ctx(|ctx| set_enabled(ctx, on));
        }
        Command::SetJournal(on) => {
            with_ctx(|ctx| ctx.journal = on);
        }
        Command::SetExcluded(list) => {
            with_ctx(|ctx| ctx.excluded = list);
            unsafe { apply_foreground(GetForegroundWindow(), true) };
        }
    }
}

/// Chemin de l'exécutable qui possède cette fenêtre, ou chaîne vide.
fn process_path(hwnd: HWND) -> String {
    unsafe {
        if hwnd.is_null() {
            return String::new();
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return String::new();
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok == 0 {
            String::new()
        } else {
            String::from_utf16_lossy(&buf[..len as usize])
        }
    }
}

/// Recalcule le profil actif pour la fenêtre au premier plan.
fn apply_foreground(hwnd: HWND, force: bool) {
    let exe = exe_name(&process_path(hwnd));
    with_ctx(|ctx| {
        let active = choose_profile(&ctx.profiles, &exe, &ctx.excluded);
        if !force && active == ctx.active && exe == ctx.exe {
            return;
        }
        ctx.remap.set_map(
            active
                .map(|i| mapping(&ctx.profiles[i]))
                .unwrap_or_default(),
        );
        ctx.active = active;
        ctx.exe = exe.clone();
        let profile = active.map(|i| display_name(&ctx.profiles[i], i));
        emit(ctx, Event::Foreground { exe, profile });
    });
}

unsafe extern "system" fn on_foreground(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    apply_foreground(hwnd, false);
}

fn watchdog() {
    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut info) == 0 {
            return;
        }
        with_ctx(|ctx| {
            // Arithmétique « en boucle » : GetTickCount repasse à 0 tous les 49,7 jours.
            let late = info.dwTime.wrapping_sub(ctx.last_hook_tick) as i32;
            if late > GRACE_MS as i32 {
                let fresh = install_hook();
                if !fresh.is_null() {
                    UnhookWindowsHookEx(ctx.hook);
                    ctx.hook = fresh;
                    ctx.stats.reinstalls += 1;
                    // Des relâchements ont pu être manqués pendant que le hook était retiré.
                    ctx.mods = PhysicalMods::default();
                }
                ctx.last_hook_tick = GetTickCount();
            }
        });
    }
}

fn send(sc: Sc, up: bool) {
    let mut flags = KEYEVENTF_SCANCODE;
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if sc & 0x100 != 0 {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: sc & 0xFF,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: MARK,
            },
        },
    };
    unsafe { SendInput(1, &input, std::mem::size_of::<INPUT>() as i32) };
}

/// Traite une frappe physique. Renvoie `true` pour la bloquer.
fn handle_key(k: &KBDLLHOOKSTRUCT) -> bool {
    let start = Instant::now();
    let up = k.flags & LLKHF_UP != 0;
    let sc: Sc = (k.scanCode as Sc & 0xFF)
        | if k.flags & LLKHF_EXTENDED != 0 {
            0x100
        } else {
            0
        };
    with_ctx(|ctx| {
        ctx.last_hook_tick = unsafe { GetTickCount() };

        ctx.mods.update(sc, up);
        // Ctrl et Alt physiques : le raccourci marche même si elles sont remappées.
        if !up && k.vkCode == u32::from(VK_F12) && ctx.mods.ctrl_alt() {
            let on = !ctx.remap.enabled();
            set_enabled(ctx, on);
            return true;
        }

        let action = ctx.remap.on_key(sc, up);
        let sent = match action {
            Action::Replace { sc: dst, up } => {
                send(dst, up);
                Some(dst)
            }
            Action::Pass => None,
        };
        let spent = start.elapsed();
        ctx.stats.record(spent, sent.is_some());
        if ctx.journal {
            emit(
                ctx,
                Event::Key {
                    sc,
                    up,
                    sent,
                    micros: spent.as_micros() as u64,
                },
            );
        }
        sent.is_some()
    })
    .unwrap_or(false)
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = &*(lparam as *const KBDLLHOOKSTRUCT);
        // Toute frappe injectée par un logiciel (dont les nôtres) passe telle quelle : pas de
        // boucle, et ce test a lieu avant tout accès à l'état, donc sans risque de ré-entrée.
        if k.flags & LLKHF_INJECTED == 0 && k.dwExtraInfo != MARK && handle_key(k) {
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}
