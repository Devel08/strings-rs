use crate::args::Radix;
use std::io::{self, Read, Write};

// checks if a byte is printable
fn is_printable(b: u8) -> bool {
    (0x20..=0x7E).contains(&b) || b == 0x09
}

fn print_line<W: Write>(
    w: &mut W,
    offset: usize,
    s: &str,
    radix: Option<Radix>,
    file_name_flag: bool,
    file_name: &str,
) -> io::Result<()> {
    let formatted = match radix {
        Some(Radix::O) => format!("{:>7o} {}", offset, s),
        Some(Radix::D) => format!("{:>7} {}", offset, s),
        Some(Radix::X) => format!("{:>7x} {}", offset, s),
        None => s.to_string(),
    };

    let line = if file_name_flag {
        format!("{}: {}", file_name, formatted)
    } else {
        formatted
    };

    writeln!(w, "{}", line)
}

pub fn strings<R: Read, W: Write>(
    mut input: R,
    name: Option<&str>,
    n_len: usize,
    radix: Option<Radix>,
    file_name_flag: bool,
    mut output: W,
) -> Result<(), Box<dyn std::error::Error>> {
    if n_len == 0 {
        return Err("strings: minimum string length is too small: 0".into());
    }

    let mut buffer = [0u8; 4096];
    let mut current_string = Vec::new();
    let mut total_bytes_read: usize = 0;

    loop {
        let bytes_read = input
            .read(&mut buffer)
            .map_err(|e| format!("strings: '{}': {}", name.unwrap_or("stdin"), e))?;

        if bytes_read == 0 {
            break;
        }

        for (i, &b) in buffer[..bytes_read].iter().enumerate() {
            let current_byte_location = total_bytes_read + i;

            if is_printable(b) {
                current_string.push(b);
            } else {
                if current_string.len() >= n_len {
                    let string_start = current_byte_location - current_string.len();
                    let s = String::from_utf8_lossy(&current_string);
                    let file_name = name.unwrap_or("stdin");

                    print_line(
                        &mut output,
                        string_start,
                        &s,
                        radix,
                        file_name_flag,
                        file_name,
                    )?;
                }
                current_string.clear();
            }
        }

        total_bytes_read += bytes_read;
    }

    if current_string.len() >= n_len {
        let string_start = total_bytes_read - current_string.len();
        let s = String::from_utf8_lossy(&current_string);
        let file_name = name.unwrap_or("stdin");

        print_line(
            &mut output,
            string_start,
            &s,
            radix,
            file_name_flag,
            file_name,
        )?;
    }

    Ok(())
}
