use std::os::unix::fs::PermissionsExt;

const STOAT_ICON_URI: &str = "https://stoat.chat/_astro/stoat-white.D05ZOrds.svg";
const LATEST_RELEASE_URI: &str = "https://api.github.com/repos/stoatchat/for-desktop/releases/latest";
const STOAT_EXEC: &str = "stoat-desktop";

fn arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => {
            eprintln!("unsupported architecture: {other}");
            std::process::exit(1);
        }
    }
}

fn find_asset_url(body: &serde_json::Value, arch: &str) -> String {
    let prefix = format!("Stoat-linux-{arch}-");
    let assets = body["assets"].as_array().expect("no assets in release");
    for asset in assets {
        let name = asset["name"].as_str().unwrap_or("");
        if name.starts_with(&prefix) && name.ends_with(".zip") {
            return asset["browser_download_url"]
                .as_str()
                .expect("asset missing download url")
                .to_string();
        }
    }
    eprintln!("no linux {arch} zip found in latest release");
    std::process::exit(1);
}

fn install() -> Result<(), Box<dyn std::error::Error>> {
    let arch = arch();
    let home = dirs::home_dir().ok_or("could not determine home directory")?;
    let app_dir = home.join("Applications");
    let stoat_dir = app_dir.join(format!("Stoat-linux-{arch}"));
    let icon = stoat_dir.join("icon.svg");
    let exec = stoat_dir.join(STOAT_EXEC);
    let desktop_entry = home.join(".local/share/applications/stoat.desktop");

    println!("fetching latest release...");
    let client = reqwest::blocking::Client::builder()
        .user_agent("stoat-linux-installer")
        .build()?;

    let release: serde_json::Value = client
        .get(LATEST_RELEASE_URI)
        .send()?
        .error_for_status()?
        .json()?;

    let version = release["tag_name"]
        .as_str()
        .ok_or("missing tag_name in release")?;
    let zip_url = find_asset_url(&release, arch);

    println!("downloading {version}...");
    let zip_bytes = client.get(&zip_url).send()?.error_for_status()?.bytes()?;

    let icon_bytes = client
        .get(STOAT_ICON_URI)
        .send()?
        .error_for_status()?
        .bytes()?;

    println!("installing...");
    std::fs::create_dir_all(&app_dir)?;

    if stoat_dir.exists() {
        std::fs::remove_dir_all(&stoat_dir)?;
    }

    zip::ZipArchive::new(std::io::Cursor::new(zip_bytes))?.extract(&app_dir)?;

    std::fs::set_permissions(&exec, std::fs::Permissions::from_mode(0o755))?;
    std::fs::write(&icon, icon_bytes)?;

    let entry = format!(
        "[Desktop Entry]\nName=Stoat\nComment=The chat app where you are the main character\nIcon={}\nExec={}\nTerminal=false\nType=Application",
        icon.display(),
        exec.display()
    );

    std::fs::create_dir_all(home.join(".local/share/applications"))?;
    std::fs::write(&desktop_entry, entry)?;

    println!("done!");
    Ok(())
}

fn main() {
    if let Err(e) = install() {
        eprintln!("install failed: {e}");
        std::process::exit(1);
    }
}
