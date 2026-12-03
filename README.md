# PDF Password Remover for Rust

By HafzalBZ. Call `pdf_password_remover::decrypt_pdf` with a local PDF path or file handle and its password.
It returns the unlocked PDF as bytes. Use it only with documents you are authorized to decrypt.

Install qpdf on the host and make it available on PATH. Passwords are sent
through the child process's standard input. Passwords containing carriage
returns, line feeds, or NUL are rejected because qpdf reads the first line.
This package targets hosts that let applications launch qpdf as a subprocess.

Pass the password obtained from your caller:

```rust
let unlocked = pdf_password_remover::decrypt_pdf("protected.pdf", password)?;
```

Run the optional container checks:

```sh
docker build -t pdf-password-remover-rust .
docker run --rm --network none pdf-password-remover-rust
```

[Browser edition](https://hafzalbz.github.io/pdf-password-remover/)
