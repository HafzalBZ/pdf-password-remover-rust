use std::{io::{self, Write}, path::Path, process::{Command, Stdio}};

mod engine;

pub fn decrypt_pdf(file: impl AsRef<Path>, password: &str) -> io::Result<Vec<u8>> {
    if password.contains(['\n', '\r', '\0']) { return Err(io::Error::other("Invalid password format")); }
    let engine = engine::Engine::new()?;
    let mut child = Command::new(&engine.0)
        .args(["--warning-exit-0", "--password-file=-", "--decrypt"])
        .arg(std::path::absolute(file.as_ref())?).arg("-")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let sent = writeln!(child.stdin.take().unwrap(), "{password}");
    let result = child.wait_with_output()?;
    sent?;
    if result.status.success() { Ok(result.stdout) } else { Err(io::Error::other("Unable to unlock PDF")) }
}
