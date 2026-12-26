//! Liest einen Shoutcast/Icecast-Stream und trennt die eingestreuten Titelinfos ab.
use std::io::{self, Read};

pub struct IcyReader<R, F: FnMut(String)> {
    inner: R,
    interval: usize,
    left: usize,
    on_title: F,
}

impl<R: Read, F: FnMut(String)> IcyReader<R, F> {
    /// `interval` = Wert des Headers `icy-metaint`, 0 wenn der Server keinen sendet.
    pub fn new(inner: R, interval: usize, on_title: F) -> Self {
        Self { inner, interval, left: interval, on_title }
    }

    fn read_meta(&mut self) -> io::Result<()> {
        let mut len = [0u8; 1];
        self.inner.read_exact(&mut len)?;
        let mut block = vec![0u8; len[0] as usize * 16];
        self.inner.read_exact(&mut block)?;
        if let Some(title) = stream_title(&block) {
            (self.on_title)(title);
        }
        Ok(())
    }
}

impl<R: Read, F: FnMut(String)> Read for IcyReader<R, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.interval == 0 {
            return self.inner.read(buf);
        }
        if self.left == 0 {
            self.read_meta()?;
            self.left = self.interval;
        }
        let max = buf.len().min(self.left);
        let n = self.inner.read(&mut buf[..max])?;
        self.left -= n;
        Ok(n)
    }
}

fn stream_title(block: &[u8]) -> Option<String> {
    let text = match std::str::from_utf8(block) {
        Ok(s) => s.to_string(),
        // ältere Server senden Latin-1
        Err(_) => block.iter().map(|&b| b as char).collect(),
    };
    let start = text.find("StreamTitle='")? + "StreamTitle='".len();
    let rest = &text[start..];
    let end = rest.find("';").or_else(|| rest.rfind('\''))?;
    Some(rest[..end].trim().to_string()).filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_metadata_and_reports_title() {
        let mut meta = b"StreamTitle='Artist - Don't Stop';".to_vec();
        meta.resize(48, 0);
        let mut data = b"abcd".to_vec();
        data.push(3);
        data.extend(&meta);
        data.extend(b"efgh");
        data.push(0);
        data.extend(b"ij");
        let mut titles = Vec::new();
        let mut out = Vec::new();
        IcyReader::new(&data[..], 4, |t| titles.push(t)).read_to_end(&mut out).unwrap();
        assert_eq!(out, b"abcdefghij");
        assert_eq!(titles, ["Artist - Don't Stop"]);
    }
}
