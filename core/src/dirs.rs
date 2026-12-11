use std::{
    env,
    path::{MAIN_SEPARATOR, PathBuf},
};

use rustix::net::SocketAddrUnix;

#[must_use]
pub fn data_dir() -> PathBuf {
    let mut dir = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("/tmp/data"));
    dir.reserve("/clipboard-history/buckets/(1024, 2048]".len());
    dir.push("clipboard-history");
    dir
}

#[must_use]
pub fn socket_file() -> PathBuf {
    if let Some(s) = env::var_os("RINGBOARD_SOCK") {
        return PathBuf::from(s);
    }

    let mut file = PathBuf::with_capacity("/tmp/.ringboard/username/server.sock".len());
    push_sockets_prefix(&mut file);
    file.push("server.sock");
    file
}

#[must_use]
pub fn paste_socket_file() -> PathBuf {
    if let Some(s) = env::var_os("PASTE_SOCK") {
        return PathBuf::from(s);
    }

    let mut file = PathBuf::with_capacity("/tmp/.ringboard/username/paste.sock".len());
    push_sockets_prefix(&mut file);
    file.push("paste.sock");
    file
}

pub fn push_sockets_prefix(file: &mut PathBuf) {
    push_sockets_prefix_with(file, dirs::runtime_dir(), dirs::home_dir);
}

fn push_sockets_prefix_with(
    file: &mut PathBuf,
    runtime_dir: Option<PathBuf>,
    home_dir: impl FnOnce() -> Option<PathBuf>,
) {
    if let Some(mut dir) = runtime_dir {
        dir.push("ringboard");
        if SocketAddrUnix::new(dir.join("server.sock")).is_ok() {
            #[allow(clippy::path_buf_push_overwrite)]
            file.push(dir);
            return;
        }
    }

    #[allow(clippy::path_buf_push_overwrite)]
    file.push("/tmp/.ringboard");
    file.push(
        home_dir()
            .as_deref()
            .map(|p| p.to_string_lossy())
            .as_deref()
            .and_then(|p| p.rsplit(MAIN_SEPARATOR).next())
            .unwrap_or("default"),
    );
}

#[must_use]
pub fn config_file_dir() -> PathBuf {
    let mut dir = dirs::config_local_dir().unwrap_or_else(|| PathBuf::from("/tmp/config"));
    dir.reserve("/ringboard/wayland.toml".len());
    dir.push("ringboard");
    dir
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::push_sockets_prefix_with;

    #[test]
    fn prefers_runtime_dir_when_available() {
        let mut path = PathBuf::new();
        push_sockets_prefix_with(&mut path, Some(PathBuf::from("/run/user/1000")), || {
            panic!("home_dir should not be queried when runtime_dir is present")
        });
        path.push("server.sock");
        assert_eq!(path, PathBuf::from("/run/user/1000/ringboard/server.sock"));
    }

    #[test]
    fn falls_back_to_tmp_when_runtime_dir_missing() {
        let mut path = PathBuf::new();
        push_sockets_prefix_with(&mut path, None, || Some(PathBuf::from("/home/alice")));
        path.push("paste.sock");
        assert_eq!(path, PathBuf::from("/tmp/.ringboard/alice/paste.sock"));
    }

    #[test]
    fn falls_back_to_tmp_when_runtime_dir_exceeds_unix_socket_limit() {
        let long_runtime = PathBuf::from(format!("/{}", "a".repeat(87)));
        assert_eq!(long_runtime.as_os_str().len(), 88);

        let mut path = PathBuf::new();
        push_sockets_prefix_with(&mut path, Some(long_runtime), || {
            Some(PathBuf::from("/home/alice"))
        });
        path.push("server.sock");
        assert_eq!(path, PathBuf::from("/tmp/.ringboard/alice/server.sock"));
        assert!(rustix::net::SocketAddrUnix::new(&path).is_ok());
    }
}
