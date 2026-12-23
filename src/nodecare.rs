//! NodeCare Suporte Remoto — configuração embutida (#2151 F1).
//!
//! Modified by NodeCare for this fork (AGPL-3.0, see LICENCE): every security option lives here, in
//! `OVERWRITE_SETTINGS`, so that neither the heartbeat response (`hbbs_http/sync.rs`) nor any local
//! file can change it (R13). Only three keys stay dynamic and are driven by the NodeCare API:
//! the IP allow-list, the ID allow-list and keyboard/mouse. They are born CLOSED (D3, R14, R23).
//! No secret lives here: the public key of the server may be embedded; a private key never.

use hbb_common::config;
use std::collections::HashMap;

const fn env_or_empty(v: Option<&'static str>) -> &'static str {
    match v {
        Some(v) => v,
        None => "",
    }
}

/// #2151 r4 — the fork builds TWO applications from the same source; the role is fixed at build time by
/// `NODECARE_PAPEL` (`clinica` | `tecnico`). The clinic one only RECEIVES; the technician one only goes OUT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Papel {
    Clinica,
    Tecnico,
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Exact match only: anything else (empty, other case, spaces) is NOT a role.
pub const fn papel_de(v: &str) -> Option<Papel> {
    if same(v, "clinica") {
        Some(Papel::Clinica)
    } else if same(v, "tecnico") {
        Some(Papel::Tecnico)
    } else {
        None
    }
}

impl Papel {
    /// Nome interno (executável, serviço, pasta de configuração, esquema do link). Sem espaço.
    pub const fn app_name(self) -> &'static str {
        match self {
            Papel::Clinica => "NodecareSuporte",
            Papel::Tecnico => "NodecareTecnico",
        }
    }
    /// Nome mostrado ao usuário.
    pub const fn display_name(self) -> &'static str {
        match self {
            Papel::Clinica => "Nodecare Suporte Remoto",
            Papel::Tecnico => "NodeCare Suporte Remoto - Técnico",
        }
    }
    /// `conn-type` do motor: a clínica só recebe, o técnico só sai.
    pub const fn conn_type(self) -> &'static str {
        match self {
            Papel::Clinica => "incoming",
            Papel::Tecnico => "outgoing",
        }
    }
}

pub const PAPEL_DO_BUILD: &str = env_or_empty(option_env!("NODECARE_PAPEL"));
/// The role of THIS build. Tests run without the variable and exercise both roles through the `*_do` functions.
pub const PAPEL: Papel = match papel_de(PAPEL_DO_BUILD) {
    Some(p) => p,
    None => Papel::Clinica,
};
// O build FALHA sem o papel (nunca nasce um aplicativo "sem papel" que cairia no da clínica por omissão).
#[cfg(not(test))]
const _: () = assert!(
    papel_de(PAPEL_DO_BUILD).is_some(),
    "NODECARE_PAPEL é obrigatório no build: clinica ou tecnico"
);

/// Nome interno (executável, serviço, pasta de configuração, esquema do link). Sem espaço.
pub const APP_NAME: &str = PAPEL.app_name();
/// Nome mostrado ao usuário.
pub const DISPLAY_NAME: &str = PAPEL.display_name();

/// Servidor de ID/relay (host sem porta), chave pública do hbbs e API, fixados em tempo de build.
pub const SERVER_HOST: &str = env_or_empty(option_env!("NODECARE_HOST"));
pub const SERVER_PUBKEY: &str = env_or_empty(option_env!("NODECARE_KEY"));
pub const API_SERVER: &str = env_or_empty(option_env!("NODECARE_API"));
/// "producao" ou "homologacao" (R37).
pub const FLAVOR: &str = env_or_empty(option_env!("NODECARE_FLAVOR"));

/// Valores impossíveis com que as listas dinâmicas nascem (D3). 192.0.2.1 é TEST-NET-1 (RFC 5737,
/// nunca roteado); "0" nunca é um ID (os IDs têm 9 ou 10 dígitos).
pub const IP_LIST_CLOSED: &str = "192.0.2.1";
pub const ID_LIST_CLOSED: &str = "0";

