//! Updates from GitHub Releases. The network is used only after a press on the button:
//! one request for the latest version, then the installer and its checksum.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};

const LATEST: &str = "https://api.github.com/repos/d9911/telegram-my-id/releases/latest";
const DOWNLOADS: &str = "https://github.com/d9911/telegram-my-id/releases/download/";
const CHECKSUMS: &str = "SHA256SUMS.txt";
const MAX_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    file: String,
    installer_url: String,
    checksums_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Checking,
    Current,
    Available(Release),
    Downloading(u8),
    Ready(PathBuf),
    Failed(String),
}

pub struct Updater {
    pub state: State,
    receiver: Option<Receiver<State>>,
}

impl Default for Updater {
    fn default() -> Self {
        Self {
            state: State::Idle,
            receiver: None,
        }
    }
}

impl Updater {
    pub fn busy(&self) -> bool {
        self.receiver.is_some()
    }

    pub fn poll(&mut self) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        loop {
            match receiver.try_recv() {
                Ok(state) => self.state = state,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.receiver = None;
                    return;
                }
            }
        }
    }

    pub fn check(&mut self) {
        self.run(State::Checking, async |_| {
            Ok(match latest(LATEST, env!("CARGO_PKG_VERSION")).await? {
                Some(release) => State::Available(release),
                None => State::Current,
            })
        });
    }

    pub fn download(&mut self, release: Release) {
        self.run(State::Downloading(0), async move |sender| {
            download(&release, &downloads_folder(), |percent| {
                let _ = sender.send(State::Downloading(percent));
            })
            .await
            .map(State::Ready)
        });
    }

    fn run(
        &mut self,
        initial: State,
        work: impl AsyncFnOnce(&Sender<State>) -> Result<State, String> + Send + 'static,
    ) {
        if self.busy() {
            return;
        }
        self.state = initial;
        let (sender, receiver) = mpsc::channel();
        self.receiver = Some(receiver);
        thread::spawn(move || {
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| format!("Не удалось начать проверку: {error}"))
                .and_then(|runtime| runtime.block_on(work(&sender)))
                .unwrap_or_else(State::Failed);
            let _ = sender.send(result);
        });
    }
}

/// Start the downloaded installer; the caller then closes the application.
pub fn open_installer(path: &Path) -> Result<(), String> {
    let mut command = if cfg!(target_os = "macos") {
        let mut command = Command::new("/usr/bin/open");
        command.arg(path);
        command
    } else if cfg!(target_os = "windows") {
        Command::new(path)
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
    };
    command.spawn().map(|_| ()).map_err(|error| {
        format!(
            "Не удалось открыть установщик: {error}. Файл: {}",
            path.display()
        )
    })
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .user_agent(concat!("telegram-my-id/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(network)
}

fn network(error: reqwest::Error) -> String {
    match error.status().map(|status| status.as_u16()) {
        Some(404) => "Опубликованных выпусков пока нет.".into(),
        Some(403 | 429) => "GitHub временно ограничил запросы. Попробуйте через час.".into(),
        Some(status) => format!("GitHub ответил ошибкой {status}. Попробуйте позже."),
        None => "Нет связи с GitHub. Проверьте интернет и попробуйте ещё раз.".into(),
    }
}

async fn get(client: &reqwest::Client, url: &str) -> Result<reqwest::Response, String> {
    client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(network)
}

async fn latest(url: &str, current: &str) -> Result<Option<Release>, String> {
    let text = get(&client()?, url).await?.text().await.map_err(network)?;
    let release = serde_json::from_str(&text).map_err(|_| "Непонятный ответ GitHub.")?;
    pick(&release, current, installer_suffix(), DOWNLOADS)
}

fn installer_suffix() -> &'static str {
    if cfg!(target_os = "windows") {
        "-windows-x86_64-setup.exe"
    } else if cfg!(target_os = "macos") {
        "-macos-universal.dmg"
    } else if cfg!(target_arch = "aarch64") {
        "_arm64.deb"
    } else {
        "_amd64.deb"
    }
}

fn version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse().ok();
    let version = [next()?, next()?, next()?];
    parts.next().is_none().then_some(version)
}

/// Choose the installer of this system; `None` means that the installed version is current.
fn pick(
    release: &Value,
    current: &str,
    suffix: &str,
    source: &str,
) -> Result<Option<Release>, String> {
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let published = version(tag).ok_or("У последнего выпуска непонятный номер версии.")?;
    if Some(published) <= version(current) {
        return Ok(None);
    }
    let asset = |matches: &dyn Fn(&str) -> bool| {
        release["assets"].as_array()?.iter().find_map(|asset| {
            let name = asset["name"].as_str()?;
            let url = asset["browser_download_url"].as_str()?;
            (matches(name) && !name.contains(['/', '\\']) && url.starts_with(source))
                .then(|| (name.to_owned(), url.to_owned()))
        })
    };
    let (file, installer_url) = asset(&|name| name.ends_with(suffix))
        .ok_or("В новом выпуске нет установщика для этой системы.")?;
    let (_, checksums_url) =
        asset(&|name| name == CHECKSUMS).ok_or("В новом выпуске нет контрольных сумм.")?;
    Ok(Some(Release {
        version: tag.trim_start_matches('v').to_owned(),
        file,
        installer_url,
        checksums_url,
    }))
}

