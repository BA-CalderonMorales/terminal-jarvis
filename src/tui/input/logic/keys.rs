//! Keys: decodes terminal bytes into semantic key events; escape soup is
//! swallowed whole, never leaked into the command line.

use super::structs::Key;
use std::io::{self, Read};

pub fn read_key() -> Option<Key> {
    if super::poll::watcher_active() {
        return super::poll::wait();
    }
    super::poll::take().or_else(read_stdin_key)
}

pub(crate) fn read_stdin_key() -> Option<Key> {
    if !super::readiness::wait_for_input() {
        return Some(Key::Resized);
    }
    let mut sin = super::raw_stdin::Stdin;
    let first = next_byte(&mut sin)?;
    if first == 0x1b {
        return super::escape::resolve_and_decode(first);
    }
    decode(&mut sin, first)
}

fn next_byte(sin: &mut impl Read) -> Option<u8> {
    if let Some(byte) = super::escape::pending() {
        return Some(byte);
    }
    let mut one = [0u8; 1];
    loop {
        break match sin.read(&mut one) {
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Ok(0) => None,
            Ok(_) => Some(one[0]),
            Err(_) => None,
        };
    }
}

pub(crate) fn decode(sin: &mut impl Read, first: u8) -> Option<Key> {
    let key = match first {
        0x03 => Key::Interrupt,
        0x04 => return None,
        b'\r' | b'\n' => Key::Enter,
        0x7f | 0x08 => Key::Backspace,
        0x15 => Key::ClearLine,
        b'\t' => Key::Char('\t'),
        0x01..=0x1a => Key::Ctrl((first + b'a' - 1) as char),
        0x1b => match (next_byte(sin), next_byte(sin)) {
            (Some(b'[' | b'O'), Some(last)) => csi(sin, last),
            _ => Key::Ignored,
        },
        0x20..=0x7e => Key::Char(first as char),
        lead @ 0xc2..=0xf4 => utf8(sin, lead),
        _ => Key::Ignored,
    };
    Some(key)
}

fn csi(sin: &mut impl Read, code: u8) -> Key {
    match code {
        b'A' => Key::Up,
        b'B' => Key::Down,
        b'C' => Key::Right,
        b'D' => Key::Left,
        b'H' => Key::Home,
        b'F' => Key::End,
        digit @ (b'1' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8') => match (digit, next_byte(sin)) {
            (b'1' | b'7', Some(b'~')) => Key::Home,
            (b'3', Some(b'~')) => Key::Delete,
            (b'4' | b'8', Some(b'~')) => Key::End,
            (b'5', Some(b'~')) => Key::PageUp,
            (b'6', Some(b'~')) => Key::PageDown,
            _ => Key::Ignored,
        },
        _ => Key::Ignored,
    }
}

fn utf8(sin: &mut impl Read, lead: u8) -> Key {
    let extra = match lead {
        0xc2..=0xdf => 1,
        0xe0..=0xef => 2,
        _ => 3,
    };
    let mut bytes = vec![lead];
    for _ in 0..extra {
        let Some(byte) = next_byte(sin) else {
            return Key::Ignored;
        };
        bytes.push(byte);
    }
    std::str::from_utf8(&bytes)
        .ok()
        .and_then(|t| t.chars().next())
        .map(Key::Char)
        .unwrap_or(Key::Ignored)
}
