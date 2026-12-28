// SPDX-License-Identifier: MIT
//! The files attached to a PDF, found without building its structure.
//!
//! A PDF from somebody else can be made to take far more memory than its size: its objects may be packed, and unpack to
//! a thousand times as much. An attached file is a stream, and a stream is never packed into another one (ISO 32000-1,
//! 7.5.7): it stands in the file as it is. So the file is gone through once, from its start to its end, and nothing is
//! unpacked but the attached files, up to a limit.

use lopdf::{DecompressError, Dictionary, Error, Object, ObjectId, Stream};
use std::collections::BTreeMap;

/// The most one attached file may unpack to: 16 MiB. An invoice of ten thousand lines takes less.
pub(crate) const MAX_FILE: usize = 16 << 20;
/// The most the dictionary of an attached file may take; it says little more than its kind, size and dates.
const MAX_DICTIONARY: usize = 64 << 10;
/// The most filters one after the other; each may unpack up to the limit.
const MAX_FILTERS: usize = 4;

/// An attached file as it stands in the PDF.
#[derive(Debug)]
pub(crate) struct Attached<'a> {
    dictionary: Dictionary,
    /// Its bytes, packed as they are.
    pub(crate) packed: &'a [u8],
}

impl Attached<'_> {
    /// The file, if it has at most `limit` bytes; as it stands where it cannot be unpacked.
    pub(crate) fn unpack(&self, limit: usize) -> Result<Vec<u8>, String> {
        let too_large = || "the attached files are too large".to_owned();
        let stream = Stream::new(self.dictionary.clone(), self.packed.to_vec());
        match stream.decompressed_content_with_limit(limit) {
            Ok(content) => Ok(content),
            Err(Error::Decompress(DecompressError::MemoryLimitExceeded { .. })) => Err(too_large()),
            Err(_) if self.packed.len() > limit => Err(too_large()),
            Err(_) => Ok(stream.content),
        }
    }
}

/// The attached files of a PDF in the order of their numbers, each in its last version.
pub(crate) fn attached(pdf: &[u8]) -> Vec<Attached<'_>> {
    let mut files: BTreeMap<ObjectId, Attached<'_>> = BTreeMap::new();
    let mut at = 0;
    while let Some(found) = find(&pdf[at..], b"obj") {
        let start = at + found;
        at = start + 3;
        let Some(id) = number_before(&pdf[..start]) else { continue };
        // A later version of the object takes the place of the earlier one, whatever it is.
        files.remove(&id);
        let mut reader = Reader { bytes: &pdf[..pdf.len().min(at + MAX_DICTIONARY)], at };
        let dictionary = reader.stream_dictionary();
        // What was gone through is not gone through again: the time grows with the file, no faster.
        at = reader.at;
        let Some((dictionary, length)) = dictionary else { continue };
        let Some(content) = content_start(pdf, at) else { continue };
        let Some(end) = content_end(pdf, content, length) else { break };
        at = end;
        let is_attached = dictionary.get(b"Type").and_then(Object::as_name).is_ok_and(|kind| kind == b"EmbeddedFile");
        if is_attached {
            files.insert(id, Attached { dictionary, packed: &pdf[content..end] });
        }
    }
    files.into_values().collect()
}

fn find(bytes: &[u8], what: &[u8]) -> Option<usize> {
    bytes.windows(what.len()).position(|w| w == what)
}

fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | b'\t' | b'\n' | 0x0c | b'\r' | b' ')
}

