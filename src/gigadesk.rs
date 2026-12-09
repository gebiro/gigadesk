// GigaDesk branding: fixed app name, embedded self-hosted server and client options.
// Applied before custom.txt is read, so a signed custom.txt (if ever present) still wins.
use hbb_common::config;

const APP_NAME: &str = "GigaDesk";
const SERVER: &str = "2.25.159.182";
const KEY: &str = "Qi15Va3EDpZGTgrXorcJWO8nkXpKRORK7J25UH6vzTE=";
const API_SERVER: &str = "http://2.25.159.182:21114";

pub fn apply_branding() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    let mut settings = config::OVERWRITE_SETTINGS.write().unwrap();
    for (k, v) in [
        ("custom-rendezvous-server", SERVER),
        ("relay-server", SERVER),
        ("key", KEY),
        ("api-server", API_SERVER),
        // Updates come from the GigaDesk portal, never from upstream releases.
        ("allow-auto-update", "N"),
    ] {
        settings.insert(k.to_owned(), v.to_owned());
    }
    drop(settings);

    let mut builtin = config::BUILTIN_SETTINGS.write().unwrap();
    for (k, v) in [
        ("hide-tray", "Y"),
        ("hide-help-cards", "Y"),
        ("hide-server-settings", "Y"),
        ("hide-network-settings", "Y"),
    ] {
        builtin.insert(k.to_owned(), v.to_owned());
    }
}
