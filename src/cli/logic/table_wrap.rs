use super::super::width::{character_width, display_width as width};

pub(super) fn wrap(value: &str, limit: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for part in value.split('\n') {
        let start = lines.len();
        let mut line = String::new();
        for token in part.split_whitespace() {
            let segments = segments(token);
            for (index, segment) in segments.iter().enumerate() {
                if width(segment) > limit {
                    if !line.is_empty() {
                        lines.push(std::mem::take(&mut line));
                    }
                    chunks(segment, limit, &mut lines);
                    continue;
                }
                let glued = index > 0 && width(&line) + width(segment) <= limit;
                let spaced =
                    index == 0 && !line.is_empty() && width(&line) + 1 + width(segment) <= limit;
                if glued {
                    line.push_str(segment);
                } else if spaced {
                    line.push(' ');
                    line.push_str(segment);
                } else if line.is_empty() {
                    line = segment.clone();
                } else {
                    lines.push(std::mem::take(&mut line));
                    line = segment.to_string();
                }
            }
        }
        if !line.is_empty() {
            lines.push(line);
        } else if start == lines.len() {
            lines.push(String::new());
        }
    }
    lines
}

pub(super) fn segments(token: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut run = String::new();
    let mut chars = token.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\x1b' && chars.peek() == Some(&'[') {
            push_csi(&mut run, &mut chars);
            continue;
        }
        run.push(character);
        if breakable(character) {
            segments.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        segments.push(run);
    }
    segments
}

fn push_csi(buf: &mut String, chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    buf.push_str("\x1b[");
    chars.next();
    for next in chars.by_ref() {
        buf.push(next);
        if ('\x40'..='\x7e').contains(&next) {
            break;
        }
    }
}

fn breakable(c: char) -> bool {
    "/.,:;-_=\\@+".contains(c)
}

fn chunks(word: &str, limit: usize, lines: &mut Vec<String>) {
    let mut chunk = String::new();
    let mut chars = word.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\x1b' && chars.peek() == Some(&'[') {
            push_csi(&mut chunk, &mut chars);
            continue;
        }
        let cw = character_width(character);
        if !chunk.is_empty() && cw > 0 && width(&chunk) + cw > limit {
            lines.push(std::mem::take(&mut chunk));
        }
        chunk.push(character);
    }
    if !chunk.is_empty() {
        lines.push(chunk);
    }
}

#[cfg(test)]
#[path = "../tests/table_wrap_test.rs"]
mod tests;
