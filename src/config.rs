use laravel::config::Section;

/// The reverse proxies whose `X-Forwarded-*` headers the game believes, so that a game behind
/// nginx serves `https://` track links and rate-limits each player rather than the proxy.
#[derive(Clone, Section)]
pub struct Proxies {
    /// IP addresses or networks, such as `127.0.0.1,192.168.1.0/24`, or `*` for any proxy.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}

/// Where browsers reach Reverb. Read at runtime, so a prebuilt asset bundle works anywhere.
#[derive(Clone, Section)]
pub struct Echo {
    /// The Reverb origin browsers connect to, such as `https://blindtest.example.com` behind a
    /// TLS proxy. Without it, browsers use the address the game publishes events to.
    #[env("REVERB_BROWSER_URL")]
    pub url: Option<String>,
}
