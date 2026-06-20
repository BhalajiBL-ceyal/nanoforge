// editor.rs — Arduino/C++ syntax highlighting via egui LayoutJob.
// Provides a tokenizer that colors keywords, types, functions, strings,
// comments, numbers, and preprocessor directives.

use eframe::egui;
use egui::text::LayoutJob;
use std::sync::Arc;

// ── Color palette (One Dark inspired) ────────────────────────────────────────

const C_DEFAULT: egui::Color32 = egui::Color32::from_rgb(171, 178, 191);
const C_KEYWORD: egui::Color32 = egui::Color32::from_rgb(198, 120, 221);
const C_TYPE: egui::Color32 = egui::Color32::from_rgb(86, 182, 194);
const C_STRING: egui::Color32 = egui::Color32::from_rgb(152, 195, 121);
const C_COMMENT: egui::Color32 = egui::Color32::from_rgb(92, 99, 112);
const C_NUMBER: egui::Color32 = egui::Color32::from_rgb(209, 154, 102);
const C_FUNCTION: egui::Color32 = egui::Color32::from_rgb(97, 175, 239);
const C_PREPROC: egui::Color32 = egui::Color32::from_rgb(224, 108, 117);
const C_CONSTANT: egui::Color32 = egui::Color32::from_rgb(229, 192, 123);

// ── Word lists ───────────────────────────────────────────────────────────────

const KEYWORDS: &[&str] = &[
    "break", "case", "class", "const", "continue", "default", "do", "else",
    "enum", "extern", "for", "goto", "if", "namespace", "new", "delete",
    "private", "protected", "public", "return", "sizeof", "static", "struct",
    "switch", "template", "typedef", "typename", "union", "using", "virtual",
    "volatile", "while",
];

const TYPES: &[&str] = &[
    "auto", "bool", "byte", "char", "double", "float", "int", "long",
    "short", "signed", "size_t", "String", "uint8_t", "int8_t", "uint16_t",
    "int16_t", "uint32_t", "int32_t", "unsigned", "void", "word",
];

const ARDUINO_FNS: &[&str] = &[
    "analogRead", "analogWrite", "attachInterrupt", "begin", "available",
    "constrain", "cos", "delay", "delayMicroseconds", "detachInterrupt",
    "digitalRead", "digitalWrite", "end", "flush", "loop", "map", "max",
    "micros", "millis", "min", "noTone", "pinMode", "pow", "print",
    "println", "pulseIn", "random", "randomSeed", "read", "Serial",
    "setup", "shiftIn", "shiftOut", "sin", "SPI", "sqrt", "tan",
    "tone", "Wire", "write",
];

const CONSTANTS: &[&str] = &[
    "A0", "A1", "A2", "A3", "A4", "A5", "false", "HIGH", "INPUT",
    "INPUT_PULLUP", "LED_BUILTIN", "LOW", "nullptr", "OUTPUT", "true",
];

// ── Public API ───────────────────────────────────────────────────────────────

