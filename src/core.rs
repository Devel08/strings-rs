use crate::args::{Encoding, Radix};
use std::io::{self, Read, Write};

fn unit_size(encoding: Encoding) -> usize {
    match encoding {
        Encoding::SevenBit | Encoding::EightBit => 1,
        Encoding::U16Big | Encoding::U16Little => 2,
        Encoding::U32Big | Encoding::U32Little => 4,
    }
}

fn decode_unit(bytes: &[u8], encoding: Encoding) -> u32 {
    match encoding {
        Encoding::SevenBit | Encoding::EightBit => bytes[0] as u32,
        Encoding::U16Little => u16::from_le_bytes([bytes[0], bytes[1]]) as u32,
        Encoding::U16Big => u16::from_be_bytes([bytes[0], bytes[1]]) as u32,
        Encoding::U32Little => u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        Encoding::U32Big => u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
    }
}

// checks if a decoded character is printable
fn is_printable(unit: u32, encoding: Encoding, include_all_whitespace: bool) -> bool {
    (0x20..=0x7E).contains(&unit)
        || (matches!(encoding, Encoding::EightBit) && (0x80..=0xFF).contains(&unit))
        || unit == 0x09
        || (include_all_whitespace && (0x09..=0x0D).contains(&unit))
}

fn print_line<W: Write>(
    w: &mut W,
    offset: usize,
    s: &[u8],
    radix: Option<Radix>,
    file_name_flag: bool,
    file_name: &str,
    output_separator: &[u8],
) -> io::Result<()> {
    if file_name_flag {
        write!(w, "{}: ", file_name)?;
    }

    match radix {
        Some(Radix::O) => write!(w, "{:>7o} ", offset)?,
        Some(Radix::D) => write!(w, "{:>7} ", offset)?,
        Some(Radix::X) => write!(w, "{:>7x} ", offset)?,
        None => {}
    }

    w.write_all(s)?;
    w.write_all(output_separator)
}

pub fn strings<R: Read, W: Write>(
    mut input: R,
    name: Option<&str>,
    n_len: usize,
    radix: Option<Radix>,
    file_name_flag: bool,
    include_all_whitespace: bool,
    encoding: Encoding,
    output_separator: &[u8],
    mut output: W,
) -> Result<(), Box<dyn std::error::Error>> {
    if n_len == 0 {
        return Err("strings: minimum string length is too small: 0".into());
    }

    let display_name = name.unwrap_or("{standard input}");
    let unit_size = unit_size(encoding);
    let mut read_buffer = [0u8; 4096];
    let mut pending: Vec<u8> = Vec::with_capacity(4096);
    let mut pending_start: usize = 0;
    let mut current_string: Vec<u8> = Vec::new();
    let mut string_start: usize = 0;

    loop {
        let bytes_read = input
            .read(&mut read_buffer)
            .map_err(|e| format!("strings: '{}': {}", display_name, e))?;

        if bytes_read > 0 {
            pending.extend_from_slice(&read_buffer[..bytes_read]);
        }

        let mut pos = 0;
        while pos + unit_size <= pending.len() {
            let unit = decode_unit(&pending[pos..pos + unit_size], encoding);

            if is_printable(unit, encoding, include_all_whitespace) {
                if current_string.is_empty() {
                    string_start = pending_start + pos;
                }
                current_string.push(unit as u8);
                pos += unit_size;
            } else {
                if current_string.len() >= n_len {
                    print_line(
                        &mut output,
                        string_start,
                        &current_string,
                        radix,
                        file_name_flag,
                        display_name,
                        output_separator,
                    )?;
                }
                current_string.clear();
                pos += 1;
            }
        }

        if pos > 0 {
            pending.drain(..pos);
            pending_start += pos;
        }

        if bytes_read == 0 {
            break;
        }
    }

    if current_string.len() >= n_len {
        print_line(
            &mut output,
            string_start,
            &current_string,
            radix,
            file_name_flag,
            display_name,
            output_separator,
        )?;
    }

    Ok(())
}
