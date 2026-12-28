//! What the packaged voice server needs beside it, and that it finds it there.
//!
//! sherpa-onnx is linked as a library of its own: `sherpa-onnx-c-api`, and the
//! `onnxruntime` under it. The release ships both next to the program. Windows
//! looks there by itself. Linux and macOS search the system's folders only, and
//! the program would end with "error while loading shared libraries", so it is
//! told: `$ORIGIN` and `@loader_path` are the folder it lies in, wherever that is.
//!
//! sherpa-onnx brings the ONNX Runtime of its own release day. Microsoft's
//! newest one takes its place: same interface, with the memory fixes since.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match os.as_str() {
        // -z origin marks the program as one that needs `$ORIGIN` worked out.
        "linux" => {
            println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
            println!("cargo:rustc-link-arg=-Wl,-z,origin");
        }
        "macos" => println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path"),
        _ => {}
    }
    #[cfg(feature = "local-onnx")]
    if let Err(why) = runtime::put(&os) {
        panic!("ONNX Runtime {}: {why}", runtime::VERSION);
    }
}

#[cfg(feature = "local-onnx")]
mod runtime {
    use sha2::{Digest, Sha256};
    use std::io::{Cursor, Read};
    use std::path::{Path, PathBuf};
    use std::{env, error::Error, fs};

    pub const VERSION: &str = "1.32.0";

    /// Its file at github.com/microsoft/onnxruntime with the SHA-256 listed
    /// there, the library in it, and what the library is called here. Intel
    /// Macs aren't made for any more: they keep the one sherpa-onnx brings.
    fn official(os: &str, arch: &str) -> Option<[&'static str; 4]> {
        Some(match (os, arch) {
            ("windows", "x86_64") => [
                "win-x64-1.32.0.zip",
                "aaa1d04fcf86bd31e84b90bc0cbde80e632bd0720dcc5d8ba05c4fe45c09d127",
                "lib/onnxruntime.dll",
                "onnxruntime.dll",
            ],
            ("linux", "x86_64") => [
                "linux-x64-1.32.0.tgz",
                "bb169b7e374731730d2ae406fb39de7be4b315f413a9132efe896261c31bb503",
                "lib/libonnxruntime.so.1.32.0",
                "libonnxruntime.so",
            ],
            ("linux", "aarch64") => [
                "linux-aarch64-1.32.0.tgz",
                "81a46251dd90da4122f4b9ceb4433f836fbc79ee1eddffca7c09033af81a1939",
                "lib/libonnxruntime.so.1.32.0",
                "libonnxruntime.so",
            ],
            ("macos", "aarch64") => [
                "osx-arm64-1.32.0.tgz",
                "8ddca23f532b9d4fbb279ba9b08dab6c0ac94fdc9aec2eb44a1db7049216c043",
                "lib/libonnxruntime.1.32.0.dylib",
                "libonnxruntime.dylib",
            ],
            _ => return None,
        })
    }

    /// Puts it where sherpa-onnx's build has just put its own: that one runs
    /// first, because this package depends on `sherpa-onnx-sys` itself.
    pub fn put(os: &str) -> Result<(), Box<dyn Error>> {
        let arch = env::var("CARGO_CFG_TARGET_ARCH")?;
        let Some([file, sha, inside, name]) = official(os, &arch) else {
            return Ok(());
        };
        let out = PathBuf::from(env::var("OUT_DIR")?);
        let profile = env::var("PROFILE")?;
        let programs = out.ancestors().find(|p| p.ends_with(&profile));
        let programs = programs.ok_or("no folder for the programs")?;
        let target = match env::var("CARGO_TARGET_DIR") {
            Ok(dir) => PathBuf::from(dir),
            Err(_) => programs.parent().ok_or("no target folder")?.to_owned(),
        };
        let kept = target.join(format!("onnxruntime-{VERSION}"));
        let library = kept.join(&sha[..12]).join(name);
        if !library.exists() {
            let bytes = fetch(file, sha)?;
            let found = unpack(file, &bytes, inside)?;
            fs::create_dir_all(library.parent().ok_or("no folder")?)?;
            fs::write(library.with_extension("part"), found)?;
            fs::rename(library.with_extension("part"), &library)?;
        }
        let mut places = vec![programs.join(name), programs.join("examples").join(name)];
        if os == "windows" {
            // Tests find it where it was unpacked. Elsewhere the program is
            // linked with that one, and would ask for it by another name.
            let unpacked = fs::read_dir(target.join("sherpa-onnx-prebuilt"));
            for dir in unpacked.into_iter().flatten().flatten() {
                places.push(dir.path().join("lib").join(name));
            }
        }
        for place in places.iter().filter(|p| p.exists()) {
            replace(&library, place)?;
        }
        Ok(())
    }

    fn replace(library: &Path, place: &Path) -> Result<(), Box<dyn Error>> {
        let same = |p: &Path| fs::metadata(p).map(|m| m.len()).ok();
        if same(library) != same(place) {
            fs::copy(library, place).map_err(|e| format!("{}: {e}", place.display()))?;
        }
        Ok(())
    }

    fn fetch(file: &str, sha: &str) -> Result<Vec<u8>, Box<dyn Error>> {
        let from = "https://github.com/microsoft/onnxruntime/releases/download";
        let url = format!("{from}/v{VERSION}/onnxruntime-{file}");
        let mut bytes = Vec::new();
        ureq::get(&url)
            .call()?
            .into_reader()
            .take(200 << 20)
            .read_to_end(&mut bytes)?;
        let got: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        match got == sha {
            true => Ok(bytes),
            false => Err(format!("{url} is not the file it should be ({got})").into()),
        }
    }

    fn unpack(file: &str, bytes: &[u8], inside: &str) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut found = Vec::new();
        if file.ends_with(".zip") {
            let mut all = zip::ZipArchive::new(Cursor::new(bytes))?;
            let name = all.file_names().flatten().find(|n| n.ends_with(inside));
            let name = name.ok_or("the library isn't in it")?.into_owned();
            all.by_name(&name)?.read_to_end(&mut found)?;
            return Ok(found);
        }
        let mut all = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
        for entry in all.entries()? {
            let mut entry = entry?;
            if entry.path()?.ends_with(inside) {
                entry.read_to_end(&mut found)?;
                return Ok(found);
            }
        }
        Err("the library isn't in it".into())
    }
}
