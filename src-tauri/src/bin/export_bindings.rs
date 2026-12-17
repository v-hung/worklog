//! Generate or verify `src/models/generated/bindings.ts` from the Rust models.
//!
//! Usage:
//!   cargo run --bin export_bindings            # write bindings.ts
//!   cargo run --bin export_bindings -- --check # verify bindings.ts is up to date

use std::env;
use std::fs;
use std::process::ExitCode;

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn main() -> ExitCode {
    let check = env::args().skip(1).any(|arg| arg == "--check");
    let target = worklog_lib::default_bindings_path();

    if check {
        let temp = match tempfile::NamedTempFile::new() {
            Ok(file) => file,
            Err(err) => {
                eprintln!("Không tạo được tệp tạm để kiểm tra binding: {err}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(err) = worklog_lib::export_typescript_bindings(temp.path()) {
            eprintln!("Không xuất được binding TypeScript: {err}");
            return ExitCode::FAILURE;
        }
        let expected = match fs::read_to_string(&target) {
            Ok(content) => content,
            Err(err) => {
                eprintln!(
                    "Không đọc được binding hiện có {}: {err}",
                    target.display()
                );
                return ExitCode::FAILURE;
            }
        };
        let actual = match fs::read_to_string(temp.path()) {
            Ok(content) => content,
            Err(err) => {
                eprintln!("Không đọc được binding vừa sinh: {err}");
                return ExitCode::FAILURE;
            }
        };
        if normalize(&expected) != normalize(&actual) {
            eprintln!(
                "Binding TypeScript không khớp với model Rust. Chạy `npm run bindings:gen` để sinh lại."
            );
            return ExitCode::FAILURE;
        }
        println!("Binding TypeScript đã khớp với model Rust.");
        return ExitCode::SUCCESS;
    }

    if let Some(parent) = target.parent() {
        if let Err(err) = fs::create_dir_all(parent) {
            eprintln!("Không tạo được thư mục {}: {err}", parent.display());
            return ExitCode::FAILURE;
        }
    }
    match worklog_lib::export_typescript_bindings(&target) {
        Ok(()) => {
            println!("Đã sinh binding TypeScript: {}", target.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Không xuất được binding TypeScript: {err}");
            ExitCode::FAILURE
        }
    }
}
