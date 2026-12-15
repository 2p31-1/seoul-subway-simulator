#[cfg(any(target_os = "macos", test))]
mod server;

#[cfg(target_os = "macos")]
fn launch() -> Result<(), Box<dyn std::error::Error>> {
    use std::env;
    use std::ffi::{c_char, c_int, CString};

    extern "C" {
        fn seoul_window(url: *const c_char, test: *const c_char, image: *const c_char) -> c_int;
    }

    // Resolve the resources relative to the executable even when Finder
    // launches a moved or renamed application from another working directory.
    let executable = env::current_exe()?;
    let bundle = executable.parent().unwrap().join("../Resources/game");
    let args: Vec<String> = env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with("-psn_"))
        .collect();
    let (client, script, output) = match args.as_slice() {
        [] => (bundle, "", ""),
        #[cfg(debug_assertions)]
        [flag, png] if flag == "--smoke" => (bundle, include_str!("smoke.js"), png.as_str()),
        #[cfg(debug_assertions)]
        [flag, dir] if flag == "--client" => (dir.into(), "", ""),
        _ => return Err("Unsupported launch options".into()),
    };
    let address = server::start(&client)?;
    let query = if script.is_empty() {
        ""
    } else if client.join("wasm/rail_core.wasm").is_file() {
        "?route=Kc&station=%EC%84%9C%EB%B9%99%EA%B3%A0&dir=1&wasm=1"
    } else {
        "?route=Kc&station=%EC%84%9C%EB%B9%99%EA%B3%A0&dir=1"
    };
    let url = CString::new(format!("http://{address}/{query}"))?;
    let probe = CString::new(script)?;
    let image = CString::new(output)?;
    eprintln!("Seoul Subway HTTP {address}");
    // The strings are borrowed only for this call on the macOS main thread.
    let status = unsafe { seoul_window(url.as_ptr(), probe.as_ptr(), image.as_ptr()) };
    if status != 0 {
        return Err("WebKit session failed".into());
    }
    Ok(())
}

fn main() {
    #[cfg(target_os = "macos")]
    if let Err(err) = launch() {
        eprintln!("Seoul Subway: {err}");
        std::process::exit(1);
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("The desktop window requires macOS 13 or later.");
        std::process::exit(1);
    }
}
