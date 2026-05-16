# nexo-email-probe

Framework-agnostic IMAP/SMTP probe + provider hints +
SPF/DKIM alignment check. Extracted from
`nexo-plugin-email` so the setup wizard and any future
tooling can validate email credentials without depending
on the full plugin crate.

## Public surface

- `types::{TlsMode, EmailProvider, ImapEndpoint, SmtpEndpoint, SmtpEnvelope}`
- `imap_conn::ImapConnection` — TCP+TLS+AUTH+CAPABILITY
  cache; SELECT / FETCH / SEARCH / IDLE primitives.
- `smtp_conn::SmtpClient::{build, test_connection, send_raw}` —
  Lettre `AsyncSmtpTransport` wrapper with XOAUTH2 + Plain.
- `provider_hint(domain)` — domain → canonical IMAP/SMTP
  endpoints (Gmail / Outlook / Yahoo / iCloud).
- `spf_dkim::check_alignment(domain, sending_host, timeout)` —
  TXT lookup + alignment decision.

## License

MIT OR Apache-2.0.
