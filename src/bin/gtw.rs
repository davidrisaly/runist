use std::{error::Error, fmt::Display};

#[derive(Debug)]
struct IniError;

impl Error for IniError {}

impl Display for IniError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "yahayuk")
    }
}

fn abcd_awokawok() -> Result<(), IniError> {
    Err(IniError)
}

fn main() -> Result<(), IniError> {
    match abcd_awokawok() {
        Ok(_) => println!("ywdh sih"),
        Err(e) => eprintln!("{e}"),
    };

    Ok(())
}
