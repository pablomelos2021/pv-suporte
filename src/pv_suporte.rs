//! Personalização PV Suporte (PV Informática).
//!
//! PONTO ÚNICO DE TROCA do servidor: edite `RENDEZVOUS_HOST` e `SERVER_PUBLIC_KEY`.
//! Nenhuma senha ou credencial é embutida aqui; a senha temporária de sessão
//! padrão do RustDesk continua valendo.
use hbb_common::config;

pub const APP_NAME: &str = "PV Suporte";
pub const RENDEZVOUS_HOST: &str = "rd.pvinformatica.com.br";
/// Chave pública do hbbs (conteúdo de `id_ed25519.pub`). Vazia até o servidor existir.
pub const SERVER_PUBLIC_KEY: &str = "3k0LsMmU69yIpMdUtjx7nOFC+WCTTCf5sknyYvj+4D0=";
pub const DEFAULT_LANG: &str = "pt-br";

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
    overwrite.insert(
        "custom-rendezvous-server".to_owned(),
        RENDEZVOUS_HOST.to_owned(),
    );
    if !SERVER_PUBLIC_KEY.is_empty() {
        overwrite.insert("key".to_owned(), SERVER_PUBLIC_KEY.to_owned());
    }
    drop(overwrite);

    config::DEFAULT_LOCAL_SETTINGS
        .write()
        .unwrap()
        .insert("lang".to_owned(), DEFAULT_LANG.to_owned());

    let mut builtin = config::BUILTIN_SETTINGS.write().unwrap();
    builtin.insert("hide-server-settings".to_owned(), "Y".to_owned());
    builtin.insert("hide-proxy-settings".to_owned(), "Y".to_owned());
    builtin.insert("hide-websocket-settings".to_owned(), "Y".to_owned());
    builtin.insert("hide-powered-by-me".to_owned(), "Y".to_owned());
}

/// Nome sem espaço usado como identificador no fluxo de instalação do Windows
/// (pasta, exe, serviço, registro, mutex). `validate_install_app_name` só aceita
/// `[A-Za-z0-9_-]`, então não pode ser o `APP_NAME` de exibição/configuração.
pub const INSTALL_APP_NAME: &str = "PVSuporte";

pub fn install_app_name() -> String {
    INSTALL_APP_NAME.to_owned()
}
