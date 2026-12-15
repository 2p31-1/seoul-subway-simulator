// Static files only. WebKit needs an HTTP origin for module scripts and fetch.
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

pub fn start(client: &Path) -> io::Result<SocketAddr> {
    let root = client.canonicalize()?;
    for file in ["index.html", "data/seoul.json"] {
        if !root.join(file).is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Missing {file} in {}", root.display()),
            ));
        }
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let addr = listener.local_addr()?;
    // One slow request must not block streaming the scenery or audio.
    // Call accept on six handles to the same socket, with a fixed thread limit.
    for i in 0..6 {
        let listener = listener.try_clone()?;
        let root = root.clone();
        std::thread::Builder::new()
            .name(format!("assets-{i}"))
            .spawn(move || {
                for mut stream in listener.incoming().flatten() {
                    let _ = serve(&mut stream, &root, addr);
                }
            })?;
    }
    Ok(addr)
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let relative = target.split('?').next()?.strip_prefix('/')?;
    let mut bytes = relative.bytes();
    let mut decoded = Vec::with_capacity(relative.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' {
            let hi = (bytes.next()? as char).to_digit(16)?;
            let lo = (bytes.next()? as char).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            byte
        });
    }
    let path = std::str::from_utf8(&decoded).ok()?;
    let file = Path::new(if path.is_empty() { "index.html" } else { path });
    if path.contains(['\\', '\0'])
        || file
            .components()
            .any(|p| !matches!(p, Component::Normal(_)))
    {
        return None;
    }
    let real = root.join(file).canonicalize().ok()?;
    (real.starts_with(root) && real.is_file()).then_some(real)
}

// Single byte ranges (including suffix and open-ended ranges) for WebKit media.
fn byte_range(header: &str, size: u64) -> Option<(u64, u64)> {
    let (left, right) = header.strip_prefix("bytes=")?.split_once('-')?;
    let end = size.checked_sub(1)?;
    if left.is_empty() {
        let count = right.parse::<u64>().ok()?;
        return (count > 0).then_some((size.saturating_sub(count), end));
    }
    let first = left.parse().ok()?;
    let last = if right.is_empty() {
        end
    } else {
        end.min(right.parse().ok()?)
    };
    (first <= last).then_some((first, last))
}

fn error(stream: &mut TcpStream, status: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
}

