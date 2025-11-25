use std::{env::args, process::exit};

enum Unit {
    B,
    KiB,
    MiB,
    GiB,
}

fn main() {
    let args = args().collect::<Vec<_>>();
    if args.len() != 2 {
        eprintln!("{}: Invalid arguments. Use -h for help.", args[0]);
        eprintln!();
        exit(1);
    }
    if args[1] == "-h" {
        println!("Usage: humanize \x1b[3mNUMBER\x1b[0m");
        println!("The number can also be in KiB, MiB or GiB. You just need to append K, M, or G suffixes.");
        println!("If the number is in bytes, no need to add B suffix as it's automatically assumed.");
        println!();
        exit(0);
    }

    let output;
    match args[1].parse::<u128>() {
        Ok(n) => output = humanize(n, Unit::B),
        Err(_) => {
            if args[1].ends_with('K') | args[1].ends_with('M') | args[1].ends_with('G') {
                if let Some((val, unit)) = check(&args[1]) {
                    output = humanize(val, unit);
                } else {
                    output = String::from("Error!");
                }
            } else {
                output = String::from("Error!");
            }
        }
    }

    if output == "Error!" {
        eprintln!("{}: Input is not a valid value!", args[0]);
        exit(1);
    } else {
        println!("{output}");
    }
}


fn humanize(number: u128, unit: Unit) -> String {
    match unit {
        Unit::B => match number {
            0..1024 => format!("{number}B"),

            1024..1_048_576 => {
                let fract = (number % 1024) * 10 / 1024;
                let int = number / 1024;
                match fract {
                    0 => format!("{int}KiB"),
                    n => format!("{int}.{n}KiB")
                }
            },

            1_048_576..1_073_741_824 => {
                let fract = (number % 1_048_576) * 10 / 1_048_576;
                let int = number / 1_048_576;
                match fract {
                    0 => format!("{int}MiB"),
                    n => format!("{int}.{n}MiB")
                }
            },

            1_073_741_824..1_099_511_627_776 => {
                let fract = (number % 1_073_741_824) * 10 / 1_073_741_824;
                let int = number / 1_073_741_824;
                match fract {
                    0 => format!("{int}GiB"),
                    n => format!("{int}.{n}GiB")
                }
            }

            _ => {
                let fract = (number % 1_099_511_627_776) * 10 / 1_099_511_627_776;
                let int = number / 1_099_511_627_776;
                match fract {
                    0 => format!("{int}TiB"),
                    n => format!("{int}.{n}TiB")
                }
            }
        },

        Unit::KiB => match number {
            0..1024 => format!("{number}KiB"),

            1024..1_048_576 => {
                let fract = (number % 1024) * 10 / 1024;
                let int = number / 1024;
                match fract {
                    0 => format!("{int}MiB"),
                    n => format!("{int}.{n}MiB")
                }
            },

            1_048_576..1_073_741_824 => {
                let fract = (number % 1_048_576) * 10 / 1_048_576;
                let int = number / 1_048_576;
                match fract {
                    0 => format!("{int}GiB"),
                    n => format!("{int}.{n}GiB")
                }
            },

            _ => {
                let fract = (number % 1_073_741_824) * 10 / 1_073_741_824;
                let int = number / 1_073_741_824;
                match fract {
                    0 => format!("{int}TiB"),
                    n => format!("{int}.{n}TiB")
                }
            }
        },

        Unit::MiB => match number {
            0..1024 => format!("{number}MiB"),

            1024..1_048_576 => {
                let fract = (number % 1024) * 10 / 1024;
                let int = number / 1024;
                match fract {
                    0 => format!("{int}GiB"),
                    n => format!("{int}.{n}GiB")
                }
            },

            _ => {
                let fract = (number % 1_048_576) * 10 / 1_048_576;
                let int = number / 1_048_576;
                match fract {
                    0 => format!("{int}TiB"),
                    n => format!("{int}.{n}TiB")
                }
            }
        },

        Unit::GiB => match number {
            0..1024 => format!("{number}GiB"),

            _ => {
                let fract = (number % 1024) * 10 / 1024;
                let int = number / 1024;
                match fract {
                    0 => format!("{int}TiB"),
                    n => format!("{int}.{n}TiB")
                }
            }
        }
    }
}

fn check(s: &str) -> Option<(u128, Unit)> {
    let unit = match s.chars().last().expect("Empty args[1] is not handled!") {
        'K' => Unit::KiB,
        'M' => Unit::MiB,
        'G' => Unit::GiB,
        _ => panic!("This is not supposed to happen, input suffix is not correctly checked."),
    };
    match s.chars().take(s.len() - 1).collect::<String>().parse::<u128>() {
        Ok(n) => Some((n, unit)),
        Err(_) => None
    }
}
