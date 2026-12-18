use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use std::{
    env,
    error::Error,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn read_envelope(path: &Path) -> Result<String, Box<dyn Error>> {
    const LIMIT: u64 = 16 * 1024;
    let mut encoded = String::new();
    File::open(path)?
        .take(LIMIT + 1)
        .read_to_string(&mut encoded)?;
    if encoded.len() as u64 > LIMIT {
        return Err("Signing envelope exceeds the expected size".into());
    }
    Ok(String::from_utf8(STANDARD.decode(encoded.trim())?)?)
}

fn verify(version: &str, key_path: &Path, artifact: &Path) -> Result<(), Box<dyn Error>> {
    let public_key = PublicKey::decode(&read_envelope(key_path)?)?;
    let mut signature_path = artifact.as_os_str().to_os_string();
    signature_path.push(".sig");
    let envelope = read_envelope(Path::new(&signature_path))
        .map_err(|error| format!("Cannot read package signature: {error}"))?;
    let signature = Signature::decode(&envelope)?;
    let mut verifier = public_key.verify_stream(&signature)?;
    let mut payload = File::open(artifact)?;
    let mut buffer = [0; 65536];
    loop {
        let count = payload.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        verifier.update(&buffer[..count]);
    }
    verifier.finalize()?;

    // Both fields come from the cryptographically verified Tauri trusted comment.
    let fields = signature.trusted_comment().split('\t');
    let mut versions = fields
        .clone()
        .filter_map(|field| field.strip_prefix("version:"));
    if versions.next() != Some(version) || versions.next().is_some() {
        return Err("Signed version does not match the expected release".into());
    }
    let filename = artifact
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Expected a UTF-8 artifact filename")?;
    let mut filenames = fields.filter_map(|field| field.strip_prefix("file:"));
    if filenames.next() != Some(filename) || filenames.next().is_some() {
        return Err("Signed filename does not match the artifact".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [version, public_key, artifact] = args.as_slice() else {
        eprintln!("Usage: aegis-update-verify VERSION TRUSTED_PUBLIC_KEY ARTIFACT");
        return ExitCode::from(2);
    };
    let artifact = PathBuf::from(artifact);
    let result = version
        .to_str()
        .filter(|version| !version.is_empty())
        .ok_or_else(|| "Expected a nonempty UTF-8 version".into())
        .and_then(|version| verify(version, Path::new(public_key), &artifact));
    match result {
        Ok(()) => {
            println!("Verified {}", artifact.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Update verification failed: {error}");
            ExitCode::FAILURE
        }
    }
}
