// Copyright © 2026 Reoptima. All rights reserved.
// An excerpt of the Vidinovi source, published for reading. No licence is granted.

/// The game's telemetry address the page connects to, `http://host[:port][/]`: the canonical URL and the observer's
/// `host:port` (the game's port 8111 when none is given), or the page's words for what is wrong (as
/// `liveRuntime.ts` `normalizeRuntimeUrl`, which the page runs before it asks).
pub(crate) fn runtime_url(text: &str) -> Result<(String, String), &'static str> {
    const ADDRESS: &str = "common-enter-an-address-for-example";
    const PLAIN: &str = "common-an-http-address-of-the";
    let text = text.trim();
    let (scheme, rest) = text.split_once("://").ok_or(ADDRESS)?;
    if !scheme.eq_ignore_ascii_case("http") {
        return Err(if scheme.is_empty() { ADDRESS } else { PLAIN });
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    if !(tail.is_empty() || tail == "/") || authority.contains('@') {
        return Err(PLAIN);
    }
    let (host, port) = match authority.strip_prefix('[') {
        Some(v6) => {
            let (inner, after) = v6.split_once(']').ok_or(ADDRESS)?;
            (
                format!("[{inner}]"),
                after.strip_prefix(':').unwrap_or(after),
            )
        }
        None => match authority.rsplit_once(':') {
            Some((host, port)) => (host.to_string(), port),
            None => (authority.to_string(), ""),
        },
    };
    if host.is_empty()
        || host == "[]"
        || !(port.is_empty() || port.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(ADDRESS);
    }
    let port: u64 = if port.is_empty() {
        8111
    } else {
        port.parse().map_err(|_| "common-a-port-from-1-to")?
    };
    if !(1..=65_535).contains(&port) {
        return Err("common-a-port-from-1-to");
    }
    let address = format!("{}:{port}", host.to_ascii_lowercase());
    Ok((format!("http://{address}/"), address))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's address of the game's telemetry, as `normalizeRuntimeUrl` makes it.
    #[test]
    fn the_games_address_is_one_plain_http_address() {
        assert_eq!(
            runtime_url(" http://localhost:8111/ ").unwrap(),
            ("http://localhost:8111/".into(), "localhost:8111".into())
        );
        assert_eq!(runtime_url("http://127.0.0.1").unwrap().1, "127.0.0.1:8111");
        assert_eq!(
            runtime_url("HTTP://Game.Local:80").unwrap().0,
            "http://game.local:80/"
        );
        assert_eq!(runtime_url("http://[::1]:8111/").unwrap().1, "[::1]:8111");
        for (bad, why) in [
            ("localhost:8111", "common-enter-an-address-for-example"),
            ("https://localhost:8111/", "common-an-http-address-of-the"),
            (
                "http://user:pw@localhost:8111/",
                "common-an-http-address-of-the",
            ),
            (
                "http://localhost:8111/state",
                "common-an-http-address-of-the",
            ),
            (
                "http://localhost:8111/?x=1",
                "common-an-http-address-of-the",
            ),
            ("http://localhost:70000/", "common-a-port-from-1-to"),
            ("http://localhost:0/", "common-a-port-from-1-to"),
            ("http://:8111/", "common-enter-an-address-for-example"),
        ] {
            assert_eq!(runtime_url(bad), Err(why), "{bad}");
        }
    }
}
