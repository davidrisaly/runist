use parking_lot::Mutex;
use runist::sig;

// TODO: change `pid: u32` to `pid: NonZeroU32` to prevent pid = 0.
// use std::num::NonZeroU32;
use std::{
    env,
    ffi::OsString,
    fs, io,
    os::unix::{fs::MetadataExt, process::CommandExt},
    path::Path,
    process::{self, Command},
};

#[derive(Copy, Clone)]
struct Service {
    dev: u64,
    ino: u64,
    pid: i32,
    isgone: bool,
}

const MAXSERVICES: usize = 1000;
static SERVICES: Mutex<[Service; MAXSERVICES]> = Mutex::new(
    [Service {
        dev: 0,
        ino: 0,
        pid: 0,
        isgone: false,
    }; MAXSERVICES],
);

fn pre_exec<F>(c: &mut Command, f: F)
where
    F: FnMut() -> io::Result<()> + Send + Sync + 'static,
{
    unsafe {
        c.pre_exec(f);
    }
}

fn runsv(svdir: &str, name: OsString, pgrp: bool) -> io::Result<i32> {
    let mut process = Command::new("runsv");
    process.arg(Path::new(svdir).join(&name));

    pre_exec(&mut process, move || {
        sig::uncatch(libc::SIGHUP);
        sig::unblock(libc::SIGHUP);
        sig::uncatch(libc::SIGTERM);
        sig::unblock(libc::SIGTERM);
        sig::uncatch(libc::SIGCHLD);
        sig::unblock(libc::SIGCHLD);

        if pgrp && unsafe { libc::setsid() } == -1 {
            return Err(io::Error::last_os_error());
        }

        Ok(())
    });

    let child = process.spawn()?;

    Ok(child.id() as i32)
}

fn runsvdir(pgrp: bool, svdir: &str) -> io::Result<()> {
    let dir = fs::read_dir(svdir)?;

    let mut svnum = 0;
    let mut sv = SERVICES.lock();

    for i in 0..svnum {
        sv[i].isgone = true;
    }

    for d in dir {
        let d = d?;
        if d.file_name().to_string_lossy().starts_with(".") {
            continue;
        }

        let stat = d.metadata()?;
        if !stat.is_dir() {
            continue;
        }

        // if (! S_ISDIR(s.st_mode)) continue;

        let mut i = 0;
        while i < svnum {
            if (sv[i].ino == stat.ino()) && (sv[i].dev == stat.dev()) {
                sv[i].isgone = false;
                if sv[i].pid == 0 {
                    sv[i].pid = runsv(svdir, d.file_name(), pgrp)?;
                }
                break;
            }
            i += 1;
        }
        if i == svnum {
            /* new service */
            if svnum >= MAXSERVICES {
                eprintln!(
                    "unable to start runsv {}: too many services.",
                    d.file_name().to_string_lossy()
                );
                continue;
            }
            sv[i].ino = stat.ino();
            sv[i].dev = stat.dev();
            sv[i].pid = runsv(svdir, d.file_name(), pgrp)?;
            sv[i].isgone = false;
            svnum += 1;
        }
    }

    for i in 0..svnum {
        if !sv[i].isgone {
            continue;
        }
        if sv[i].pid != 0 {
            unsafe {
                libc::kill(sv[i].pid, libc::SIGTERM);
            }
        }
        sv[i - 1] = sv[svnum - 1];
    }

    drop(sv);

    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1).peekable();
    let mut pgrp = false;

    if let Some(arg) = args.peek()
        && arg.as_str() == "-P"
    {
        pgrp = true;
    }
    let svdir = match args.next() {
        Some(svdir) => svdir,
        None => {
            eprintln!("usage: runsvdir [-P] dir");
            process::exit(1)
        }
    };

    runsvdir(pgrp, &svdir)?;
    Ok(())
}
