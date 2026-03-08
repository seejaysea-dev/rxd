use clap::Parser;
use std::io::Read;

mod args;

use crate::args::RxdArgs;

#[repr(i32)]
enum ExitCode {
    Ok = 0,
    FileReadError = 1,
}

const OFFSET: usize = 0x10;

fn main() {
    let args = RxdArgs::parse();

    let mut file = match std::fs::File::open(args.in_file) {
        Ok(file) => file,
        Err(e) => panic!("Unable to open provided file: {:?}", e),
    };

    let mut hex_loc = 0x0;
    loop {
        let mut buffer = [0u8; OFFSET];
        let n = match file.read(&mut buffer) {
            Ok(n) => n,
            Err(e) => {
                eprintln!("Error during read: {}", e);
                std::process::exit(ExitCode::FileReadError as i32)
            }
        };

        if n == 0 {
            break;
        }

        // TODO: print hex loc: raw bytes: human readable
        if args.dump {
            let raw: String = buffer.iter().map(|b| format!("{:02x}", b)).collect();
            print!("{}", raw);
        } else {
            let raw: String = buffer.iter().map(|b| format!("{:02x} ", b)).collect();
            let string = buffer
                .iter()
                .map(|b| {
                    if b.is_ascii_graphic() || *b == b' ' {
                        format!("{}", *b as char)
                    } else {
                        ".".into()
                    }
                })
                .collect::<String>();

            println!("{:08x}: {}: {}", hex_loc, raw, string);
        }
        hex_loc += OFFSET;
    }

    std::process::exit(ExitCode::Ok as i32);
}
