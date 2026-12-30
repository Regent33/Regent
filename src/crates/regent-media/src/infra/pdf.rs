//! What a page needs to print as exact-size pages, and to show every screen
//! at once. Pure text and parameters; the session sends them.

use crate::domain::error::MediaError;
use base64::Engine as _;
use serde_json::{Value, json};

/// Shows every `<section data-screen>` at the composition size, one under the
/// other, whatever the page did to hide them (a prototype shows one at a time).
#[must_use]
pub fn screens_css(w: u32, h: u32) -> String {
    format!(
        "@page{{size:{w}px {h}px;margin:0}} html,body{{margin:0;padding:0}} \
         section[data-screen]{{display:block!important;visibility:visible!important;\
         opacity:1!important;position:relative!important;transform:none!important;\
         left:auto!important;top:auto!important;width:{w}px!important;height:{h}px!important;\
         box-sizing:border-box!important;overflow:hidden!important;margin:0!important}}"
    )
}

/// A motion prints as one page holding the frame the page is on.
#[must_use]
pub fn motion_css(w: u32, h: u32) -> String {
    format!(
        "@page{{size:{w}px {h}px;margin:0}} \
         html,body{{margin:0;padding:0;width:{w}px;height:{h}px;overflow:hidden}}"
    )
}

/// JS that adds `css` to the page and, for screens, ends every page but the
/// last after its screen, so there is no blank page at the end.
#[must_use]
pub fn inject_js(css: &str, screens: bool) -> String {
    let css = serde_json::to_string(css).expect("a string");
    let breaks = if screens {
        "const all=[...document.querySelectorAll(\"section[data-screen]\")];\
         all.forEach((s,i)=>{s.style.setProperty(\"break-after\",i<all.length-1?\"page\":\"auto\")});"
    } else {
        ""
    };
    format!(
        "(()=>{{const s=document.createElement(\"style\");s.textContent={css};\
         document.head.append(s);{breaks}return true}})()"
    )
}

/// `Page.printToPDF` parameters: the CSS page size wins, backgrounds print.
#[must_use]
pub fn print_params(w: u32, h: u32, one_page: bool) -> Value {
    let mut p = json!({
        "preferCSSPageSize": true,
        "printBackground": true,
        "paperWidth": f64::from(w) / 96.0,
        "paperHeight": f64::from(h) / 96.0,
        "marginTop": 0, "marginBottom": 0, "marginLeft": 0, "marginRight": 0,
    });
    if one_page {
        p["pageRanges"] = json!("1");
    }
    p
}

pub fn pdf_bytes(reply: &Value) -> Result<Vec<u8>, MediaError> {
    let data = reply["data"].as_str().unwrap_or_default();
    base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|e| MediaError::Cdp(format!("the PDF was not base64: {e}")))
}
