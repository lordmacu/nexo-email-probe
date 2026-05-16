//! Smoke tests for `nexo-email-probe` public API. Confirms
//! every module's external surface is invokable without
//! depending on the full `nexo-plugin-email` crate. We do NOT
//! exercise live IMAP/SMTP — connect tests would require a
//! mock server. Network IO lives in module-internal
//! `#[cfg(test)]` blocks (mock builders).

use std::sync::Arc;
use std::time::Duration;

use nexo_email_probe::types::{
    EmailProvider, ImapEndpoint, SmtpEndpoint, SmtpEnvelope, TlsMode,
};
use nexo_email_probe::{provider_hint, smtp_conn::SmtpClient, spf_dkim};
use nexo_auth::email::{EmailAccount, EmailAuth};
use nexo_auth::google::GoogleCredentialStore;
use secrecy::SecretString;

fn pwd_account() -> EmailAccount {
    EmailAccount {
        instance: "probe-test".into(),
        address: "probe@example.com".into(),
        auth: EmailAuth::Password {
            username: "probe@example.com".into(),
            password: SecretString::new("hunter2".into()),
        },
        allow_agents: vec![],
    }
}

#[test]
fn types_roundtrip_via_serde() {
    let env = SmtpEnvelope {
        from: "a@x.com".into(),
        to: vec!["b@x.com".into()],
        cc: vec![],
        bcc: vec![],
    };
    let s = serde_json::to_string(&env).unwrap();
    let back: SmtpEnvelope = serde_json::from_str(&s).unwrap();
    assert_eq!(env, back);
}

#[test]
fn provider_hint_gmail_resolves_oauth_suggestion() {
    let h = provider_hint("gmail.com");
    assert!(matches!(h.provider, EmailProvider::Gmail));
    assert!(h.suggest_oauth_google);
    assert_eq!(h.imap_host, "imap.gmail.com");
}

#[test]
fn provider_hint_unknown_falls_through_to_custom() {
    let h = provider_hint("unknown.test");
    assert!(matches!(h.provider, EmailProvider::Custom));
    assert!(h.imap_host.is_empty());
}

#[tokio::test]
async fn smtp_client_build_accepts_implicit_tls_endpoint() {
    // We can't actually connect to smtp.example.com — but the
    // builder runs the credential pipeline synchronously, so we
    // can assert it produces a client without panicking.
    let g = Arc::new(GoogleCredentialStore::empty());
    let endpoint = SmtpEndpoint {
        host: "smtp.example.com".into(),
        port: 465,
        tls: TlsMode::ImplicitTls,
    };
    let c = SmtpClient::build(&endpoint, &pwd_account(), g)
        .await
        .expect("build should not error for ImplicitTls + Password");
    assert_eq!(c.instance, "probe-test");
}

#[tokio::test]
async fn spf_dkim_empty_domain_reports_dns_error() {
    let report = spf_dkim::check_alignment("", None, Duration::from_secs(1)).await;
    assert!(report.dns_error);
    assert!(!report.spf_present);
    assert!(!report.dkim_present);
}

#[test]
fn imap_endpoint_is_serde_compatible() {
    let ep = ImapEndpoint {
        host: "imap.example.com".into(),
        port: 993,
        tls: TlsMode::ImplicitTls,
    };
    let s = serde_yaml::to_string(&ep).unwrap();
    assert!(s.contains("imap.example.com"));
    assert!(s.contains("993"));
}