fn is_delimiter(byte: u8) -> bool {
    matches!(byte, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

/// The number and the generation of an object, which stand before `obj`: `12 0 obj`.
fn number_before(bytes: &[u8]) -> Option<ObjectId> {
    fn last_number(bytes: &[u8]) -> Option<(&[u8], &str)> {
        let digits = bytes.iter().rev().take(11).take_while(|b| b.is_ascii_digit()).count();
        let (rest, number) = bytes.split_at(bytes.len() - digits);
        Some((rest, std::str::from_utf8(number).ok()?))
    }
    fn without_space(bytes: &[u8]) -> &[u8] {
        let spaces = bytes.iter().rev().take(16).take_while(|b| is_space(**b)).count();
        &bytes[..bytes.len() - spaces]
    }
    let (rest, generation) = last_number(without_space(bytes))?;
    let before = without_space(rest);
    if before.len() == rest.len() {
        return None;
    }
    let (_, number) = last_number(before)?;
    Some((number.parse().ok()?, generation.parse().ok()?))
}

/// Where the bytes of a stream start, after its dictionary: `stream` and the end of the line.
fn content_start(pdf: &[u8], after: usize) -> Option<usize> {
    // A comment may stand between them, but none so long that going through it again and again takes time.
    let mut reader = Reader { bytes: &pdf[..pdf.len().min(after + 256)], at: after };
    reader.skip_space();
    let rest = pdf[reader.at..].strip_prefix(b"stream")?;
    let line_end = if rest.starts_with(b"\r\n") { 2 } else { usize::from(matches!(rest.first(), Some(b'\n' | b'\r'))) };
    Some(reader.at + b"stream".len() + line_end)
}

/// Where they end: after the length the dictionary says if `endstream` follows there, and else before the next one.
fn content_end(pdf: &[u8], start: usize, length: Option<usize>) -> Option<usize> {
    let said = length.and_then(|length| start.checked_add(length)).filter(|&end| {
        pdf.get(end..).is_some_and(|rest| {
            let spaces = rest.iter().take(4).take_while(|b| is_space(**b)).count();
            rest[spaces..].starts_with(b"endstream")
        })
    });
    said.or_else(|| {
        let content = &pdf[start..start + find(&pdf[start..], b"endstream")?];
        let content = content.strip_suffix(b"\n").unwrap_or(content);
        Some(start + content.strip_suffix(b"\r").unwrap_or(content).len())
    })
}

/// Goes through the syntax of a PDF and keeps only what unpacking a stream needs.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn takes(&mut self, what: &[u8]) -> bool {
        let there = self.bytes[self.at..].starts_with(what);
        self.at += if there { what.len() } else { 0 };
        there
    }

    /// Past white space and comments.
    fn skip_space(&mut self) {
        while let Some(byte) = self.peek() {
            if byte == b'%' {
                while self.peek().is_some_and(|b| !matches!(b, b'\n' | b'\r')) {
                    self.at += 1;
                }
            } else if is_space(byte) {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    /// A name after its `/`, with what is written as `#` and two digits.
    fn name(&mut self) -> Vec<u8> {
        let mut name = Vec::new();
        while let Some(byte) = self.peek().filter(|b| !is_space(*b) && !is_delimiter(*b)) {
            self.at += 1;
            let code = self.bytes.get(self.at..self.at + 2).filter(|_| byte == b'#');
            let code = code.and_then(|c| std::str::from_utf8(c).ok()).and_then(|c| u8::from_str_radix(c, 16).ok());
            self.at += if code.is_some() { 2 } else { 0 };
            name.push(code.unwrap_or(byte));
        }
        name
    }

    /// A number or a word such as `true`.
    fn word(&mut self) -> &[u8] {
        let start = self.at;
        while self.peek().is_some_and(|b| !is_space(b) && !is_delimiter(b)) {
            self.at += 1;
        }
        &self.bytes[start..self.at]
    }

    fn number<T: std::str::FromStr>(&mut self) -> Option<T> {
        std::str::from_utf8(self.word()).ok()?.parse().ok()
    }

    /// Past one token; whether it opened (1) or closed (-1) an array or a dictionary. `None` at the end.
    fn skip_token(&mut self) -> Option<i32> {
        self.skip_space();
        let byte = self.peek()?;
        if self.takes(b"<<") {
            return Some(1);
        }
        if self.takes(b">>") {
            return Some(-1);
        }
        match byte {
            b'(' => {
                let mut open = 0;
                loop {
                    let byte = self.peek()?;
                    self.at += 1;
                    match byte {
                        b'\\' => self.at = self.bytes.len().min(self.at + 1),
                        b'(' => open += 1,
                        b')' if open == 1 => break,
                        b')' => open -= 1,
                        _ => {}
                    }
                }
            }
            b'<' => {
                while self.peek()? != b'>' {
                    self.at += 1;
                }
                self.at += 1;
            }
            b'/' => {
                self.at += 1;
                self.name();
            }
            _ if is_delimiter(byte) => self.at += 1,
            _ => {
                self.word();
            }
        }
        Some(match byte {
            b'[' => 1,
            b']' => -1,
            _ => 0,
        })
    }

    /// Past one value, with all that is in it.
    fn skip_value(&mut self) -> Option<()> {
        let mut depth = 0;
        loop {
            depth += self.skip_token()?;
            if depth <= 0 {
                return Some(());
            }
        }
    }

    /// The names of the filters: one, or an array.
    fn filters(&mut self) -> Option<Object> {
        let many = self.takes(b"[");
        let mut names = Vec::new();
        loop {
            self.skip_space();
            if many && self.takes(b"]") {
                break;
            }
            if !self.takes(b"/") || names.len() == MAX_FILTERS {
                return None;
            }
            names.push(Object::Name(self.name()));
            if !many {
                break;
            }
        }
        Some(Object::Array(names))
    }

    /// The numbers in the parameters of a filter; those of several filters in an array are left out, as `lopdf` does.
    fn parameters(&mut self) -> Option<Dictionary> {
        let mut parameters = Dictionary::new();
        self.entries(|reader, key| {
            let start = reader.at;
            if let Some(number) = reader.number::<i64>() {
                parameters.set(key, number);
                return Some(());
            }
            reader.at = start;
            reader.skip_value()
        })?;
        Some(parameters)
    }

    /// Each key of a dictionary with the reader before its value.
    fn entries(&mut self, mut value: impl FnMut(&mut Self, Vec<u8>) -> Option<()>) -> Option<()> {
        self.skip_space();
        if !self.takes(b"<<") {
            return None;
        }
        loop {
            self.skip_space();
            if self.takes(b">>") {
                return Some(());
            }
            if !self.takes(b"/") {
                // What is no key: the generation and the `R` of a reference.
                if self.word().is_empty() {
                    return None;
                }
                continue;
            }
            let key = self.name();
            self.skip_space();
            value(self, key)?;
        }
    }

    /// What of the dictionary of a stream matters here, and the length it says if it says it itself.
    fn stream_dictionary(&mut self) -> Option<(Dictionary, Option<usize>)> {
        let mut dictionary = Dictionary::new();
        let mut length = None;
        self.entries(|reader, key| {
            match key.as_slice() {
                b"Type" if reader.takes(b"/") => dictionary.set("Type", Object::Name(reader.name())),
                b"Filter" => dictionary.set("Filter", reader.filters()?),
                b"DecodeParms" if reader.bytes[reader.at..].starts_with(b"<<") => {
                    dictionary.set("DecodeParms", reader.parameters()?);
                }
                b"Length" => length = reader.number(),
                _ => reader.skip_value()?,
            }
            Some(())
        })?;
        Some((dictionary, length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(pdf: &[u8]) -> Vec<Result<Vec<u8>, String>> {
        attached(pdf).iter().map(|file| file.unpack(MAX_FILE)).collect()
    }

    fn text(files: &[Result<Vec<u8>, String>]) -> Vec<&str> {
        files.iter().map(|file| std::str::from_utf8(file.as_ref().unwrap()).unwrap()).collect()
    }

    #[test]
    fn finds_what_is_attached() {
        let pdf = b"%PDF-1.7\n1 0 obj\n<</Type/Catalog/Names<</A[(1 0 obj \\) (x)) <3e3e>]>>>>\nendobj\n\
            7 0 obj <</Length 5 0 R /Type /Embedded#46ile % note >>\n/Params <</Size 3 /ModDate (D:2026)>> >> stream\r\nseven\r\nendstream endobj\n\
            3 0 obj<</Type/EmbeddedFile/Length 14>>stream\nan endstream x\nendstream\nendobj\n\
            4 0 obj<</Type/XObject/Length 3>>stream\nabc\nendstream\nendobj";
        assert_eq!(text(&files(pdf)), ["an endstream x", "seven"]);
    }

    #[test]
    fn the_last_version_counts() {
        let pdf = b"%PDF-1.7\n3 0 obj<</Type/EmbeddedFile/Length 3>>stream\nold\nendstream\nendobj\n\
            4 0 obj<</Type/EmbeddedFile/Length 4>>stream\ngone\nendstream\nendobj\n\
            3 0 obj<</Type/EmbeddedFile/Length 3>>stream\nnew\nendstream\nendobj\n4 0 obj null endobj";
        assert_eq!(text(&files(pdf)), ["new"]);
    }

    #[test]
    fn a_length_that_is_wrong_does_no_harm() {
        for length in ["2", "99999", "18446744073709551615", "-1", "x"] {
            let pdf =
                format!("%PDF-1.7\n3 0 obj<</Type/EmbeddedFile/Length {length}>>stream\nfive5\nendstream\nendobj");
            assert_eq!(text(&files(pdf.as_bytes())), ["five5"], "{length}");
        }
    }

    #[test]
    fn unpacks_up_to_the_limit_only() {
        let packed = |size: usize| {
            let mut stream = Stream::new(Dictionary::new(), vec![b' '; size]);
            stream.compress().unwrap();
            let head = format!(
                "%PDF-1.7\n3 0 obj<</Type/EmbeddedFile/Filter[/FlateDecode]/Length {}>>stream\n",
                stream.content.len()
            );
            [head.as_bytes(), &stream.content, b"\nendstream\nendobj"].concat()
        };
        assert_eq!(files(&packed(MAX_FILE))[0].as_ref().unwrap().len(), MAX_FILE);
        assert!(files(&packed(MAX_FILE + 1))[0].is_err());
    }

    /// The time grows with the file and no faster, whatever is begun again and again and never ended.
    #[test]
    fn time_grows_with_the_file() {
        let begun = [
            "1 0 obj<<(",
            "1 0 obj<<>>%",
            "1 0 obj<<>>stream ",
            "1 0 obj<<<",
            "1 0 obj<</A[",
            "1 0 obj%",
            "obj",
            "1 0 obj<</Type/EmbeddedFile>>stream endstream",
        ];
        for part in begun {
            let start = std::time::Instant::now();
            attached(part.repeat(4_000_000 / part.len()).as_bytes());
            assert!(start.elapsed().as_secs() < 20, "{part}: {:?}", start.elapsed());
        }
    }

    /// Whatever is cut off or damaged is read or left out, and never ends the program.
    #[test]
    fn damaged_files_do_no_harm() {
        let pdf = b"%PDF-1.7\n3 0 obj<</Type/EmbeddedFile/Filter[/FlateDecode/A#4]/DecodeParms<</Columns 4/X[1 2]>>\
            /Params<</A(\\()/B<00>>>/Length 9 0 R>>stream\r\nabc\r\nendstream\nendobj\n4 0 obj<</Type/EmbeddedFile>>stream\nx\nendstream";
        for end in 0..=pdf.len() {
            files(&pdf[..end]);
            files(&pdf[end..]);
        }
        for at in 0..pdf.len() {
            for byte in *b"()<>[]/%# \\0\xff" {
                let mut damaged = pdf.to_vec();
                damaged[at] = byte;
                files(&damaged);
            }
        }
    }
}
