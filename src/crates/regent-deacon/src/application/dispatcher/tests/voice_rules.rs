//! Unit tests for `voice_rules` (repo convention: tests/ folder via #[path]).

use super::{valid_whisper_lang, valid_whisper_size};

#[test]
fn whisper_size_is_a_plain_release_token() {
    for ok in ["small", "medium.en", "large-v3", "tiny_int8"] {
        assert!(valid_whisper_size(ok), "{ok}");
    }
    for bad in ["", "a/b", "x y", "..\\up", &"x".repeat(33)] {
        assert!(!valid_whisper_size(bad), "{bad}");
    }
}

#[test]
fn whisper_lang_is_a_code_or_empty_for_auto() {
    for ok in ["", "en", "zh", "ja", "ko", "yue"] {
        assert!(valid_whisper_lang(ok), "{ok}");
    }
    for bad in ["e", "english", "EN", "e2", "en-US", "x y"] {
        assert!(!valid_whisper_lang(bad), "{bad}");
    }
}
