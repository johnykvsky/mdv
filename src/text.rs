//! Reads text files, whatever their encoding.

use std::path::Path;

/// The text of a file, or why it cannot be shown.
pub fn read(path: &Path) -> Result<String, String> {
    let failed = |reason: String| format!("Failed to read '{}': {reason}", path.display());
    let bytes = std::fs::read(path).map_err(|e| failed(e.to_string()))?;
    decode(bytes).ok_or_else(|| failed("this is not a text file".into()))
}

/// `None` if it is no text.
fn decode(bytes: Vec<u8>) -> Option<String> {
    // Marked as UTF-8 or UTF-16 at the start. The mark is not part of the text.
    if let Some((encoding, mark)) = encoding_rs::Encoding::for_bom(&bytes) {
        let (text, broken) = encoding.decode_without_bom_handling(&bytes[mark..]);
        return (!broken).then(|| text.into_owned());
    }
    let bytes = match String::from_utf8(bytes) {
        Ok(text) => return Some(text),
        Err(e) => e.into_bytes(),
    };
    if bytes.contains(&0) {
        return None;
    }
    // An older encoding, such as Windows-1250. The text itself is the only hint.
    let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    detector.feed(&bytes, true);
    let encoding = detector.guess(None, chardetng::Utf8Detection::Deny);
    Some(encoding.decode_without_bom_handling(&bytes).0.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mark_at_the_start_is_not_text() {
        let text = |bytes: &[u8]| decode(bytes.to_vec());
        assert_eq!(text(b"\xef\xbb\xbf# A").as_deref(), Some("# A"));
        assert_eq!(text(b"\xff\xfe#\0 \0A\0").as_deref(), Some("# A"));
        assert_eq!(text("# Zażółć".as_bytes()).as_deref(), Some("# Zażółć"));
        assert_eq!(text(b"").as_deref(), Some(""));
    }

    #[test]
    fn test_older_encodings_are_recognized() {
        let polish = "Zażółć gęślą jaźń. Proszę wziąć książkę i wrócić później.";
        let (bytes, _, _) = encoding_rs::WINDOWS_1250.encode(polish);
        assert_eq!(decode(bytes.into_owned()).as_deref(), Some(polish));
        let french = "Le café est fermé, à très bientôt.";
        let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(french);
        assert_eq!(decode(bytes.into_owned()).as_deref(), Some(french));
    }

    #[test]
    fn test_other_files_are_not_text() {
        assert_eq!(decode(b"\x7fELF\x02\x01\0\0\xff\xfe".to_vec()), None);
        assert_eq!(decode(b"\xff\xfe\0".to_vec()), None);
    }
}
