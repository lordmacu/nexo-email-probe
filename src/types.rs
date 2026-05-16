//! Pure data types shared across `imap_conn`, `smtp_conn`,
//! `provider_hint`, and `spf_dkim`. Migrated from
//! `nexo-plugin-email` (Phase 81.20.x F0). Plugin still
//! owns its richer `EmailAccountConfig` / `EmailFolders` /
//! `EmailFilters` types — only the four endpoint/transport
//! primitives + `SmtpEnvelope` move here.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmailProvider {
    Gmail,
    Outlook,
    Yahoo,
    Icloud,
    Custom,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct ImapEndpoint {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_imap_tls")]
    pub tls: TlsMode,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SmtpEndpoint {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_smtp_tls")]
    pub tls: TlsMode,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TlsMode {
    Plain,
    Starttls,
    ImplicitTls,
}

/// SMTP envelope (`MAIL FROM` + `RCPT TO` list including BCC).
/// Carried separately from the raw MIME body so BCC recipients
/// don't leak into headers. Persisted alongside the raw RFC 5322
/// bytes in the plugin's outbound queue.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmtpEnvelope {
    pub from: String,
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
}

fn default_imap_tls() -> TlsMode {
    TlsMode::ImplicitTls
}

fn default_smtp_tls() -> TlsMode {
    TlsMode::Starttls
}
