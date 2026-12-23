use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use super::Progress;

type Res<T> = Result<T, String>;

/// A pinned download. The checksum guarantees that exactly this file is used.
struct Asset {
    file: &'static str,
    url: &'static str,
    sha256: &'static str,
    size: u64,
}

const PROGRAM_CUDA: Asset = Asset {
    file: "whisper-cuda.zip",
    url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-win-cuda-12.4.0-x64.zip",
    sha256: "34f872ce724ca1ff0a4afca481853e5ee74250f8cb22153e499f953562846039",
    size: 735_571_214,
};
const PROGRAM_CPU: Asset = Asset {
    file: "whisper-cpu.zip",
    url: "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip",
    sha256: "ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b",
    size: 9_168_428,
};
/// Measured on Tamil and English speech: clearly better at Tamil than the faster "turbo".
const MODEL: Asset = Asset {
    file: "ggml-large-v3-q5_0.bin",
    url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-q5_0.bin",
    sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
    size: 1_081_140_203,
};
/// Finds where people are speaking.
const VOICE_MODEL: Asset = Asset {
    file: "ggml-silero-v6.2.0.bin",
    url: "https://huggingface.co/ggml-org/whisper-vad/resolve/main/ggml-silero-v6.2.0.bin",
    sha256: "2aa269b785eeb53a82983a20501ddf7c1d9c48e33ab63a41391ac6c9f7fb6987",
    size: 885_098,
};

const NEEDED: [&str; 2] = ["whisper-cli.exe", "whisper-vad-speech-segments.exe"];
const NEEDED_LIBRARIES: [&str; 4] = ["ggml", "whisper", "cu", "nvrtc"];

pub struct Engine {
    directory: PathBuf,
}

impl Engine {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    pub fn has_nvidia_gpu() -> bool {
        std::env::var_os("SystemRoot")
            .is_some_and(|root| Path::new(&root).join("System32/nvcuda.dll").exists())
    }

    fn program() -> &'static Asset {
        if Self::has_nvidia_gpu() { &PROGRAM_CUDA } else { &PROGRAM_CPU }
    }

    fn assets() -> [&'static Asset; 3] {
        [Self::program(), &MODEL, &VOICE_MODEL]
    }

    pub fn download_size() -> u64 {
        Self::assets().iter().map(|a| a.size).sum()
    }

    pub fn cli(&self) -> PathBuf {
        self.directory.join("bin").join(NEEDED[0])
    }
    pub fn voice_detector(&self) -> PathBuf {
        self.directory.join("bin").join(NEEDED[1])
    }
    pub fn model(&self) -> PathBuf {
        self.directory.join(MODEL.file)
    }
    pub fn voice_model(&self) -> PathBuf {
        self.directory.join(VOICE_MODEL.file)
    }

    pub fn is_ready(&self) -> bool {
        [self.cli(), self.voice_detector(), self.model(), self.voice_model()]
            .iter()
            .all(|p| p.exists())
    }

    /// Downloads whatever is missing. Safe to repeat: finished parts are kept.
    pub fn install(&self, progress: &Progress) -> Res<()> {
        fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let total = Self::download_size();
        let mut done = 0;
        progress.set(0, total);
        for asset in Self::assets() {
            let target = self.directory.join(asset.file);
            let is_program = asset.file == Self::program().file;
            let installed = if is_program { self.cli().exists() } else { target.exists() };
            if !installed {
                self.download(asset, &target, |n| progress.set(done + n, total), progress)?;
                if is_program {
                    self.unpack(&target)?;
                    fs::remove_file(&target).map_err(|e| e.to_string())?;
                }
            }
            done += asset.size;
            progress.set(done, total);
        }
        Ok(())
    }

    /// Continues a partial download, and only accepts a file with the right checksum.
    fn download(
        &self,
        asset: &Asset,
        target: &Path,
        report: impl Fn(u64),
        progress: &Progress,
    ) -> Res<()> {
        let disk = |e: std::io::Error| format!("Could not save the download. {e}");
        let part = target.with_extension("part");
        let mut have = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        if have > asset.size {
            fs::remove_file(&part).map_err(disk)?;
            have = 0;
        }
        if have < asset.size {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_connect(Some(Duration::from_secs(20)))
                .timeout_recv_response(Some(Duration::from_secs(60)))
                // Windows' own certificate store, so company networks work too.
                .tls_config(
                    TlsConfig::builder()
                        .provider(TlsProvider::NativeTls)
                        .root_certs(RootCerts::PlatformVerifier)
                        .build(),
                )
                .build()
                .into();
            let response = agent
                .get(asset.url)
                .header("Range", format!("bytes={have}-"))
                .call()
                .map_err(|e| format!("Download failed. {e}"))?;
            let resumed = response.status().as_u16() == 206;
            if !resumed {
                have = 0;
            }
            let mut file = OpenOptions::new()
                .create(true)
                .write(true)
                .append(resumed)
                .truncate(!resumed)
                .open(&part)
                .map_err(disk)?;
            let mut body = response.into_body().into_reader();
            let mut buffer = vec![0; 256 * 1024];
            loop {
                progress.check()?;
                let count = body
                    .read(&mut buffer)
                    .map_err(|e| format!("The download was interrupted. Try again to continue it. {e}"))?;
                if count == 0 {
                    break;
                }
                have += count as u64;
                if have > asset.size {
                    break; // the checksum below rejects it
                }
                file.write_all(&buffer[..count]).map_err(disk)?;
                report(have);
            }
            file.flush().map_err(disk)?;
            if have < asset.size {
                return Err("The download was interrupted. Try again to continue it.".into());
            }
        }

        let mut hash = Sha256::new();
        let mut file = File::open(&part).map_err(disk)?;
        let mut buffer = vec![0; 1024 * 1024];
        loop {
            progress.check()?;
            let count = file.read(&mut buffer).map_err(disk)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        drop(file);
        let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if actual != asset.sha256 {
            fs::remove_file(&part).map_err(disk)?;
            return Err("A downloaded file was damaged and has been removed. Try again.".into());
        }
        fs::rename(&part, target).map_err(disk)
    }

    fn unpack(&self, archive: &Path) -> Res<()> {
        let failed = |e: String| format!("Could not unpack the speech program. {e}");
        let staging = self.directory.join("bin.part");
        let _ = fs::remove_dir_all(&staging);
        fs::create_dir_all(&staging).map_err(|e| failed(e.to_string()))?;
        let file = File::open(archive).map_err(|e| failed(e.to_string()))?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| failed(e.to_string()))?;
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).map_err(|e| failed(e.to_string()))?;
            // Only the bare file name is used, so an entry cannot escape the folder.
            let path = entry.name().map_err(|e| failed(e.to_string()))?.into_owned();
            let name = path.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
            let library = name.ends_with(".dll")
                && NEEDED_LIBRARIES.iter().any(|prefix| name.starts_with(prefix));
            if NEEDED.contains(&name.as_str()) || library {
                let mut out = File::create(staging.join(&name)).map_err(|e| failed(e.to_string()))?;
                std::io::copy(&mut entry, &mut out).map_err(|e| failed(e.to_string()))?;
            }
        }
        let target = self.directory.join("bin");
        let _ = fs::remove_dir_all(&target);
        fs::rename(&staging, &target).map_err(|e| failed(e.to_string()))
    }
}
