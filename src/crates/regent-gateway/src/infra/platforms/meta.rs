//! What WhatsApp and Messenger share: both are Meta's.

/// Meta asks once whether a new address is Regent's (`GET ?hub.mode=subscribe&
/// hub.challenge=<number>&hub.verify_token=<any word>`) and wants the number
/// back. Without this answer neither app could be connected at all.
///
/// The word isn't checked: it is one the owner makes up in Meta's settings, and
/// nothing hangs on it, since every message that follows must be signed with
/// the app's own key. Only a number is ever said back.
pub(super) fn challenge(query: &str) -> Option<String> {
    let mut asks = false;
    let mut number = None;
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        match key.as_ref() {
            "hub.mode" => asks = value == "subscribe",
            "hub.challenge" => number = Some(value.into_owned()),
            _ => {}
        }
    }
    let digits = |n: &String| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    number.filter(digits).filter(|_| asks)
}

#[cfg(test)]
mod tests {
    use super::challenge;

    #[test]
    fn only_a_number_asked_for_the_right_way_is_said_back() {
        let ask = "hub.mode=subscribe&hub.verify_token=mine&hub.challenge=1158201444";
        assert_eq!(challenge(ask).as_deref(), Some("1158201444"));
        for no in [
            "hub.challenge=12",
            "hub.mode=subscribe",
            "hub.mode=subscribe&hub.challenge=%3Cscript%3E",
            "",
        ] {
            assert_eq!(challenge(no), None, "{no}");
        }
    }
}
