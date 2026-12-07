//! The desktop's busy cursor for a launch, which stays up until the app says the launch is done
//! or the desktop gives up on it. See
//! <https://specifications.freedesktop.org/startup-notification-spec/startup-notification-0.1.txt>.

const STARTUP_ID_ENV_VAR: &str = "DESKTOP_STARTUP_ID";

/// The bytes one `ClientMessage` carries.
const PIECE_LEN: usize = 20;

/// Takes the ID of the launch the desktop started this process with, so that programs we launch
/// don't inherit it and end or claim a launch that isn't theirs.
pub(crate) fn take_startup_id_from_environment() -> Option<String> {
    let startup_id = std::env::var(STARTUP_ID_ENV_VAR)
        .ok()
        .filter(|startup_id| !startup_id.is_empty());
    // SAFETY: `LinuxPlatform::new` calls this before it starts any threads.
    unsafe { std::env::remove_var(STARTUP_ID_ENV_VAR) };
    startup_id
}

/// The message that ends the launch `startup_id`, cut into the pieces that each `ClientMessage`
/// carries. The first goes out as `_NET_STARTUP_INFO_BEGIN` and the rest as `_NET_STARTUP_INFO`.
pub(crate) fn remove_message_pieces(startup_id: &str) -> Vec<[u8; PIECE_LEN]> {
    let mut message = String::from("remove: ID=\"");
    // Escaped as GTK does, which also escapes a space inside the quotes.
    for character in startup_id.chars() {
        if matches!(character, ' ' | '"' | '\\') {
            message.push('\\');
        }
        message.push(character);
    }
    message.push('"');
    let mut bytes = message.into_bytes();
    bytes.push(0);
    bytes
        .chunks(PIECE_LEN)
        .map(|chunk| {
            let mut piece = [0; PIECE_LEN];
            piece[..chunk.len()].copy_from_slice(chunk);
            piece
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The message the receiver puts back together: the pieces joined, up to the first NUL.
    fn reassembled(pieces: &[[u8; PIECE_LEN]]) -> String {
        let joined: Vec<u8> = pieces.concat();
        let end = joined
            .iter()
            .position(|&byte| byte == 0)
            .expect("the message ends in a NUL");
        String::from_utf8(joined[..end].to_vec()).unwrap()
    }

    #[test]
    fn a_short_launch_id_fits_one_piece_padded_with_nuls() {
        let pieces = remove_message_pieces("ab");
        assert_eq!(pieces, [*b"remove: ID=\"ab\"\0\0\0\0\0"]);
    }

    #[test]
    fn a_launch_id_as_long_as_a_real_one_spans_pieces_and_reads_back_whole() {
        let startup_id = "xfce4-panel-1234-host-git-good_TIME5678901";
        let pieces = remove_message_pieces(startup_id);
        assert_eq!(pieces.len(), 3);
        assert_eq!(reassembled(&pieces), format!("remove: ID=\"{startup_id}\""));
    }

    #[test]
    fn a_message_that_fills_its_last_piece_gets_one_more_for_the_nul() {
        // `remove: ID=""` is 13 bytes, so a 7 byte ID fills the first piece exactly.
        let pieces = remove_message_pieces("1234567");
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[1], [0; PIECE_LEN]);
    }

    #[test]
    fn quotes_backslashes_and_spaces_in_a_launch_id_are_escaped() {
        let pieces = remove_message_pieces(r#"a "b"\c"#);
        assert_eq!(reassembled(&pieces), r#"remove: ID="a\ \"b\"\\c""#);
    }
}
