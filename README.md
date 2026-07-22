# Rust Hash Utils

A fast hash computation and verification tool written in Rust.

## Features

- Compute MD5, SHA1, SHA256, SHA512 hashes
- Verify file hashes against known values
- Compare hashes between files
- stdin hashing support
- Batch processing
- Colored terminal output
- JSON output support

## Installation

```bash
cargo install --path .
```

## Usage

### Hash a file
```bash
rust-hash-utils hash myfile.txt
rust-hash-utils hash myfile.txt -a sha256 -a md5
rust-hash-utils hash myfile.txt --json
```

### Verify a hash
```bash
rust-hash-utils verify myfile.txt "abc123..." -a sha256
```

### Compare two files
```bash
rust-hash-utils compare file1.txt file2.txt -a sha256
```

### Hash stdin
```bash
echo "hello" | rust-hash-utils stdin -a sha256
cat file.txt | rust-hash-utils stdin -a md5 -a sha1
```

### Batch hash
```bash
rust-hash-utils batch file1.txt file2.txt file3.txt
rust-hash-utils batch *.txt -a sha256 -a md5 --json
```

## Building from Source

```bash
git clone https://github.com/janderik/rust-hash-utils.git
cd rust-hash-utils
cargo build --release
```

## License

MIT
