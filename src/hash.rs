use md5::Md5;
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

#[derive(Serialize)]
pub struct HashResults {
    pub hashes: Vec<(String, String)>,
}

pub fn compute_file_hash(path: &str, algorithms: &[String]) -> io::Result<HashResults> {
    let data = fs::read(path)?;
    Ok(compute_hashes(&data, algorithms))
}

pub fn compute_stdin_hash(algorithms: &[String]) -> io::Result<HashResults> {
    let mut data = Vec::new();
    io::stdin().read_to_end(&mut data)?;
    Ok(compute_hashes(&data, algorithms))
}

fn compute_hashes(data: &[u8], algorithms: &[String]) -> HashResults {
    let mut results = Vec::new();

    for algo in algorithms {
        let hash = match algo.to_lowercase().as_str() {
            "md5" => compute_md5(data),
            "sha1" => compute_sha1(data),
            "sha256" => compute_sha256(data),
            "sha512" => compute_sha512(data),
            _ => continue,
        };
        results.push((algo.clone(), hash));
    }

    HashResults { hashes: results }
}

fn compute_md5(data: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn compute_sha1(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn compute_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn compute_sha512(data: &[u8]) -> String {
    let mut hasher = Sha512::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

pub fn verify_hash(data: &[u8], expected: &str, algorithm: &str) -> bool {
    let actual = match algorithm.to_lowercase().as_str() {
        "md5" => compute_md5(data),
        "sha1" => compute_sha1(data),
        "sha256" => compute_sha256(data),
        "sha512" => compute_sha512(data),
        _ => return false,
    };
    actual.eq_ignore_ascii_case(expected)
}