// O build FALHA se faltar servidor, chave, API ou sabor (nunca nasce um aplicativo sem endereço).
#[cfg(not(test))]
const _: () = assert!(
    !SERVER_HOST.is_empty() && !SERVER_PUBKEY.is_empty() && !API_SERVER.is_empty() && !FLAVOR.is_empty(),
    "NODECARE_HOST, NODECARE_KEY, NODECARE_API e NODECARE_FLAVOR são obrigatórios no build"
);
// API só https (nada de http em produção); o sabor de homologação pode apontar para http de laboratório.
#[cfg(not(test))]
const _: () = assert!(
    API_SERVER.as_bytes().len() >= 8 && matches!(API_SERVER.as_bytes(), [b'h', b't', b't', b'p', b's', b':', b'/', b'/', ..]),
    "NODECARE_API deve começar com https://"
);

pub fn is_homologacao() -> bool {
    FLAVOR == "homologacao"
}

/// Opções travadas: ninguém muda (nem a API, nem a tela, nem arquivo).
pub fn overwrite_settings() -> Vec<(&'static str, String)> {
    overwrite_settings_do(PAPEL)
}

/// The list is exactly the one of #2151 F1 for BOTH roles: the technician keeps every lock of the clinic (file transfer,
/// clipboard, tunnel, terminal, recording, camera...). What only matters on the side that connects is a LOCAL option of
/// the engine and lives in `overwrite_local_settings_do`.
pub fn overwrite_settings_do(_papel: Papel) -> Vec<(&'static str, String)> {
    overwrite_settings_comuns()
}

/// Local options (the engine reads them from `LocalConfig`, so they are locked in `OVERWRITE_LOCAL_SETTINGS`).
/// The technician never records by itself a session it opens: no screen of a clinic on the technician's disk.
pub fn overwrite_local_settings_do(papel: Papel) -> Vec<(&'static str, String)> {
    match papel {
        Papel::Clinica => vec![],
        Papel::Tecnico => vec![("allow-auto-record-outgoing", "N".to_owned())],
    }
}

fn overwrite_settings_comuns() -> Vec<(&'static str, String)> {
    let n = |k| (k, "N".to_owned());
    let y = |k| (k, "Y".to_owned());
    vec![
        // consentimento: só por clique, as duas senhas fora de uso
        ("approve-mode", "click".to_owned()),
        ("verification-method", "use-temporary-password".to_owned()),
        // permissões desligadas e travadas (D7, D8)
        n("enable-file-transfer"),
        n("enable-clipboard"),
        n("enable-audio"),
        n("enable-tunnel"),
        n("enable-terminal"),
        n("enable-camera"),
        n("enable-remote-printer"),
        n("enable-remote-restart"),
        n("enable-record-session"),
        n("allow-auto-record-incoming"),
        n("enable-block-input"),   // R22b
        n("enable-privacy-mode"),  // R22b
        n("allow-remote-config-modification"),
        n("enable-lan-discovery"),
        n("direct-server"),
        n("enable-trusted-devices"),
        n("allow-websocket"),
        n("allow-insecure-tls-fallback"),
        n("allow-auto-update"),
        n("enable-check-update"),
        // R22c: só atende com a janela de conexão aberta
        y("allow-only-conn-window-open"),
        // inatividade de 15 min
        y("allow-auto-disconnect"),
        ("auto-disconnect-timeout", "15".to_owned()),
        // endereços e confiança: embutidos
        ("custom-rendezvous-server", SERVER_HOST.to_owned()),
        ("relay-server", SERVER_HOST.to_owned()),
        ("key", SERVER_PUBKEY.to_owned()),
        ("api-server", API_SERVER.to_owned()),
    ]
}

/// As 3 chaves dinâmicas: valores iniciais FECHADOS (DEFAULT_SETTINGS, a API pode trocar).
pub fn dynamic_defaults() -> Vec<(&'static str, String)> {
    vec![
        ("whitelist", IP_LIST_CLOSED.to_owned()),
        ("id-whitelist", ID_LIST_CLOSED.to_owned()),
        ("enable-keyboard", "N".to_owned()), // R23: nasce somente visualização
    ]
}

