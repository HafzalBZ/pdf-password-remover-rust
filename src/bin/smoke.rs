use std::io::{self, Write};
fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    io::stdout().write_all(&pdf_password_remover::decrypt_pdf(&args[1], &args[2])?)
}
