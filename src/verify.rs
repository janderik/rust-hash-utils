use std::fs;
use std::io;

pub fn verify_file_hash(path: &str, expected: &str, algorithm: &str) -> io::Result<bool> {
    let data = fs::read(path)?;
    Ok(crate::hash::verify_hash(&data, expected, algorithm))
}

pub fn compare_files(path1: &str, path2: &str, algorithm: &str) -> io::Result<bool> {
    let data1 = fs::read(path1)?;
    let data2 = fs::read(path2)?;

    let hash1 = compute_hash(&data1, algorithm);
    let hash2 = compute_hash(&data2, algorithm);

    Ok(hash1 == hash2)
}

fn compute_hash(data: &[u8], algorithm: &str) -> String {
    use md5::Md5;
    use sha1::Sha1;
    use sha2::{Digest, Sha256, Sha512};

    match algorithm.to_lowercase().as_str() {
        "md5" => {
            let mut hasher = Md5::new();
            hasher.update(data);
            format!("{:x}", hasher.finalize())
        }
        "sha1" => {
            let mut hasher = Sha1::new();
            hasher.update(data);
            format!("{:x}", hasher.finalize())
        }
        "sha256" => {
            let mut hasher = Sha256::new();
            hasher.update(data);
            format!("{:x}", hasher.finalize())
        }
        "sha512" => {
            let mut hasher = Sha512::new();
            hasher.update(data);
            format!("{:x}", hasher.finalize())
        }
        _ => String::new(),
    }
}