/// Esconde as telas de segurança, rede, servidor, proxy etc.
pub fn builtin_settings() -> Vec<(&'static str, String)> {
    [
        "hide-general-settings",
        "hide-security-settings",
        "hide-network-settings",
        "hide-server-settings",
        "hide-proxy-settings",
        "hide-websocket-settings",
        "hide-remote-printer-settings",
        "hide-stop-service",
        "hide-powered-by-me",
        "hide-help-cards",
    ]
    .iter()
    .map(|k| (*k, "Y".to_owned()))
    .collect()
}

/// Clínica: só recebe conexão. Técnico: só sai. Os dois: sem instalação, sem conta, sem catálogo, sem escuta TCP direta.
pub fn hard_settings() -> Vec<(&'static str, String)> {
    hard_settings_do(PAPEL)
}

pub fn hard_settings_do(papel: Papel) -> Vec<(&'static str, String)> {
    vec![
        ("conn-type", papel.conn_type().to_owned()),
        // no installer for either role: the technician registers its link scheme per user (HKCU), see below
        ("disable-installation", "Y".to_owned()),
        ("disable-ab", "Y".to_owned()),
        ("disable-account", "Y".to_owned()),
        ("disable-tcp-listen", "Y".to_owned()),
    ]
}

/// #2151 r4 — the link the Central opens (`<scheme>://<id>`). Upstream only registers the scheme when the application
/// is INSTALLED (HKEY_CLASSES_ROOT, needs administrator), and both roles are built with the installation disabled.
/// The technician registers it for the CURRENT USER instead (HKCU\Software\Classes), with no elevation.
pub fn scheme_do(papel: Papel) -> String {
    papel.app_name().to_lowercase()
}

/// Only the technician opens links; the clinic never registers anything.
pub fn registers_scheme(papel: Papel) -> bool {
    papel == Papel::Tecnico
}

/// The command Windows runs for the link: the executable, then the link as ONE quoted argument.
pub fn scheme_command(exe: &str) -> String {
    format!("\"{exe}\" \"%1\"")
}

/// The registry must point to a place that still exists tomorrow. The portable wrapper unpacks to
/// `%LOCALAPPDATA%\<name>` (stable); an executable running from the TEMP folder is never registered.
/// Returns the command to write, or `None` when nothing must be written (already right, or unstable place).
pub fn scheme_command_to_write(exe: &str, temp_dir: &str, registered: Option<&str>) -> Option<String> {
    let norm = |p: &str| p.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let (e, t) = (norm(exe), norm(temp_dir));
    if e.is_empty() || (!t.is_empty() && e.starts_with(&format!("{t}\\"))) {
        return None;
    }
    let wanted = scheme_command(exe);
    match registered {
        Some(r) if r == wanted => None,
        _ => Some(wanted), // first run, or the executable moved to another folder
    }
}

// --- engine glue: everything from here to the end marker depends on the engine and is NOT in the isolated test crate ---

/// Writes `HKCU\Software\Classes\<scheme>` when it is missing or points elsewhere. Never elevates, never fails the start.
#[cfg(windows)]
pub fn register_scheme_for_current_user() {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    if !registers_scheme(PAPEL) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy().to_string();
    let temp = std::env::temp_dir().to_string_lossy().to_string();
    let scheme = scheme_do(PAPEL);
    let base = format!("Software\\Classes\\{scheme}");
    let command_key = format!("{base}\\shell\\open\\command");
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let registered: Option<String> = hkcu
        .open_subkey(&command_key)
        .ok()
        .and_then(|k| k.get_value::<String, _>("").ok());
    let Some(command) = scheme_command_to_write(&exe, &temp, registered.as_deref()) else {
        return;
    };
    let write = || -> std::io::Result<()> {
        let (k, _) = hkcu.create_subkey(&base)?;
        k.set_value("", &format!("URL:{} Protocol", DISPLAY_NAME))?;
        k.set_value("URL Protocol", &"")?;
        let (c, _) = hkcu.create_subkey(&command_key)?;
        c.set_value("", &command)?;
        Ok(())
    };
    match write() {
        Ok(()) => hbb_common::log::info!("link scheme {scheme}:// registered for the current user"),
        Err(e) => hbb_common::log::error!("could not register the link scheme {scheme}://: {e}"),
    }
}

