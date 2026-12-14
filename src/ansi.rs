//! ANSI escape-sequence stripping.
//!
//! The output path needs the visible text without terminal control bytes: once
//! for `--no-color` output, and once more to measure how wide a coloured line
//! really is. This is a single left-to-right pass over the bytes with a fixed
//! bound on how far one sequence is scanned, so it is linear in the input
//! length and never backtracks. Bytes are copied through untouched, which
//! keeps multi-byte UTF-8 intact.

const ESC: u8 = 0x1b;
const BEL: u8 = 0x07;

/// Returns `input` with ANSI escape sequences removed.
///
/// Handles CSI (`ESC [ params final`, including the `?` and `>` private
/// parameter forms), OSC (`ESC ] ... BEL` and `ESC ] ... ESC \`), the short
/// escapes such as `ESC 7`, `ESC =` and `ESC ( B`, and an escape left
/// unterminated at the end of the input. Printable text is never removed.
pub(crate) fn strip(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut output = String::with_capacity(bytes.len());
    let mut copied = 0;
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] != ESC {
            index += 1;
            continue;
        }

        // ESC is ASCII, so scanning bytes only stops on a character boundary.
        output.push_str(&input[copied..index]);
        index = skip_escape(bytes, index);
        copied = index;
    }

    output.push_str(&input[copied..]);
    output
}

/// Returns the index just past the escape sequence that starts at `start`.
fn skip_escape(bytes: &[u8], start: usize) -> usize {
    let Some(&kind) = bytes.get(start + 1) else {
        // A lone ESC at the end of the input is an unterminated sequence.
        return bytes.len();
    };
    let mut index = start + 2;

    match kind {
        // CSI: parameter and intermediate bytes, then a final byte in @..~.
        b'[' => {
            while let Some(&byte) = bytes.get(index) {
                index += 1;
                if (b'@'..=b'~').contains(&byte) {
                    break;
                }
            }
            index
        }
        // OSC: a string terminated by BEL or by the ESC \ string terminator.
        b']' => {
            while let Some(&byte) = bytes.get(index) {
                index += 1;
                if byte == BEL {
                    break;
                }
                if byte == ESC {
                    if bytes.get(index) == Some(&b'\\') {
                        index += 1;
                    }
                    break;
                }
            }
            index
        }
        // Escapes that take a single designator byte, e.g. ESC ( B or ESC % G.
        b'(' | b')' | b'*' | b'+' | b'-' | b'.' | b'/' | b'#' | b'%' => {
            if bytes.get(index).is_some() {
                index += 1;
            }
            index
        }
        // Two-byte escapes such as ESC 7, ESC 8, ESC = and ESC M.
        _ => index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Inputs the old `\x1b\[[0-9;]*m` regex already stripped. Every expected
    /// value here was captured from that regex before the dependency was
    /// removed, so these pin "the replacement does the same thing".
    const SGR_FIXTURES: &[(&str, &str)] = &[
        ("\x1b[0m", ""),
        ("\x1b[m", ""),
        ("\x1b[1;31mred\x1b[0m plain", "red plain"),
        ("\x1b[38;5;208m256 colour\x1b[0m", "256 colour"),
        ("\x1b[1;38;2;255;100;0mtruecolour\x1b[0m", "truecolour"),
        ("\x1b[31m\x1b[32m\x1b[0m", ""),
        ("line1\n\x1b[31mline2\x1b[0m\n", "line1\nline2\n"),
        ("\x1b[35m👋🏽\x1b[0m ok", "👋🏽 ok"),
        ("no escapes at all", "no escapes at all"),
        (
            "tab\tsplit  double  space \x1b[1mbold\x1b[0m end",
            "tab\tsplit  double  space bold end",
        ),
    ];

    /// Sequences the old regex left in the output as visible garbage. These are
    /// what a piped terminal recording actually contains.
    const OTHER_FIXTURES: &[(&str, &str)] = &[
        ("\x1b[2K\x1b[1Aclear", "clear"),
        ("\x1b[?25lhidden\x1b[?25h", "hidden"),
        ("\x1b[>0cdevice", "device"),
        ("\x1b[?1049h alt \x1b[?1049l", " alt "),
        ("\x1b]0;window title\x07text", "text"),
        ("\x1b]8;;http://example.com\x1b\\link\x1b]8;;\x1b\\", "link"),
        ("\x1b(Bascii charset", "ascii charset"),
        ("\x1b7save\x1b8restore", "saverestore"),
        ("\x1b=appkeypad", "appkeypad"),
        ("\x1bc\x1bM ri", " ri"),
        ("trailing escape\x1b", "trailing escape"),
        ("unterminated csi\x1b[31", "unterminated csi"),
        (
            "mixed \x1b[1;31mred\x1b[0m and \x1b]2;t\x07 tail",
            "mixed red and  tail",
        ),
        ("\x1b[", ""),
        ("\x1b", ""),
    ];

    #[test]
    fn matches_the_captured_regex_output_for_sgr_sequences() {
        for (input, expected) in SGR_FIXTURES {
            assert_eq!(&strip(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn strips_csi_osc_and_short_escapes() {
        for (input, expected) in OTHER_FIXTURES {
            assert_eq!(&strip(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn keeps_multibyte_text_intact() {
        assert_eq!(strip("ürzṹ 日本語 \x1b[32m✓\x1b[0m ü"), "ürzṹ 日本語 ✓ ü");
        // Stripping never re-encodes, so a multi-byte run around escapes is
        // byte-identical to the input slice it came from.
        let input = "λ\x1b[1m→\x1b[0m漢";
        assert_eq!(strip(input).as_bytes(), "λ→漢".as_bytes());
    }

    #[test]
    fn keeps_control_whitespace() {
        assert_eq!(strip("\x1b[31ma\tb\r\nc\x1b[0m"), "a\tb\r\nc");
    }

    #[test]
    fn is_idempotent() {
        for (input, _) in SGR_FIXTURES.iter().chain(OTHER_FIXTURES) {
            let once = strip(input);
            assert_eq!(strip(&once), once, "input: {input:?}");
        }
    }

    #[test]
    fn scans_large_input_in_one_pass() {
        let unit = "\x1b[1;31mred\x1b[0m plain ü\x1b]0;t\x07 tail ";
        let expected_unit = "red plain ü tail ";
        let input: String = unit.repeat(20_000);
        let expected = expected_unit.repeat(20_000);

        let started = std::time::Instant::now();
        let stripped = strip(&input);
        let elapsed = started.elapsed();

        assert_eq!(stripped, expected);
        assert!(
            elapsed < std::time::Duration::from_secs(2),
            "stripping {} bytes took {elapsed:?}",
            input.len()
        );
    }
}