/// Create a syntax-highlighted `LayoutJob` for Arduino/C++ code.
pub fn highlight(text: &str, font_id: egui::FontId, wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;

    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut i: usize = 0;

    while i < len {
        let ch = bytes[i];

        // ── Line comment ─────────────────────────────────────────────────
        if ch == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            let end = memchr_newline(bytes, i).unwrap_or(len);
            push(&mut job, &text[i..end], C_COMMENT, &font_id);
            i = end;
            continue;
        }

        // ── Block comment ────────────────────────────────────────────────
        if ch == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let end = find_block_end(bytes, i + 2);
            push(&mut job, &text[i..end], C_COMMENT, &font_id);
            i = end;
            continue;
        }

        // ── Preprocessor directive ───────────────────────────────────────
        if ch == b'#' && is_line_start(bytes, i) {
            let end = memchr_newline(bytes, i).unwrap_or(len);
            push(&mut job, &text[i..end], C_PREPROC, &font_id);
            i = end;
            continue;
        }

        // ── String literal ───────────────────────────────────────────────
        if ch == b'"' {
            let end = find_str_end(bytes, i + 1, b'"');
            push(&mut job, &text[i..end], C_STRING, &font_id);
            i = end;
            continue;
        }

        // ── Char literal ─────────────────────────────────────────────────
        if ch == b'\'' {
            let end = find_str_end(bytes, i + 1, b'\'');
            push(&mut job, &text[i..end], C_STRING, &font_id);
            i = end;
            continue;
        }

        // ── Number ───────────────────────────────────────────────────────
        if ch.is_ascii_digit()
            || (ch == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit())
        {
            let end = scan_number(bytes, i);
            push(&mut job, &text[i..end], C_NUMBER, &font_id);
            i = end;
            continue;
        }

        // ── Identifier / keyword ─────────────────────────────────────────
        if is_ident_start(ch) {
            let end = scan_ident(bytes, i);
            let word = &text[i..end];
            let color = if TYPES.contains(&word) {
                C_TYPE
            } else if KEYWORDS.contains(&word) {
                C_KEYWORD
            } else if ARDUINO_FNS.contains(&word) {
                C_FUNCTION
            } else if CONSTANTS.contains(&word) {
                C_CONSTANT
            } else {
                C_DEFAULT
            };
            push(&mut job, word, color, &font_id);
            i = end;
            continue;
        }

        // ── Default (whitespace, operators, etc.) ────────────────────────
        let start = i;
        i += 1;
        // Batch consecutive default chars
        while i < len
            && !is_ident_start(bytes[i])
            && !bytes[i].is_ascii_digit()
            && bytes[i] != b'/'
            && bytes[i] != b'#'
            && bytes[i] != b'"'
            && bytes[i] != b'\''
            && bytes[i] != b'.'
        {
            i += 1;
        }
        push(&mut job, &text[start..i], C_DEFAULT, &font_id);
    }

    job
}

/// Create the layouter closure for use with `TextEdit::layouter()`.
pub fn arduino_layouter(
    ui: &egui::Ui,
    text: &str,
    wrap_width: f32,
    font_size: f32,
) -> Arc<egui::epaint::Galley> {
    let job = highlight(text, egui::FontId::monospace(font_size), wrap_width);
    ui.fonts(|f| f.layout_job(job))
}

// ── Helpers ──────────────────────────────────────────────────────────────────

fn push(job: &mut LayoutJob, text: &str, color: egui::Color32, font_id: &egui::FontId) {
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: font_id.clone(),
            color,
            ..Default::default()
        },
    );
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn scan_ident(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
        i += 1;
    }
    i
}

fn scan_number(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    let len = bytes.len();
    // Hex: 0x...
    if i + 1 < len && bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
        i += 2;
        while i < len && bytes[i].is_ascii_hexdigit() {
            i += 1;
        }
        return i;
    }
    // Decimal / float
    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
        i += 1;
    }
    // Suffix: f, F, L, U, etc.
    while i < len && matches!(bytes[i], b'f' | b'F' | b'L' | b'l' | b'U' | b'u') {
        i += 1;
    }
    i
}

fn memchr_newline(bytes: &[u8], start: usize) -> Option<usize> {
    bytes[start..].iter().position(|&b| b == b'\n').map(|p| start + p)
}

fn is_line_start(bytes: &[u8], pos: usize) -> bool {
    if pos == 0 {
        return true;
    }
    // Walk backwards past whitespace
    let mut j = pos - 1;
    loop {
        if bytes[j] == b'\n' {
            return true;
        }
        if bytes[j] != b' ' && bytes[j] != b'\t' {
            return false;
        }
        if j == 0 {
            return true;
        }
        j -= 1;
    }
}

fn find_str_end(bytes: &[u8], start: usize, delim: u8) -> usize {
    let mut i = start;
    while i < bytes.len() {
        if bytes[i] == delim && (i == start || bytes[i - 1] != b'\\') {
            return i + 1;
        }
        if bytes[i] == b'\n' {
            return i;
        }
        i += 1;
    }
    bytes.len()
}

fn find_block_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    while i + 1 < bytes.len() {
        if bytes[i] == b'*' && bytes[i + 1] == b'/' {
            return i + 2;
        }
        i += 1;
    }
    bytes.len()
}
