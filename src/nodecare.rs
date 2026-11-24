//! NodeCare Suporte Remoto — configuração embutida (#2151 F1).
//!
//! Modified by NodeCare for this fork (AGPL-3.0, see LICENCE): every security option lives here, in
//! `OVERWRITE_SETTINGS`, so that neither the heartbeat response (`hbbs_http/sync.rs`) nor any local
//! file can change it (R13). Only three keys stay dynamic and are driven by the NodeCare API:
//! the IP allow-list, the ID allow-list and keyboard/mouse. They are born CLOSED (D3, R14, R23).
//! No secret lives here: the public key of the server may be embedded; a private key never.

use hbb_common::config;
use std::collections::HashMap;

/// Nome interno (executável, serviço, pasta de configuração, esquema do link). Sem espaço.
pub const APP_NAME: &str = "NodecareSuporte";
/// Nome mostrado ao usuário.
pub const DISPLAY_NAME: &str = "Nodecare Suporte Remoto";

const fn env_or_empty(v: Option<&'static str>) -> &'static str {
    match v {
        Some(v) => v,
        None => "",
    }
}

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

/// Só recebe conexão, sem instalação, sem conta, sem catálogo, sem escuta TCP direta.
pub fn hard_settings() -> Vec<(&'static str, String)> {
    vec![
        ("conn-type", "incoming".to_owned()),
        ("disable-installation", "Y".to_owned()),
        ("disable-ab", "Y".to_owned()),
        ("disable-account", "Y".to_owned()),
        ("disable-tcp-listen", "Y".to_owned()),
    ]
}

/// Chamado no lugar de `load_custom_client`: nada vem de arquivo (`custom.txt` é ignorado).
pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    let mut over = config::OVERWRITE_SETTINGS.write().unwrap();
    for (k, v) in overwrite_settings() {
        over.insert(k.to_owned(), v);
    }
    drop(over);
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
        let h = as_map(hard_settings());
        assert_eq!(h["conn-type"], "incoming");
        assert_eq!(h["disable-installation"], "Y");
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
