use std::{env, fs};
fn take<'a>(b: &'a [u8], p: &mut usize, n: usize) -> Result<&'a [u8], String> {
    let end = p.checked_add(n).ok_or("overflow")?;
    if end > b.len() {
        return Err("Truncated MIDI data".into());
    }
    let v = &b[*p..end];
    *p = end;
    Ok(v)
}
fn variable(b: &[u8], p: &mut usize) -> Result<u32, String> {
    let mut n = 0;
    for _ in 0..4 {
        let v = take(b, p, 1)?[0];
        n = (n << 7) | (v & 127) as u32;
        if v < 128 {
            return Ok(n);
        }
    }
    Err("Invalid variable-length quantity".into())
}
fn inspect(b: &[u8]) -> Result<String, String> {
    let mut p = 0;
    if take(b, &mut p, 4)? != b"MThd" {
        return Err("Missing MIDI header".into());
    }
    let n = u32::from_be_bytes(take(b, &mut p, 4)?.try_into().unwrap()) as usize;
    if n < 6 {
        return Err("Short header".into());
    }
    let h = take(b, &mut p, n)?;
    let format = u16::from_be_bytes([h[0], h[1]]);
    if format > 2 {
        return Err("Unsupported format".into());
    }
    let tracks = u16::from_be_bytes([h[2], h[3]]);
    let division = u16::from_be_bytes([h[4], h[5]]);
    if tracks == 0 || (format == 0 && tracks != 1) || division == 0 {
        return Err("Invalid track count or division".into());
    }
    let mut out = format!(
        "Format: {format}\nTracks: {tracks}\nDivision: {division} (high bit means SMPTE)\n"
    );
    for track in 0..tracks {
        if take(b, &mut p, 4)? != b"MTrk" {
            return Err("Missing track chunk".into());
        }
        let n = u32::from_be_bytes(take(b, &mut p, 4)?.try_into().unwrap()) as usize;
        let t = take(b, &mut p, n)?;
        let (mut q, mut tick, mut running, mut notes) = (0, 0u64, 0u8, 0usize);
        let mut channels = std::collections::BTreeMap::new();
        while q < t.len() {
            tick += variable(t, &mut q)? as u64;
            let peek = *t.get(q).ok_or("Missing event")?;
            let status = if peek >= 128 {
                q += 1;
                peek
            } else {
                if running == 0 {
                    return Err("Running status before channel status".into());
                }
                running
            };
            match status {
                0xff => {
                    running = 0;
                    let kind = take(t, &mut q, 1)?[0];
                    let n = variable(t, &mut q)? as usize;
                    let data = take(t, &mut q, n)?;
                    if kind == 3 {
                        out += &format!(
                            "Track {} name: {}\n",
                            track + 1,
                            String::from_utf8_lossy(data)
                        )
                    }
                    if kind == 0x51 {
                        if n != 3 {
                            return Err("Tempo requires three bytes".into());
                        }
                        let us =
                            ((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32;
                        if us == 0 {
                            return Err("Zero tempo".into());
                        }
                        out += &format!(
                            "Tempo at tick {tick}: {:.2} BPM\n",
                            60_000_000.0 / us as f64
                        )
                    }
                }
                0xf0 | 0xf7 => {
                    running = 0;
                    let n = variable(t, &mut q)? as usize;
                    take(t, &mut q, n)?;
                }
                0x80..=0xef => {
                    running = status;
                    let n = if status & 0xe0 == 0xc0 { 1 } else { 2 };
                    let data = take(t, &mut q, n)?;
                    if data.iter().any(|v| *v > 127) {
                        return Err("Invalid channel data".into());
                    }
                    if status & 0xf0 == 0x90 && data[1] > 0 {
                        notes += 1;
                        *channels.entry((status & 15) + 1).or_insert(0usize) += 1
                    }
                }
                _ => return Err("Unsupported MIDI system event".into()),
            }
        }
        out += &format!(
            "Track {}: {notes} note-on events, {tick} ticks\n",
            track + 1
        );
        for (channel, count) in channels {
            out += &format!("  Channel {channel}: {count} note-ons\n")
        }
    }
    Ok(out)
}
fn main() {
    let a: Vec<String> = env::args().collect();
    if a.len() != 2 {
        eprintln!("Usage: midi-file-inspector file.mid");
        std::process::exit(2)
    }
    match fs::read(&a[1])
        .map_err(|e| e.to_string())
        .and_then(|b| inspect(&b))
    {
        Ok(v) => print!("{v}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_running_status() {
        let mut b = b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk\0\0\0\x0b".to_vec();
        b.extend([0, 0x90, 60, 100, 1, 62, 90, 0, 0xff, 0x2f, 0]);
        assert!(inspect(&b).unwrap().contains("2 note-on"));
        assert!(inspect(&b).unwrap().contains("Channel 1: 2"));
        b.pop();
        assert!(inspect(&b).is_err());
    }
    #[test]
    fn rejects_bad_header() {
        assert!(inspect(b"not midi").is_err());
    }
}

#[test]
fn review_cases() {
    assert!(inspect(b"MThd\0\0\0\x06\0\0\0\0\0\0").is_err());
}
