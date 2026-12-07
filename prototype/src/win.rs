//! Partie Windows : hook clavier de bas niveau + `SendInput`.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use sinistra_proto::{
    default_mapping, label, mapping_from_profile, parse_args, Action, Engine, Mapping, Sc,
};
use windows_sys::Win32::Foundation::{GetLastError, BOOL, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, VK_CONTROL, VK_F12, VK_MENU,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_UP, MSG,
    WH_KEYBOARD_LL, WM_QUIT,
};

use crate::AIDE;

/// Marque posée sur nos propres frappes envoyées (« SNST »), pour ne pas les retraiter.
const MARK: usize = 0x534E_5354;

static MAIN_THREAD: AtomicU32 = AtomicU32::new(0);

struct State {
    engine: Engine,
    log: Option<mpsc::Sender<String>>,
    count: u64,
    total: Duration,
    max: Duration,
}

thread_local! {
    // Le hook est appelé sur le fil qui l'a installé, pendant GetMessageW : pas de verrou nécessaire.
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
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

fn is_down(vk: u16) -> bool {
    let state = unsafe { GetAsyncKeyState(vk as i32) };
    state < 0
}

/// Traite une frappe physique. Renvoie `true` pour la bloquer.
fn handle(k: &KBDLLHOOKSTRUCT) -> bool {
    let start = Instant::now();
    let up = k.flags & LLKHF_UP != 0;
    let sc: Sc = (k.scanCode as Sc & 0xFF)
        | if k.flags & LLKHF_EXTENDED != 0 {
            0x100
        } else {
            0
        };

    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(st) = guard.as_mut() else {
            return false;
        };

        // Raccourci d'urgence : Ctrl+Alt+F12.
        if !up && k.vkCode == VK_F12 as u32 && is_down(VK_CONTROL) && is_down(VK_MENU) {
            for dst in st.engine.toggle() {
                send(dst, true);
            }
            let msg = if st.engine.enabled() {
                "Remappage RÉACTIVÉ"
            } else {
                "Remappage COUPÉ (Ctrl+Alt+F12 pour réactiver)"
            };
            if let Some(log) = &st.log {
                let _ = log.send(msg.to_string());
            } else {
                println!("{msg}");
            }
            return true;
        }

        let action = st.engine.on_key(sc, up);
        if let Action::Replace { sc: dst, up } = action {
            send(dst, up);
        }
        let spent = start.elapsed();
        st.count += 1;
        st.total += spent;
        st.max = st.max.max(spent);

        if let Some(log) = &st.log {
            let what = if up { "relâchée" } else { "appuyée " };
            let line = match action {
                Action::Pass => format!("{what} {}  (inchangée)", label(sc)),
                Action::Replace { sc: dst, .. } => format!(
                    "{what} {}  ->  {}  [{} µs]",
                    label(sc),
                    label(dst),
                    spent.as_micros()
                ),
            };
            let _ = log.send(line);
        }
        matches!(action, Action::Replace { .. })
    })
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = &*(lparam as *const KBDLLHOOKSTRUCT);
        // On ignore toute frappe injectée par un logiciel (la nôtre comprise) : pas de boucle.
        if k.flags & LLKHF_INJECTED == 0 && k.dwExtraInfo != MARK && handle(k) {
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn on_console_event(_event: u32) -> BOOL {
    // Ctrl+C ou fermeture de la console : on demande au fil principal de quitter proprement.
    PostThreadMessageW(MAIN_THREAD.load(Ordering::SeqCst), WM_QUIT, 0, 0);
    1
}

fn load_mapping(cfg: &sinistra_proto::Config) -> Result<Mapping, String> {
    let mut map = match &cfg.profile {
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("impossible de lire {path} : {e}"))?;
            mapping_from_profile(&text)?
        }
        None if cfg.maps.is_empty() => default_mapping(),
        None => Mapping::new(),
    };
    map.extend(cfg.maps.iter().copied());
    Ok(map)
}

pub fn run() -> i32 {
    let cfg = match parse_args(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Erreur : {e}");
            return 2;
        }
    };
    if cfg.help {
        print!("{AIDE}");
        return 0;
    }
    let map = match load_mapping(&cfg) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Erreur : {e}");
            return 2;
        }
    };

    println!(
        "Sinistra, prototype phase 0\n\nRemappage actif ({} touches) :",
        map.len()
    );
    let mut rows: Vec<_> = map.iter().collect();
    rows.sort();
    for (a, b) in rows {
        println!("  {}  ->  {}", label(*a), label(*b));
    }
    println!("\nCtrl+Alt+F12 : couper / réactiver.   Ctrl+C : quitter et afficher les mesures.\n");

    let log = cfg.journal.then(|| {
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            for line in rx {
                println!("{line}");
            }
        });
        tx
    });

    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            engine: Engine::new(map),
            log,
            count: 0,
            total: Duration::ZERO,
            max: Duration::ZERO,
        })
    });

    unsafe {
        MAIN_THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        SetConsoleCtrlHandler(Some(on_console_event), 1);
        let hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_proc),
            GetModuleHandleW(std::ptr::null()),
            0,
        );
        if hook.is_null() {
            eprintln!(
                "Erreur : impossible d'installer le hook clavier (code {}).",
                GetLastError()
            );
            return 1;
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }

        UnhookWindowsHookEx(hook);
    }

    STATE.with(|s| {
        if let Some(mut st) = s.borrow_mut().take() {
            for dst in st.engine.release_all() {
                send(dst, true);
            }
            println!("\nMesures du délai ajouté par le prototype (temps passé dans le hook) :");
            if st.count == 0 {
                println!("  aucune frappe traitée");
            } else {
                let mean = st.total.as_secs_f64() * 1e6 / st.count as f64;
                println!("  frappes traitées : {}", st.count);
                println!("  moyenne          : {mean:.1} µs");
                println!("  maximum          : {} µs", st.max.as_micros());
            }
        }
    });
    0
}