fn serve(stream: &mut TcpStream, root: &Path, addr: SocketAddr) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(20)))?;
    let mut reader = BufReader::new((&*stream).take(16 * 1024));
    let mut headers = String::new();
    loop {
        let at = headers.len();
        if reader.read_line(&mut headers)? == 0 {
            return error(stream, "400 Bad Request");
        }
        if &headers[at..] == "\r\n" {
            break;
        }
    }
    let mut lines = headers.lines();
    let mut request = lines.next().unwrap_or_default().split_ascii_whitespace();
    let head = match request.next() {
        Some("GET") => false,
        Some("HEAD") => true,
        _ => return error(stream, "405 Method Not Allowed\r\nAllow: GET, HEAD"),
    };
    let target = request.next().unwrap_or_default();
    let mut host = None;
    let mut range = None;
    for (key, value) in lines.filter_map(|s| s.split_once(':')) {
        if key.eq_ignore_ascii_case("host") && host.replace(value.trim()).is_some() {
            return error(stream, "400 Bad Request");
        }
        if key.eq_ignore_ascii_case("range") {
            range = Some(value.trim());
        }
    }
    if host != Some(addr.to_string().as_str()) {
        return error(stream, "403 Forbidden");
    }
    let Some(path) = resolve(root, target) else {
        return error(stream, "404 Not Found");
    };
    let mut file = File::open(&path)?;
    let size = file.metadata()?.len();
    let (status, count, partial) = if let Some(value) = range {
        let Some((first, last)) = byte_range(value, size) else {
            return error(
                stream,
                &format!("416 Range Not Satisfiable\r\nContent-Range: bytes */{size}"),
            );
        };
        file.seek(SeekFrom::Start(first))?;
        (
            "206 Partial Content",
            last - first + 1,
            format!("Content-Range: bytes {first}-{last}/{size}\r\n"),
        )
    } else {
        ("200 OK", size, String::new())
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {count}\r\n\
        {partial}Accept-Ranges: bytes\r\nConnection: close\r\n\
        Cross-Origin-Resource-Policy: same-origin\r\nX-Content-Type-Options: nosniff\r\n\
        Content-Security-Policy: connect-src 'self' blob: data:; frame-ancestors 'none'\r\n\r\n",
        mime(&path)
    )?;
    if !head {
        io::copy(&mut file.take(count), stream)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Fixture {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let name = format!(
                "test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target")
                .join(name);
            fs::create_dir_all(path.join("data")).unwrap();
            fs::write(path.join("index.html"), "menu").unwrap();
            fs::write(path.join("data/seoul.json"), "{}").unwrap();
            fs::write(path.join("data/한.wav"), b"abcdefgh").unwrap();
            Fixture(path.canonicalize().unwrap())
        }

        fn query(&self, line: &str, extra: &str) -> String {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            let mut client = TcpStream::connect(addr).unwrap();
            write!(client, "{line} HTTP/1.1\r\nHost: {addr}\r\n{extra}\r\n").unwrap();
            let (mut stream, _) = listener.accept().unwrap();
            serve(&mut stream, &self.0, addr).unwrap();
            drop(stream);
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            response
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn homepage_query_and_head() {
        let root = Fixture::new();
        let menu = root.query("GET /?route=K1&dir=1", "");
        assert!(menu.starts_with("HTTP/1.1 200 OK"));
        assert!(menu.ends_with("\r\n\r\nmenu"));
        let metadata = root.query("HEAD /data/seoul.json", "");
        assert!(metadata.contains("Content-Type: application/json\r\nContent-Length: 2"));
        assert!(metadata.ends_with("\r\n\r\n"));
    }

    #[test]
    fn media_ranges() {
        let root = Fixture::new();
        let path = "GET /data/%ED%95%9C.wav";
        let answer = root.query(path, "Range: bytes=2-5\r\n");
        assert!(answer.starts_with("HTTP/1.1 206"));
        assert!(answer.contains("Content-Range: bytes 2-5/8"));
        assert!(answer.ends_with("\r\n\r\ncdef"));
        assert!(root
            .query(path, "range: bytes=-2\r\n")
            .ends_with("\r\n\r\ngh"));
        assert!(root
            .query(path, "Range: bytes=5-\r\n")
            .ends_with("\r\n\r\nfgh"));
        for value in ["99-", "6-4", "-0", "0-2,5-7"] {
            let invalid = root.query(path, &format!("Range: bytes={value}\r\n"));
            assert!(invalid.starts_with("HTTP/1.1 416"));
            assert!(invalid.contains("Content-Range: bytes */8"));
        }
        assert_eq!(byte_range("bytes=0-200", 8), Some((0, 7)));
        assert_eq!(byte_range("bytes=0-1", 0), None);
    }

    #[test]
    fn restrict_to_client_and_http_origin() {
        let root = Fixture::new();
        for path in [
            "/../Cargo.toml",
            "/%2E%2E%2fCargo.toml",
            "//index.html",
            "/%00",
            "/%zz",
            "/missing.bin",
        ] {
            assert!(root
                .query(&format!("GET {path}"), "")
                .starts_with("HTTP/1.1 404"));
        }
        #[cfg(unix)]
        {
            let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
            std::os::unix::fs::symlink(manifest, root.0.join("link")).unwrap();
            assert!(root.query("GET /link", "").starts_with("HTTP/1.1 404"));
        }
        assert!(root.query("POST /", "").starts_with("HTTP/1.1 405"));
        assert!(root
            .query("GET /", "Host: example.invalid\r\n")
            .starts_with("HTTP/1.1 400"));
    }

    #[test]
    fn asset_types() {
        for (file, kind) in [
            ("rail_core.wasm", "application/wasm"),
            ("scene.bin", "application/octet-stream"),
            ("game.js", "text/javascript"),
            ("rail.woff2", "font/woff2"),
            ("train.webp", "image/webp"),
            ("field.wav", "audio/wav"),
        ] {
            assert!(mime(Path::new(file)).starts_with(kind));
        }
    }
}
