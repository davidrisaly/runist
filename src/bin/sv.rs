use std::{
    env,
    error::Error,
    fmt,
    fs::OpenOptions,
    io::{self, Write},
    num, process,
};

#[derive(Debug)]
enum SvError {
    // Option
    ValueMissing,
    ActionMissing,

    // Error
    ParseIntError,
    IoError,
}

impl Error for SvError {}

impl fmt::Display for SvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "")
    }
}

runist::impl_from! {
    SvError {
        IoError => io::Error,
        ParseIntError => num::ParseIntError
    }
}

mod status {
    use std::{
        env,
        error::Error,
        fs,
        io::Read,
        process,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn get() -> [u8; 20] {
        let mut buf = [0; 20];
        let _ = fs::File::open("./supervise/status")
            .unwrap_or_else(|e| {
                eprintln!("Unable to open supervise/status: {e}");
                process::exit(1);
            })
            .read(&mut buf);

        buf
    }

    // io::Error + array::TryFromSliceError
    pub fn print(sv: &str) -> Result<(), Box<dyn Error>> {
        // if !fs::exists("supervise/ok")? {};
        env::set_current_dir(sv)?;

        let mut normally_up = false;
        if !fs::exists("down")? {
            normally_up = true;
        }

        let svstatus = get();

        let tai64_seconds = u64::from_be_bytes(svstatus[0..8].try_into()?);
        let unix_tai = tai64_seconds.saturating_sub(2_u64.pow(62) + 10); // Unix Epoch => 2^62+10 TAI64
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
        let relative = now.as_secs() - unix_tai;

        let pid = u32::from_le_bytes(svstatus[12..16].try_into()?);

        match svstatus[19] {
            0 => print!("down: "),
            1 => print!("run: "),
            2 => print!("finish: "),
            _ => {}
        }

        print!("{sv}: (pid {pid}) {relative}s");

        if pid != 0 && !normally_up {
            print!(", normally down");
        }
        if pid == 0 && normally_up {
            print!(", normally up");
        }
        if pid != 0 && svstatus[16] == 1 {
            print!(", paused");
        }
        if pid == 0 && svstatus[17] == b'u' {
            print!(", want up");
        }
        if pid != 0 && svstatus[17] == b'd' {
            print!(", want down");
        }
        if pid != 0 && svstatus[18] == 1 {
            print!(", got TERM");
        }

        println!();

        Ok(())
    }
}

fn control(acts: &str, sv: &str) -> io::Result<()> {
    env::set_current_dir(sv)?;
    let mut fifo = OpenOptions::new().write(true).open("./supervise/control")?;

    if fifo.write(acts.as_bytes())? == acts.len() {
        return Ok(());
    };

    Ok(())
}

fn usage() -> ! {
    println!("usage: sv [-v] [-w sec] command service ...");
    process::exit(0);
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1).peekable();
    let mut verbose = bool::default();
    let mut _svwait: usize = env::var("SVWAIT")
        .unwrap_or_else(|_| String::from("7"))
        .parse()?;

    // flags
    if let Some(arg) = args.peek() {
        match arg.as_str() {
            "-w" => {
                args.next();
                // svwait = args.next().ok_or(SvError::ValueMissing)?.parse::<usize>()?;
                todo!();
            }
            "-v" => verbose = true,
            _ => {}
        }
    }

    let Some(action) = args.next() else { usage() };
    let Some(sv) = args.peek() else { usage() };

    let mut svdir = env::var("SVDIR").unwrap_or_else(|_| String::from("/run/runit/service")); // artix btw
    if sv.starts_with("./") {
        svdir = String::from(".");
    }
    env::set_current_dir(svdir)?;

    if action.as_str() == "status" {
        status::print(sv)?;
        return Ok(());
    }
    control(&action[0..1], sv)?;

    if verbose { /* ... */ }

    Ok(())
}