/// Chamado no lugar de `load_custom_client`: nada vem de arquivo (`custom.txt` é ignorado).
pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    let mut over = config::OVERWRITE_SETTINGS.write().unwrap();
    for (k, v) in overwrite_settings() {
        over.insert(k.to_owned(), v);
    }
    drop(over);
    let mut local = config::OVERWRITE_LOCAL_SETTINGS.write().unwrap();
    for (k, v) in overwrite_local_settings_do(PAPEL) {
        local.insert(k.to_owned(), v);
    }
    drop(local);
    let mut def = config::DEFAULT_SETTINGS.write().unwrap();
    for (k, v) in dynamic_defaults() {
        def.insert(k.to_owned(), v);
    }
    drop(def);
    let mut b = config::BUILTIN_SETTINGS.write().unwrap();
    for (k, v) in builtin_settings() {
        b.insert(k.to_owned(), v);
    }
    drop(b);
    let mut h = config::HARD_SETTINGS.write().unwrap();
    for (k, v) in hard_settings() {
        h.insert(k.to_owned(), v);
    }
}

// --- end of the engine glue ---


/// R14 — the engine treats an EMPTY list, `0.0.0.0` (any `0.0.0.0/N`, `::`), a CIDR range or a wildcard ID as "open to
/// everyone". The API must never be able to send that, even by mistake: anything that is not an exact host IP (IPv4 or
/// IPv6) or an exact numeric ID becomes the CLOSED value (fail closed). `enable-keyboard` accepts only "Y" or "N".
pub fn sanitize_dynamic_options(options: &mut HashMap<String, String>) {
    if let Some(v) = options.get_mut("whitelist") {
        if !valid_ip_list(v) {
            *v = IP_LIST_CLOSED.to_owned();
        }
    }
    if let Some(v) = options.get_mut("id-whitelist") {
        if !valid_id_list(v) {
            *v = ID_LIST_CLOSED.to_owned();
        }
    }
    if let Some(v) = options.get_mut("enable-keyboard") {
        if v != "Y" {
            *v = "N".to_owned();
        }
    }
}

fn valid_ip_list(v: &str) -> bool {
    let items: Vec<&str> = v.split(',').map(|x| x.trim()).collect();
    !items.is_empty()
        && items.iter().all(|x| match x.parse::<std::net::IpAddr>() {
            Ok(ip) => !ip.is_unspecified(),
            Err(_) => false, // no CIDR, no names, no empty item
        })
}

fn valid_id_list(v: &str) -> bool {
    let items: Vec<&str> = v.split(',').map(|x| x.trim()).collect();
    !items.is_empty()
        && items
            .iter()
            .all(|x| (6..=12).contains(&x.len()) && x.chars().all(|c| c.is_ascii_digit()))
}

