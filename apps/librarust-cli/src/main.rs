//! LibraRust CLI: library bootstrap and diagnostics.

#![forbid(unsafe_code)]

mod doctor;
mod info;
mod init;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "librarust-cli",
    version,
    about = "Công cụ dòng lệnh LibraRust",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Khởi tạo thư viện mới: thư mục, manifest và database.
    Init {
        /// Thư mục gốc của thư viện.
        path: PathBuf,
    },

    /// Kiểm tra manifest, database, thư mục và quyền ghi.
    Doctor {
        /// Thư mục gốc của thư viện.
        #[arg(long, value_name = "PATH")]
        library: PathBuf,
    },

    /// In thông tin và số lượng bản ghi của thư viện.
    Info {
        /// Thư mục gốc của thư viện.
        #[arg(long, value_name = "PATH")]
        library: PathBuf,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    lr_platform::logging::init_default();
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Init { path } => init::run(&path).await.map(|()| ExitCode::SUCCESS),
        Command::Doctor { library } => Ok(doctor::run(&library).await),
        Command::Info { library } => info::run(&library).await.map(|()| ExitCode::SUCCESS),
    };

    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
