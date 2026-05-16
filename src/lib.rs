//! `nexo-email-probe` — IMAP/SMTP probe + provider hints +
//! SPF/DKIM alignment check, framework-agnostic.
//!
//! Extracted from `nexo-plugin-email` (Phase 81.20.x F0) so the
//! setup wizard + any other tooling can validate email
//! credentials without depending on the full plugin crate.
//!
//! Public surface:
//! - [`types`] — pure data types (`TlsMode`, `EmailProvider`,
//!   `ImapEndpoint`, `SmtpEndpoint`, `SmtpEnvelope`).
//! - [`imap_conn`] — `ImapConnection` (TCP+TLS+AUTH+CAPABILITY
//!   cache, SELECT / FETCH / SEARCH / IDLE primitives).
//! - [`smtp_conn`] — `SmtpClient::build` + `test_connection` +
//!   `send_raw`.
//! - [`provider_hint`] — domain → canonical IMAP/SMTP endpoints
//!   lookup.
//! - [`spf_dkim`] — TXT-based alignment probe + warning decision.

pub mod types;
pub mod imap_conn;
pub mod smtp_conn;
pub mod provider_hint;
pub mod spf_dkim;

// Top-level re-exports for the common helpers. Match the
// `nexo_plugin_email` surface so callers can drop-in swap.
pub use imap_conn::{
    CachedCapabilities, FetchedMessage, IdleOutcome, ImapConnection, ImapSession, ImapStream,
    MailboxState, SearchRow,
};
pub use provider_hint::{provider_hint, ProviderHint};
pub use smtp_conn::{SmtpClient, SmtpSendOutcome};
pub use spf_dkim::{check_alignment, decide_warns, parse_spf_includes, AlignmentReport, DKIM_SELECTORS};
pub use types::{EmailProvider, ImapEndpoint, SmtpEndpoint, SmtpEnvelope, TlsMode};
