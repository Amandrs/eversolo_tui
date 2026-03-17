use chrono::Utc;
use clap::{Parser, Subcommand};
use color_eyre::{Result, eyre::bail};
use serde::Serialize;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{env, io::Write, process::exit, time::Duration};
use tokio;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, prelude::*, reload};

use eversolo_tui::{app::App, mdns, utils};

const EVERSOLO_PORT: u16 = 9529;
// $HOME/.local/state/eversolo-tui.env
// where mdns extracted info are stored to be used (as env variables)
// by the tui to access the remote player
static ENV_FILE: LazyLock<String> = LazyLock::new(|| {
    let mut env_file: PathBuf;
    match std::env::home_dir() {
        Some(p) => env_file = p,
        None => panic!("Cant extract HOME dir"),
    }
    env_file.push(".local/state/eversolo-tui.env");
    return env_file.into_os_string().to_string_lossy().to_string();
});

#[derive(Parser)]
#[command(version, about)]
struct Args {
    #[command(subcommand)]
    cmd: Option<Commands>,
    #[arg(short,long, default_value_t = false, action = clap::ArgAction::SetTrue, help = "uses RUST_LOG env variable, outputs log entries into `eversole_tui.log.YYYY-MM-DD` file" )]
    debug: bool,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    STATUS,
}

// -----------------------------------------
// Waybar
#[derive(Serialize)]
struct WaybarStatus {
    text: String,
    alt: String,
    tooltip: String,
    //class: String, // CSS class
    //percentage: String,
}

// -----------------------------------------

fn mdns(duration: Duration) -> Result<mdns::MdnsInfo> {
    let env_file = Path::new(&*ENV_FILE);
    // overwrite each time ... to avoid having bad information left behind
    let mut file = OpenOptions::new()
        //.append(true)
        .create(true)
        .write(true)
        .truncate(true)
        .open(env_file)?;

    // then mdns searching
    match mdns::get_eversolo_info(duration) {
        Ok(mdns_info) => {
            // save into dotenv
            let content = format!(
                "EVERSOLO_IP={}\nEVERSOLO_PORT={}\nEVERSOLO_NAME={}\nEVERSOLO_MAC={}\n",
                mdns_info.ip, mdns_info.port, mdns_info.name, mdns_info.mac
            );
            file.write_all(content.as_bytes())?;
            let _ = file.flush();
            info!("Saved mdns results into env file {:?}", env_file);
            return Ok(mdns_info);
        }
        Err(e) => {
            let _ = file.write_all(b"");
            let _ = file.flush();
            bail!("mDNS eversolo not found {:?}", e);
        }
    }
    //println!("Eversolo player at {}:{}", ip, port);
    //    Ok(mdns_info)
}

fn get_ip_from_env() -> Result<(String, u16)> {
    let env_file = Path::new(&*ENV_FILE);
    //info!("env_file {:?}", env_file);
    // 1st try env variable (faster)
    //dotenvy::dotenv().ok();
    dotenvy::from_path(env_file).ok();

    if let Ok(_ip) = env::var("EVERSOLO_IP") {
        //info!("CWD {:?}", std::env::current_dir());
        let port = utils::parse_env("EVERSOLO_PORT").unwrap_or(EVERSOLO_PORT);
        info!("Found info {}:{}", _ip, port);
        return Ok((_ip, port));
    }
    bail!("Cant extract EVERSOLO_IP info");
}

#[tokio::main]
async fn main() -> Result<()> {
    // .env
    color_eyre::install()?;

    let args = Args::parse();

    // must reside here, otherwise no logs in file ...
    let _file_appender = tracing_appender::rolling::daily(".", "eversolo_tui.log");
    let (file_appender, _guard) = tracing_appender::non_blocking(_file_appender);
    let (empty_appender, _guard) = tracing_appender::non_blocking(std::io::empty());
    let _layer = fmt::layer().with_writer(empty_appender);
    let (layer, reload_layer) = reload::Layer::new(_layer);
    // add the file appender to your tracing subscriber
    tracing_subscriber::registry()
        .with(layer)
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    //info!("Logging ...");
    // Logging
    if args.debug {
        let _ = reload_layer.modify(|layer| {
            //*layer.filter_mut() = tracing_subscriber::filter::LevelFilter::ERROR;
            *layer.writer_mut() = file_appender.clone();
        }); //     println!("Logging off ...");
        info!("[debug true] Logging ...");
    } else {
        // workaround ... tracing appender should not create
        // delete log file (created by default)
        // must reconstruct file appender filename ... :(
        let mut log_path: PathBuf = env::current_dir()?;
        let prefix = "eversolo_tui.log";
        let daystamp = Utc::now().format("%Y-%m-%d").to_string();
        let log_filename = format!("{}.{}", prefix, daystamp);
        log_path.push(log_filename.as_str());
        //println!("delete {:?}", log_path);
        let _ = std::fs::remove_file(log_path);
    }

    // Command
    match args.cmd {
        //  only mdns
        Some(Commands::STATUS) => {
            let ws: WaybarStatus;
            match mdns(Duration::from_secs(5)) {
                Err(_) => {
                    ws = WaybarStatus {
                        text: "".to_string(),
                        alt: "No Eversolo player found".to_string(),
                        tooltip: "No Eversolo player found".to_string(),
                    }
                }
                Ok(mdns_info) => {
                    ws = WaybarStatus {
                        text: "Found".to_string(),
                        alt: "Eversolo player available".to_string(),
                        tooltip: format!("{}@{}:{}", mdns_info.name, mdns_info.ip, mdns_info.port),
                    };
                }
            } // end match
            println!("{}", serde_json::to_string(&ws)?);
            exit(0);
        }
        // default
        None => {}
    }

    let (ip, port) = get_ip_from_env()?;

    // Main
    let mut terminal = ratatui::init();
    let mut app = App::new(ip, port).await;
    app.run(&mut terminal).await?;
    ratatui::restore();
    info!("Leaving");
    Ok(())
}