fn expected_checksum<'a>(checksums: &'a str, file: &str) -> Option<&'a str> {
    checksums.lines().find_map(|line| {
        let (checksum, name) = line.split_once(char::is_whitespace)?;
        (name.trim_start().trim_start_matches('*') == file && checksum.len() == 64)
            .then_some(checksum)
    })
}

/// The file gets its final name only after the checksum has matched.
async fn download(
    release: &Release,
    folder: &Path,
    progress: impl FnMut(u8),
) -> Result<PathBuf, String> {
    let client = client()?;
    let checksums = get(&client, &release.checksums_url)
        .await?
        .text()
        .await
        .map_err(network)?;
    let expected = expected_checksum(&checksums, &release.file)
        .ok_or("В списке контрольных сумм нет нужного файла.")?;

    let response = get(&client, &release.installer_url).await?;
    let partial = folder.join(format!("{}.part", release.file));
    let result = match save(response, &partial, progress).await {
        Ok(actual) if actual.eq_ignore_ascii_case(expected) => {
            let path = folder.join(&release.file);
            fs::rename(&partial, &path).map(|()| path).map_err(disk)
        }
        Ok(_) => Err("Контрольная сумма не совпала. Файл не сохранён.".into()),
        Err(error) => Err(error),
    };
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

fn disk(error: std::io::Error) -> String {
    format!("Не удалось сохранить обновление: {error}")
}

/// Writes the body to the file and returns its SHA-256.
async fn save(
    mut response: reqwest::Response,
    path: &Path,
    mut progress: impl FnMut(u8),
) -> Result<String, String> {
    let total = response.content_length().unwrap_or(0);
    let mut output = fs::File::create(path).map_err(disk)?;
    let mut hasher = Sha256::new();
    let (mut received, mut shown) = (0_u64, 0);
    while let Some(part) = response
        .chunk()
        .await
        .map_err(|_| "Загрузка прервалась. Попробуйте ещё раз.")?
    {
        received += part.len() as u64;
        if total.max(received) > MAX_INSTALLER_BYTES {
            return Err("Файл обновления слишком большой.".into());
        }
        hasher.update(&part);
        output.write_all(&part).map_err(disk)?;
        let percent = (received * 100).checked_div(total).unwrap_or(0).min(100) as u8;
        if percent != shown {
            shown = percent;
            progress(percent);
        }
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn downloads_folder() -> PathBuf {
    let home = std::env::var_os(if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    });
    home.map(|home| PathBuf::from(home).join("Downloads"))
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    fn release(tag: &str, source: &str) -> Value {
        let asset =
            |name: &str| json!({"name": name, "browser_download_url": format!("{source}{name}")});
        json!({"tag_name": tag, "assets": [asset("telegram-my-id_0.3.0_amd64.deb"), asset(CHECKSUMS)]})
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(version("v0.10.0") > version("0.9.9"));
        assert_eq!(version("1.2"), None);
        assert_eq!(version("1.2.3-beta"), None);
    }

    #[test]
    fn only_a_newer_release_with_a_file_for_this_system_is_offered() {
        let data = release("v0.3.0", DOWNLOADS);
        let found = pick(&data, "0.2.0", "_amd64.deb", DOWNLOADS).expect("release");
        assert_eq!(found.expect("newer").version, "0.3.0");
        for current in ["0.3.0", "0.4.0"] {
            assert_eq!(pick(&data, current, "_amd64.deb", DOWNLOADS), Ok(None));
        }
        assert!(pick(&data, "0.2.0", "-macos-universal.dmg", DOWNLOADS).is_err());
        let foreign = release("v0.3.0", "https://example.com/");
        assert!(pick(&foreign, "0.2.0", "_amd64.deb", DOWNLOADS).is_err());
    }

    fn serve(checksum: String, body: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let address = format!("http://{}/", listener.local_addr().expect("address"));
        thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.expect("connection");
                let mut request = String::new();
                let mut lines = BufReader::new(stream.try_clone().expect("stream"));
                lines.read_line(&mut request).expect("request");
                let mut header = String::new();
                while lines.read_line(&mut header).expect("header") > 2 {
                    header.clear();
                }
                let data = if request.contains(CHECKSUMS) {
                    format!("{checksum}  telegram-my-id_0.3.0_amd64.deb\n").into_bytes()
                } else {
                    body.to_vec()
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    data.len()
                );
                stream.write_all(head.as_bytes()).expect("head");
                stream.write_all(&data).expect("data");
            }
        });
        address
    }

    #[tokio::test]
    async fn a_download_is_kept_only_when_its_checksum_matches() {
        const BODY: &[u8] = b"installer";
        let good: String = Sha256::digest(BODY)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let folder =
            std::env::temp_dir().join(format!("telegram-my-id-update-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        for (checksum, valid) in [(good, true), ("0".repeat(64), false)] {
            let source = serve(checksum, BODY);
            let found = pick(&release("v0.3.0", &source), "0.2.0", "_amd64.deb", &source)
                .expect("release")
                .expect("newer");
            let result = download(&found, &folder, |_| {}).await;
            assert_eq!(result.is_ok(), valid);
            if let Ok(path) = result {
                assert_eq!(fs::read(&path).expect("file"), BODY);
                fs::remove_file(path).expect("cleanup");
            }
            assert_eq!(fs::read_dir(&folder).expect("folder").count(), 0);
        }
        fs::remove_dir(folder).expect("cleanup");
    }
}
