use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::json;
use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::process::Command;
use tar::Builder; // you’ll need serde and serde_json

pub fn collect_logs(output_path: &str) -> io::Result<()> {
    let tar_gz = File::create(output_path)?;
    let enc = GzEncoder::new(tar_gz, Compression::default());
    let mut tar = Builder::new(enc);

    // ---- FILES ----
    add_file(
        &mut tar,
        "/var/log/ubuntu-advantage.log",
        "ubuntu-advantage.log",
    )?;
    add_status_placeholder(&mut tar)?;
    add_environment(&mut tar)?;

    // ---- COMMANDS ----
    run_and_store(&mut tar, "cloud-id", &[], "cloud-id.txt")?;
    run_and_store(
        &mut tar,
        "/snap/bin/canonical-livepatch/status",
        &[],
        "canonical-livepatch-status.txt",
    )?;
    run_and_store(
        &mut tar,
        "systemctl",
        &["list-timers", "--all"],
        "systemctl-list-timers.txt",
    )?;
    run_and_store(
        &mut tar,
        "journalctl",
        &[
            "--boot=0",
            "-o",
            "short-precise",
            "-u",
            "cloud-init-local.service",
            "-u",
            "cloud-init-config.service",
            "-u",
            "cloud-config.service",
        ],
        "journalctl-cloud-init.txt",
    )?;

    // ---- NEW: SYSTEMD ITEMS ----
    const SYSTEMD_ITEMS: &[&str] = &[
        "apt-news.service",
        "esm-cache.service",
        "ua-timer.service",
        "ua-timer.timer",
        "ua-auto-attach.path",
        "ua-auto-attach.service",
        "ua-reboot-cmds.service",
        "ubuntu-advantage.service",
    ];

    // a) systemctl status for each item
    for item in SYSTEMD_ITEMS {
        let filename = format!("systemctl-status-{}.txt", item.replace('.', "-"));
        run_and_store(&mut tar, "systemctl", &["status", item], &filename)?;
    }

    // b) journalctl for all .service items
    let services: Vec<&str> = SYSTEMD_ITEMS
        .iter()
        .copied()
        .filter(|s| s.ends_with(".service"))
        .collect();

    if !services.is_empty() {
        let mut args = vec!["-o", "short-precise"];
        for svc in &services {
            args.push("-u");
            args.push(svc);
        }
        run_and_store(&mut tar, "journalctl", &args, "journalctl-services.txt")?;
    }

    tar.finish()?;
    println!("Logs collected into {}", output_path);
    Ok(())
}

// ---- HELPERS ----
fn add_environment(tar: &mut Builder<GzEncoder<File>>) -> io::Result<()> {
    let env_vars: serde_json::Value = env::vars()
        .map(|(k, v)| (k, v))
        .collect::<serde_json::Map<_, _>>()
        .into();

    let data = serde_json::to_vec_pretty(&env_vars)?;
    tar.append_data(
        &mut tar::Header::new_gnu(),
        "files/environment.json",
        data.as_slice(),
    )?;
    Ok(())
}

// TODO FIX THIS TO ADD STATUS WHEN STATUS IS AVAILABLE
fn add_status_placeholder(tar: &mut Builder<GzEncoder<File>>) -> io::Result<()> {
    let mut tmp = Vec::new();
    writeln!(tmp, "{{}}")?; // empty JSON
    tar.append_data(
        &mut tar::Header::new_gnu(),
        "files/pro-status.json",
        tmp.as_slice(),
    )?;
    Ok(())
}

fn add_file(
    tar: &mut Builder<GzEncoder<File>>,
    file_path: &str,
    name_in_tar: &str,
) -> io::Result<()> {
    match File::open(file_path) {
        Ok(mut f) => tar.append_file(format!("files/{}", name_in_tar), &mut f)?,
        Err(e) => {
            let mut tmp = Vec::new();
            writeln!(tmp, "error: failed to read {}: {}", file_path, e)?;
            tar.append_data(
                &mut tar::Header::new_gnu(),
                format!("files/{}.error.txt", name_in_tar),
                tmp.as_slice(),
            )?;
        }
    }
    Ok(())
}

fn run_and_store(
    tar: &mut Builder<GzEncoder<File>>,
    cmd: &str,
    args: &[&str],
    out_name: &str,
) -> io::Result<()> {
    match Command::new(cmd).args(args).output() {
        Ok(out) => {
            let mut tmp = Vec::new();
            tmp.extend_from_slice(&out.stdout);
            if !out.stderr.is_empty() {
                tmp.extend_from_slice(b"\n--- stderr ---\n");
                tmp.extend_from_slice(&out.stderr);
            }
            tar.append_data(
                &mut tar::Header::new_gnu(),
                format!("commands/{}", out_name),
                tmp.as_slice(),
            )?;
        }
        Err(e) => {
            let mut tmp = Vec::new();
            writeln!(tmp, "error: failed to run {}: {}", cmd, e)?;
            tar.append_data(
                &mut tar::Header::new_gnu(),
                format!("commands/{}.error.txt", out_name),
                tmp.as_slice(),
            )?;
        }
    }
    Ok(())
}