#[allow(dead_code)]
fn as_map(v: Vec<(&'static str, String)>) -> HashMap<&'static str, String> {
    v.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_keys_are_never_locked() {
        let over = as_map(overwrite_settings());
        for k in ["whitelist", "id-whitelist", "enable-keyboard"] {
            assert!(!over.contains_key(k), "{k} must stay dynamic");
        }
    }

    #[test]
    fn dynamic_keys_are_born_closed() {
        let d = as_map(dynamic_defaults());
        assert_eq!(d["whitelist"], IP_LIST_CLOSED);
        assert_eq!(d["id-whitelist"], ID_LIST_CLOSED);
        assert_eq!(d["enable-keyboard"], "N");
        assert!(!d["whitelist"].is_empty() && d["whitelist"] != "0.0.0.0");
    }

    #[test]
    fn all_dangerous_options_are_locked_off() {
        let over = as_map(overwrite_settings());
        for k in [
            "enable-file-transfer", "enable-clipboard", "enable-audio", "enable-tunnel",
            "enable-terminal", "enable-camera", "enable-remote-printer", "enable-remote-restart",
            "enable-record-session", "allow-auto-record-incoming", "enable-block-input",
            "enable-privacy-mode", "allow-remote-config-modification", "enable-lan-discovery",
            "direct-server", "allow-insecure-tls-fallback", "allow-auto-update",
        ] {
            assert_eq!(over[k], "N", "{k}");
        }
        assert_eq!(over["approve-mode"], "click");
        assert_eq!(over["allow-only-conn-window-open"], "Y");
        assert_eq!(over["auto-disconnect-timeout"], "15");
    }

    #[test]
    fn closed_values_are_valid_but_impossible() {
        assert!(IP_LIST_CLOSED.parse::<std::net::Ipv4Addr>().is_ok());
        assert!(ID_LIST_CLOSED.len() < 9);
    }

    #[test]
    fn hard_settings_are_incoming_only() {
        let h = as_map(hard_settings_do(Papel::Clinica));
        assert_eq!(h["conn-type"], "incoming");
        assert_eq!(h["disable-installation"], "Y");
    }

    // ---- #2151 r4: the two roles ----

    #[test]
    fn the_role_is_an_exact_word() {
        assert_eq!(papel_de("clinica"), Some(Papel::Clinica));
        assert_eq!(papel_de("tecnico"), Some(Papel::Tecnico));
        for bad in ["", " ", "Clinica", "TECNICO", "tecnico ", "técnico", "clinica,tecnico", "outgoing"] {
            assert_eq!(papel_de(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_clinic_is_bit_for_bit_the_f1_application() {
        // the exact lists of 0ce64c302 (the published 1.5.3): any drift in the clinic role turns this red
        assert_eq!(Papel::Clinica.app_name(), "NodecareSuporte");
        assert_eq!(Papel::Clinica.display_name(), "Nodecare Suporte Remoto");
        let h = hard_settings_do(Papel::Clinica);
        assert_eq!(
            h,
            vec![
                ("conn-type", "incoming".to_owned()),
                ("disable-installation", "Y".to_owned()),
                ("disable-ab", "Y".to_owned()),
                ("disable-account", "Y".to_owned()),
                ("disable-tcp-listen", "Y".to_owned()),
            ]
        );
        let over = overwrite_settings_do(Papel::Clinica);
        assert_eq!(over.len(), 29);
        assert_eq!(over, overwrite_settings_comuns());
        assert!(overwrite_local_settings_do(Papel::Clinica).is_empty());
        assert!(!registers_scheme(Papel::Clinica));
    }

    #[test]
    fn the_technician_only_goes_out_and_has_its_own_names() {
        let h = as_map(hard_settings_do(Papel::Tecnico));
        assert_eq!(h["conn-type"], "outgoing");
        for k in ["disable-installation", "disable-ab", "disable-account", "disable-tcp-listen"] {
            assert_eq!(h[k], "Y", "{k}");
        }
        assert_eq!(Papel::Tecnico.app_name(), "NodecareTecnico");
        assert_eq!(Papel::Tecnico.display_name(), "NodeCare Suporte Remoto - Técnico");
        assert_ne!(Papel::Tecnico.app_name().to_lowercase(), Papel::Clinica.app_name().to_lowercase());
        assert_eq!(scheme_do(Papel::Tecnico), "nodecaretecnico");
        assert_eq!(scheme_do(Papel::Clinica), "nodecaresuporte");
        assert!(registers_scheme(Papel::Tecnico));
        assert!(!Papel::Tecnico.app_name().contains(' '));
    }

    #[test]
    fn the_technician_keeps_every_lock_of_the_clinic() {
        let clinica = as_map(overwrite_settings_do(Papel::Clinica));
        let tecnico = as_map(overwrite_settings_do(Papel::Tecnico));
        for (k, v) in &clinica {
            assert_eq!(tecnico.get(k), Some(v), "{k}");
        }
        for k in [
            "enable-file-transfer", "enable-clipboard", "enable-tunnel", "enable-terminal",
            "enable-record-session", "allow-auto-record-incoming", "enable-camera",
        ] {
            assert_eq!(tecnico[k], "N", "{k}");
        }
        assert_eq!(as_map(overwrite_local_settings_do(Papel::Tecnico))["allow-auto-record-outgoing"], "N");
        for k in ["custom-rendezvous-server", "relay-server", "key", "api-server"] {
            assert!(tecnico.contains_key(k), "{k} must be compiled in");
        }
        for k in ["whitelist", "id-whitelist", "enable-keyboard"] {
            assert!(!tecnico.contains_key(k), "{k} must stay dynamic");
        }
    }

    #[test]
    fn the_link_command_is_the_exe_and_one_quoted_argument() {
        assert_eq!(
            scheme_command(r"C:\Users\ana\AppData\Local\nodecaretecnico\NodecareTecnico.exe"),
            r#""C:\Users\ana\AppData\Local\nodecaretecnico\NodecareTecnico.exe" "%1""#
        );
    }

    #[test]
    fn the_scheme_is_written_on_first_run_and_rewritten_when_the_exe_moves() {
        let temp = r"C:\Users\ana\AppData\Local\Temp";
        let a = r"C:\Users\ana\AppData\Local\nodecaretecnico\NodecareTecnico.exe";
        let b = r"D:\apps\NodecareTecnico.exe";
        // first run: nothing registered
        assert_eq!(scheme_command_to_write(a, temp, None), Some(scheme_command(a)));
        // already right: nothing to write
        assert_eq!(scheme_command_to_write(a, temp, Some(&scheme_command(a))), None);
        // the executable moved to another folder: rewrite
        assert_eq!(scheme_command_to_write(b, temp, Some(&scheme_command(a))), Some(scheme_command(b)));
        // someone else's command in the key: rewrite
        assert_eq!(scheme_command_to_write(a, temp, Some("calc.exe")), Some(scheme_command(a)));
    }

    #[test]
    fn an_exe_running_from_temp_is_never_registered() {
        let temp = r"C:\Users\ana\AppData\Local\Temp\";
        for exe in [
            r"C:\Users\ana\AppData\Local\Temp\x\NodecareTecnico.exe",
            r"c:\users\ANA\appdata\local\temp\NodecareTecnico.exe",
            r"C:/Users/ana/AppData/Local/Temp/pkg/NodecareTecnico.exe",
            "",
        ] {
            assert_eq!(scheme_command_to_write(exe, temp, None), None, "{exe:?}");
        }
        // a sibling folder whose name only STARTS like temp is not temp
        let vizinho = r"C:\Users\ana\AppData\Local\Temporario\NodecareTecnico.exe";
        assert!(scheme_command_to_write(vizinho, temp, None).is_some());
        // unknown temp dir: register (never blocks the first run)
        assert!(scheme_command_to_write(r"C:\x\NodecareTecnico.exe", "", None).is_some());
    }

    fn san(k: &str, v: &str) -> String {
        let mut m = HashMap::new();
        m.insert(k.to_owned(), v.to_owned());
        sanitize_dynamic_options(&mut m);
        m[k].clone()
    }

    #[test]
    fn r14_open_lists_become_closed() {
        for bad in ["", " ", ",", "0.0.0.0", "0.0.0.0/0", "10.0.0.0/8", "::", "*", "a.b.c.d", "1.2.3.4,", "1.2.3.4,0.0.0.0"] {
            assert_eq!(san("whitelist", bad), IP_LIST_CLOSED, "{bad:?}");
        }
        for bad in ["", "*", "1*", "123", "1234567890123", "12345678,*", "abc12345", "12345678,", "77700001@x"] {
            assert_eq!(san("id-whitelist", bad), ID_LIST_CLOSED, "{bad:?}");
        }
    }

    #[test]
    fn r14_exact_values_pass() {
        assert_eq!(san("whitelist", "200.10.20.30"), "200.10.20.30");
        assert_eq!(san("whitelist", "200.10.20.30, 2001:db8::1"), "200.10.20.30, 2001:db8::1");
        assert_eq!(san("id-whitelist", "77700001"), "77700001");
        assert_eq!(san("id-whitelist", "1149939547"), "1149939547");
    }

    #[test]
    fn keyboard_only_y_opens() {
        assert_eq!(san("enable-keyboard", "Y"), "Y");
        for v in ["", "N", "y", "true", "1"] {
            assert_eq!(san("enable-keyboard", v), "N", "{v:?}");
        }
    }

    #[test]
    fn untouched_keys_are_left_alone() {
        assert_eq!(san("enable-file-transfer", "Y"), "Y"); // blocked elsewhere (OVERWRITE_SETTINGS), not by this fn
    }
}
