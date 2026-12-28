//! The pages of Windows' own Settings, as people ask for them: "display
//! settings". Going there by hand took seven steps and 32 s (2026-12-28).

/// What comes before the page in its address. Nothing else is opened by one.
pub(crate) const SETTINGS: &str = "ms-settings:";

/// What a page is called, before the word "settings", and its address.
const PAGES: &[(&str, &str)] = &[
    ("about this pc", "about"),
    ("account", "yourinfo"),
    ("apps", "appsfeatures"),
    ("background", "personalization-background"),
    ("battery", "powersleep"),
    ("bluetooth", "bluetooth"),
    ("camera privacy", "privacy-webcam"),
    ("color", "personalization-colors"),
    ("date and time", "dateandtime"),
    ("default apps", "defaultapps"),
    ("display", "display"),
    ("hotspot", "network-mobilehotspot"),
    ("language", "regionlanguage"),
    ("lock screen", "lockscreen"),
    ("microphone privacy", "privacy-microphone"),
    ("mouse", "mousetouchpad"),
    ("network", "network-status"),
    ("night light", "nightlight"),
    ("notification", "notifications"),
    ("personalization", "personalization"),
    ("power", "powersleep"),
    ("printer", "printers"),
    ("privacy", "privacy"),
    ("sound", "sound"),
    ("startup apps", "startupapps"),
    ("storage", "storagesense"),
    ("taskbar", "taskbar"),
    ("touchpad", "devices-touchpad"),
    ("vpn", "network-vpn"),
    ("wifi", "network-wifi"),
    ("windows update", "windowsupdate"),
];

/// Each page's name and address.
pub(crate) fn pages() -> impl Iterator<Item = (String, String)> {
    let page = |&(name, page): &(&str, &str)| {
        let mut name = format!("{name} settings");
        name[..1].make_ascii_uppercase();
        (name, format!("{SETTINGS}{page}"))
    };
    PAGES.iter().map(page)
}
