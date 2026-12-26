#![forbid(unsafe_code)]
// Single-use helper inside the disposable Linux initramfs.
use guest_protocol::{
    decode,
    response::{encode, Response},
};
use std::fs::File;
use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

fn utility(args: &[String]) -> io::Result<&'static [&'static str]> {
    if args == ["/bin/tr", "a-z", "A-Z"] {
        Ok(&["tr", "a-z", "A-Z"])
    } else if args == ["/bin/tr", "A-Z", "a-z"] {
        Ok(&["tr", "A-Z", "a-z"])
    } else if args == ["/bin/wc", "-l"] {
        Ok(&["wc", "-l"])
    } else if args == ["/bin/dos2unix"] {
        Ok(&["dos2unix"])
    } else if args == ["/bin/unix2dos"] {
        Ok(&["unix2dos"])
    } else if args == ["/bin/sha256sum"] {
        Ok(&["sha256sum"])
    } else if args == ["/bin/wc", "-c"] {
        Ok(&["wc", "-c"])
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "unsupported operation",
        ))
    }
}

fn main() -> io::Result<()> {
    let mut request = File::open("/request")?;
    let task = decode(&mut request)?;
    let args = utility(&task.argv)?;
    let document = File::open("/input")?;
    if task.id == 0 || request.read(&mut [0u8])? != 0 || document.metadata()?.len() > 24576 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid document job",
        ));
    }
    // All utilities consume stdin only. No path, PATH lookup, or shell comes from the caller.
    let mut command = Command::new("/bin/busybox");
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        command.gid(65534).uid(65534);
    }
    let out = command
        .args(args)
        .current_dir("/")
        .env_clear()
        .env("LC_ALL", "C")
        .stdin(Stdio::from(document))
        .output()?;
    let mut channel = io::stdout().lock();
    encode(
        &mut channel,
        &Response {
            id: task.id,
            exit_code: out.status.code().unwrap_or(-1),
            stdout: out.stdout,
            stderr: out.stderr,
        },
    )?;
    channel.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(items: &[&str]) -> bool {
        utility(&items.iter().map(|s| s.to_string()).collect::<Vec<_>>()).is_ok()
    }
    #[test]
    fn supported() {
        assert!(check(&["/bin/wc", "-c"]));
        assert!(check(&["/bin/wc", "-l"]));
        assert!(check(&["/bin/tr", "A-Z", "a-z"]));
        assert!(check(&["/bin/dos2unix"]));
        assert!(check(&["/bin/unix2dos"]));
        assert!(check(&["/bin/sha256sum"]));
        assert!(check(&["/bin/tr", "a-z", "A-Z"]));
    }
    #[test]
    fn no_user_supplied_programs_or_paths() {
        assert!(!check(&["/bin/wc", "-c", "/other"]));
        assert!(!check(&["/bin/tr", "a-z", "A-Z", ""]));
        assert!(!check(&["/bin/sh"]));
        assert!(!check(&["/bin/dos2unix", "/input"]));
        assert!(!check(&["/bin/unix2dos", "-u"]));
        assert!(!check(&["/bin/sha256sum", "-c"]));
        assert!(!check(&["/bin/wc", "-l", "/request"]));
    }
}
