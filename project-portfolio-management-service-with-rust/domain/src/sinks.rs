//! Notification delivery sinks (LT-6 chat and webhook, RM-11 email): the pure
//! rules and renderers. DB-free, unit-tested.
//!
//! A person registers destinations for **their own** notifications. A sink is
//! one of: a signed `webhook` (the family envelope), a chat incoming-webhook
//! (`slack`, `mattermost`, `discord`, `telegram`), or an `email` address.
//! Delivery is **never in the notification's path**: a notification enqueues a
//! delivery row and a dispatcher sends it later with bounded retries, so a dead
//! destination cannot delay or fail the write.
//!
//! The destination is a **secret** (a chat webhook URL *is* the credential): it
//! is validated on the way in and only a masked form ever comes back out.

use std::net::IpAddr;

use serde_json::{Value, json};

/// Sink kinds.
pub const KINDS: &[&str] = &[
    "webhook",
    "slack",
    "mattermost",
    "discord",
    "telegram",
    "email",
];
/// Delivery attempts before a delivery is given up on.
pub const MAX_ATTEMPTS: i32 = 5;

/// The last error of an email whose delivery was skipped.
pub const SINK_GONE: &str =
    "the destination was removed or switched off, or the notification is gone";

/// The last error of a delivery or an email that was given up on because its last sender said nothing.
pub const STOPPED: &str = "the last attempt stopped before its result was recorded";
/// Sinks one person may hold.
pub const MAX_PER_PERSON: usize = 10;
/// How long a sender's claim on one delivery lasts, in seconds: longer than one send may take
/// ([`HTTP_SEND_SECONDS`], [`EMAIL_SEND_SECONDS`]), so no second sender takes a delivery that is being sent.
pub const CLAIM_SECONDS: i64 = 300;
/// The longest one webhook or chat send may take, the name lookup included, in seconds.
pub const HTTP_SEND_SECONDS: u64 = 30;
/// The longest one email may take to hand to the mail server, in seconds.
pub const EMAIL_SEND_SECONDS: u64 = 120;

/// When a claim made at `now` runs out.
#[must_use]
pub fn claim_until(now: crate::datetime::Timestamp) -> crate::datetime::Timestamp {
    crate::datetime::Duration::try_seconds(CLAIM_SECONDS)
        .and_then(|d| now.checked_add_signed(d))
        .unwrap_or(now)
}

/// Whether an address is a public, routable one. Everything a server should
/// never be talked into calling on a user's behalf is **not** public:
/// loopback, private (RFC 1918), link-local (incl. cloud metadata
/// `169.254.169.254`), carrier-grade NAT, unique-local IPv6, multicast,
/// unspecified and documentation ranges, and the IPv6 ranges that carry an IPv4
/// address to a gateway (NAT64, 6to4, Teredo, IPv4-translated, IPv4-compatible), whatever that
/// address is. An IPv4-mapped address is judged by its IPv4 address.
#[must_use]
pub fn ip_is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_documentation()
                || (o[0] == 100 && (64..=127).contains(&o[1])) // 100.64.0.0/10 CGNAT
                || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0.0/24 IETF protocol assignments
                || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // 198.18.0.0/15 benchmarking
                || o[0] >= 240 // 240.0.0.0/4 reserved, with the broadcast address 255.255.255.255
                || o[0] == 0)
        }
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg[0] & 0xfe00) == 0xfc00 // fc00::/7 unique local
                || (seg[0] & 0xffc0) == 0xfe80 // fe80::/10 link local
                || (seg[0] & 0xffc0) == 0xfec0 // fec0::/10 deprecated site-local
                || (seg[0] == 0x2001 && seg[1] == 0x0db8) // 2001:db8::/32 documentation
                || (seg[0] == 0x0100 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0) // 100::/64 discard
                || (seg[0] == 0x0064
                    && seg[1] == 0xff9b
                    && seg[2] == 0
                    && seg[3] == 0
                    && seg[4] == 0
                    && seg[5] == 0) // 64:ff9b::/96 NAT64 well-known prefix
                || (seg[0] == 0x0064 && seg[1] == 0xff9b && seg[2] == 0x0001) // 64:ff9b:1::/48 NAT64 local-use
                || seg[..6] == [0; 6] // ::/96 IPv4-compatible, deprecated: an IPv4 address in the last 32 bits
                || (seg[..4] == [0; 4] && seg[4] == 0xffff && seg[5] == 0) // ::ffff:0:0:0/96 IPv4-translated
                || seg[0] == 0x2002 // 2002::/16 6to4: an IPv4 address in the next 32 bits
                || (seg[0] == 0x2001 && seg[1] == 0) // 2001::/32 Teredo: IPv4 addresses of a server and a client
                || v6.to_ipv4_mapped().is_some_and(|m| !ip_is_public(IpAddr::V4(m))))
        }
    }
}

/// Whether a destination URL may be called on a user's behalf: `https` to a
/// public host; an IP literal must be public; `localhost` and `.local` /
/// `.internal` names are refused. **Loopback** (`http` or `https`) is allowed
/// only when `allow_loopback` is set — for local development and tests, never
/// the default. (A name that *resolves* to a private address is caught at send
/// time by [`resolved_ok`].)
#[must_use]
pub fn destination_url_ok(url: &str, allow_loopback: bool) -> bool {
    let Ok(u) = url::Url::parse(url.trim()) else {
        return false;
    };
    let scheme = u.scheme();
    let Some(host) = u.host_str() else {
        return false;
    };
    if !u.username().is_empty() || u.password().is_some() {
        return false; // credentials in the URL
    }
    let bare = host.trim_matches(['[', ']']).trim_end_matches('.');
    if bare.is_empty() {
        return false;
    }
    let literal = bare.parse::<IpAddr>().ok();
    let loopback =
        literal.is_some_and(|ip| ip.is_loopback()) || bare.eq_ignore_ascii_case("localhost");
    if loopback {
        return allow_loopback && matches!(scheme, "http" | "https");
    }
    if scheme != "https" {
        return false;
    }
    if let Some(ip) = literal {
        return ip_is_public(ip);
    }
    // A name, not an address: refuse the usual internal-only suffixes.
    let lower = bare.to_ascii_lowercase();
    !lower
        .rsplit('.')
        .next()
        .is_some_and(|tld| matches!(tld, "local" | "internal" | "localhost"))
}

/// Whether **every** address a name resolved to is public (call after DNS, at
/// send time — a hostname that points inside the network is refused).
#[must_use]
pub fn resolved_ok(addrs: &[IpAddr], allow_loopback: bool) -> bool {
    !addrs.is_empty()
        && addrs
            .iter()
            .all(|ip| ip_is_public(*ip) || (allow_loopback && ip.is_loopback()))
}

/// The notification-preference channel a sink kind belongs to.
#[must_use]
pub fn channel_of(kind: &str) -> &'static str {
    match kind {
        "webhook" => "webhook",
        "email" => "email",
        _ => "chat",
    }
}

/// Whether `s` is shaped like an email address (one `@`, a dotted domain, no
/// whitespace, no header-injection characters).
#[must_use]
pub fn email_shaped(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !s
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ',' | ';' | '<' | '>'))
        && s.matches('@').count() == 1
        && s.len() <= 254
}

/// Every problem with a new sink (not just the first).
#[must_use]
pub fn problems(
    kind: &str,
    destination: &str,
    settings: &Value,
    allow_loopback: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    if !KINDS.contains(&kind) {
        out.push(format!("unknown kind {kind:?} (allowed: {KINDS:?})"));
        return out;
    }
    if kind == "email" {
        if !email_shaped(destination) {
            out.push("destination must be an email address".to_string());
        }
    } else if destination.len() > 2_048 || !destination_url_ok(destination, allow_loopback) {
        out.push("destination must be an https URL to a public host (no credentials, no private or internal address)".to_string());
    }
    if kind == "telegram"
        && settings["chat_id"]
            .as_str()
            .is_none_or(|c| c.trim().is_empty())
    {
        out.push("a telegram sink needs settings.chat_id".to_string());
    }
    out
}

/// A destination safe to show back: the scheme and host (or the email domain)
/// and the last four characters, never the whole secret.
#[must_use]
pub fn mask_destination(kind: &str, destination: &str) -> String {
    let tail: String = destination
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if kind == "email" {
        let domain = destination.split_once('@').map_or("", |(_, d)| d);
        return format!("***@{domain}");
    }
    let head = url::Url::parse(destination)
        .ok()
        .map_or_default(|u| format!("{}://{}", u.scheme(), u.host_str().unwrap_or("?")));
    format!("{head}/…{tail}")
}

/// One notification, as a renderer sees it.
#[derive(Debug, Clone)]
pub struct Note<'a> {
    /// Notification pid.
    pub pid: uuid::Uuid,
    /// Kind.
    pub kind: &'a str,
    /// Subject kind.
    pub subject_kind: &'a str,
    /// Subject pid.
    pub subject_pid: uuid::Uuid,
    /// The text.
    pub message: &'a str,
    /// When it was written.
    pub created_at: crate::datetime::Timestamp,
}

/// The request body for `kind`, and its content type.
///
/// Every chat format carries **only the notification's own text** — no more
/// than the in-app inbox shows — so a message pasted into a channel cannot
/// disclose anything the recipient could not already see.
///
/// # Errors
///
/// A message when the sink's settings cannot produce a body (Telegram without
/// a chat id).
pub fn render(
    kind: &str,
    note: &Note<'_>,
    settings: &Value,
) -> Result<(String, &'static str), String> {
    let text = note.message.chars().take(1_800).collect::<String>();
    let body = match kind {
        "webhook" => json!({
            "id": note.pid, "kind": note.kind, "subject_kind": note.subject_kind,
            "subject_pid": note.subject_pid, "message": note.message,
            "created_at": note.created_at.to_rfc3339(),
        }),
        "slack" | "mattermost" => json!({ "text": text }),
        "discord" => json!({ "content": text }),
        "telegram" => {
            let chat = settings["chat_id"]
                .as_str()
                .filter(|c| !c.trim().is_empty());
            let Some(chat) = chat else {
                return Err("telegram needs settings.chat_id".to_string());
            };
            json!({ "chat_id": chat, "text": text })
        }
        other => return Err(format!("{other} has no HTTP body")),
    };
    Ok((body.to_string(), "application/json"))
}

/// The email subject and body for a notification: its text and nothing else.
#[must_use]
pub fn render_email(note: &Note<'_>) -> (String, String) {
    let subject: String = note
        .message
        .chars()
        .take(120)
        .collect::<String>()
        .replace(['\r', '\n'], " ");
    (
        subject,
        format!(
            "{}\n\n— Project Portfolio Management ({})\n",
            note.message, note.kind
        ),
    )
}

/// When to try again after `attempts` failed attempts: 1 min, 5, 25, 125 …
/// capped at six hours. `None` once `MAX_ATTEMPTS` is reached.
#[must_use]
pub fn next_attempt(
    now: crate::datetime::Timestamp,
    attempts: i32,
) -> Option<crate::datetime::Timestamp> {
    if attempts >= MAX_ATTEMPTS {
        return None;
    }
    // The back-off is 5^(attempt - 1) minutes, capped at 360 (six hours): a power past `i64` is past the cap.
    let minutes = 5_i64
        .checked_pow(u32::try_from(attempts.max(1) - 1).unwrap_or(0))
        .unwrap_or(MAX_BACKOFF_MINUTES)
        .min(MAX_BACKOFF_MINUTES);
    now.checked_add_signed(crate::datetime::Duration::try_minutes(minutes)?)
}

/// The longest wait between two attempts to deliver a notification, in minutes.
const MAX_BACKOFF_MINUTES: i64 = 360;

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn note(msg: &str) -> Note<'_> {
        Note {
            pid: Uuid::from_u128(1),
            kind: "task_assigned",
            subject_kind: "task",
            subject_pid: Uuid::from_u128(2),
            message: msg,
            created_at: crate::datetime::Timestamp::with_ymd_and_hms(2026, 10, 3, 12, 0, 0)
                .unwrap(),
        }
    }

    #[test]
    fn sink_kinds_map_to_preference_channels() {
        assert_eq!(channel_of("webhook"), "webhook");
        assert_eq!(channel_of("email"), "email");
        for k in ["slack", "mattermost", "discord", "telegram"] {
            assert_eq!(channel_of(k), "chat", "{k}");
        }
    }

    #[test]
    fn destinations_are_validated_per_kind() {
        let none = json!({});
        let p = |k: &str, d: &str, s: &Value| problems(k, d, s, false);
        assert!(p("slack", "https://hooks.slack.com/services/T/B/x", &none).is_empty());
        assert!(
            !p("webhook", "http://127.0.0.1:9/h", &none).is_empty(),
            "loopback is off by default"
        );
        assert!(
            problems("webhook", "http://127.0.0.1:9/h", &none, true).is_empty(),
            "…and on for dev/test"
        );
        assert!(
            !p("webhook", "http://evil.example.com/h", &none).is_empty(),
            "plain http elsewhere"
        );
        assert!(!p("slack", "javascript:1", &none).is_empty());
        let tg = "https://api.telegram.org/bot1:x/sendMessage";
        assert!(!p("telegram", tg, &none).is_empty(), "needs chat_id");
        assert!(p("telegram", tg, &json!({ "chat_id": "42" })).is_empty());
        assert!(p("email", "a@example.com", &none).is_empty());
        for bad in [
            "a@b",
            "a b@example.com",
            "a@@example.com",
            "a@example.com,b@x.com",
            "a@example.com\r\nBcc: x@y.z",
            "@example.com",
            "plain",
        ] {
            assert!(!p("email", bad, &none).is_empty(), "{bad:?}");
        }
        assert!(!p("fax", "x", &none).is_empty());
    }

    #[test]
    fn a_user_cannot_point_a_sink_at_the_inside_of_the_network() {
        let ok = |u: &str| destination_url_ok(u, false);
        assert!(ok("https://hooks.slack.com/x"));
        for bad in [
            "https://127.0.0.1/x",
            "https://localhost/x",
            "https://10.1.2.3/x",
            "https://192.168.0.5/x",
            "https://172.16.0.1/x",
            "https://169.254.169.254/latest/meta-data",
            "https://100.64.0.1/x",
            "https://[::1]/x",
            "https://[fd00::1]/x",
            "https://[fe80::1]/x",
            "https://[::ffff:10.0.0.1]/x",
            "https://db.internal/x",
            "https://printer.local/x",
            "https://0.0.0.0/x",
            "https://user:pw@hooks.slack.com/x",
            "http://hooks.slack.com/x",
            "ftp://x.com/",
        ] {
            assert!(!ok(bad), "{bad} must be refused");
        }
        assert!(ok("https://8.8.8.8/x"), "a public literal is fine");
        assert!(
            destination_url_ok("http://127.0.0.1:9/h", true),
            "loopback only when explicitly allowed"
        );
    }

    #[test]
    fn a_name_that_resolves_inside_is_refused_at_send_time() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        assert!(resolved_ok(&[ip("8.8.8.8"), ip("1.1.1.1")], false));
        assert!(
            !resolved_ok(&[ip("8.8.8.8"), ip("10.0.0.1")], false),
            "any private answer refuses it"
        );
        assert!(!resolved_ok(&[], false), "no answer is no go");
        assert!(resolved_ok(&[ip("127.0.0.1")], true));
        assert!(!resolved_ok(&[ip("127.0.0.1")], false));
    }

    #[test]
    fn a_secret_destination_is_never_shown_in_full() {
        let m = mask_destination(
            "slack",
            "https://hooks.slack.com/services/T000/B000/SECRETSECRET1234",
        );
        assert_eq!(m, "https://hooks.slack.com/…1234");
        assert!(!m.contains("SECRET"));
        assert_eq!(
            mask_destination("email", "alice@example.com"),
            "***@example.com"
        );
    }

    #[test]
    fn each_chat_format_is_pinned_and_carries_only_the_text() {
        let n = note("You were assigned: Ship");
        let none = json!({});
        assert_eq!(
            render("slack", &n, &none).unwrap().0,
            r#"{"text":"You were assigned: Ship"}"#
        );
        assert_eq!(
            render("mattermost", &n, &none).unwrap().0,
            r#"{"text":"You were assigned: Ship"}"#
        );
        assert_eq!(
            render("discord", &n, &none).unwrap().0,
            r#"{"content":"You were assigned: Ship"}"#
        );
        assert_eq!(
            render("telegram", &n, &json!({ "chat_id": "42" }))
                .unwrap()
                .0,
            r#"{"chat_id":"42","text":"You were assigned: Ship"}"#
        );
        assert!(render("telegram", &n, &none).is_err());
        let hook: Value = serde_json::from_str(&render("webhook", &n, &none).unwrap().0).unwrap();
        assert_eq!(hook["kind"], "task_assigned");
        assert_eq!(hook["message"], "You were assigned: Ship");
        // No chat body carries the subject id: only the text.
        for k in ["slack", "mattermost", "discord"] {
            assert!(
                !render(k, &n, &none)
                    .unwrap()
                    .0
                    .contains(&Uuid::from_u128(2).to_string()),
                "{k}"
            );
        }
    }

    #[test]
    fn trailing_dot_and_special_ip_ranges_are_refused() {
        assert!(!destination_url_ok("https://localhost./hook", false));
        assert!(!destination_url_ok(
            "https://metadata.internal./hook",
            false
        ));
        assert!(!destination_url_ok("https://printer.local./hook", false));
        assert!(!destination_url_ok("https://./hook", false));
        // NAT64 well-known prefix embedding 169.254.169.254, site-local, documentation, discard, IPv4 reserved.
        for bad in [
            "64:ff9b::169.254.169.254",
            "64:ff9b:1::10.0.0.1",
            "fec0::1",
            "2001:db8::1",
            "100::1",
            "192.0.0.1",
            "198.18.0.1",
            "240.0.0.1",
        ] {
            let ip: IpAddr = bad.parse().unwrap();
            assert!(!ip_is_public(ip), "expected non-public: {bad}");
        }
        assert!(ip_is_public("1.1.1.1".parse().unwrap()));
        assert!(ip_is_public("2606:4700:4700::1111".parse().unwrap()));
    }

    #[test]
    fn a_claim_outlasts_the_longest_send() {
        let now = crate::datetime::Timestamp::now();
        let lasts = claim_until(now).signed_duration_since(now).num_seconds();
        for send in [HTTP_SEND_SECONDS, EMAIL_SEND_SECONDS] {
            assert!(
                lasts >= 2 * i64::try_from(send).unwrap(),
                "{send} s in {lasts} s"
            );
        }
    }

    #[test]
    fn email_carries_the_text_and_cannot_be_header_injected() {
        let (subject, body) = render_email(&note("Line one\r\nBcc: x@y.z"));
        assert!(!subject.contains('\n') && !subject.contains('\r'));
        assert!(body.contains("Line one"));
    }

    #[test]
    fn retries_back_off_and_stop() {
        let t = crate::datetime::Timestamp::with_ymd_and_hms(2026, 10, 3, 12, 0, 0).unwrap();
        let mins = |a: i32| next_attempt(t, a).map(|x| (x - t).num_minutes());
        assert_eq!(
            (mins(1), mins(2), mins(3), mins(4)),
            (Some(1), Some(5), Some(25), Some(125))
        );
        assert_eq!(mins(MAX_ATTEMPTS), None, "given up");
    }

    #[test]
    fn each_reserved_ipv4_range_is_refused_and_its_neighbours_are_not() {
        let public = |s: &str| ip_is_public(s.parse().unwrap());
        for refused in [
            "100.64.0.1",
            "100.127.255.255",
            "192.0.0.8",
            "198.18.0.1",
            "198.19.255.1",
            "240.0.0.1",
            "255.255.255.254",
            "255.255.255.255",
            "0.1.2.3",
            "224.0.0.1",
            "192.0.2.1",
            "198.51.100.1",
            "203.0.113.5",
            "169.254.169.254",
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.1.1",
        ] {
            assert!(!public(refused), "{refused} must not be public");
        }
        for allowed in [
            "100.63.255.255",
            "100.128.0.0",
            "100.1.0.0",
            "192.0.1.1",
            "192.1.0.1",
            "193.0.0.1",
            "198.17.0.1",
            "198.20.0.1",
            "8.18.0.1",
            "8.19.0.1",
            "223.255.255.255",
            "1.1.1.1",
        ] {
            assert!(public(allowed), "{allowed} is public");
        }
    }

    #[test]
    fn each_reserved_ipv6_range_is_refused_and_its_neighbours_are_not() {
        let public = |s: &str| ip_is_public(s.parse().unwrap());
        for refused in [
            "::1",
            "::",
            "ff02::1",
            "fc00::1",
            "fd12::1",
            "fe80::1",
            "febf::1",
            "fec0::1",
            "feff::1",
            "2001:db8::1",
            "100::1",
            "64:ff9b::a00:1",
            "64:ff9b:1::1",
            "::ffff:10.0.0.1",
            "::ffff:127.0.0.1",
            "::ffff:0:10.0.0.1",
            "::ffff:0:8.8.8.8",
            "::10.0.0.1",
            "::8.8.8.8",
            "::2",
            "2002:a00:1::1",
            "2002::",
            "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff",
            "2001::1",
            "2001:0:a00:1::1",
            "2001:0:ffff:ffff:ffff:ffff:ffff:ffff",
        ] {
            assert!(!public(refused), "{refused} must not be public");
        }
        for allowed in [
            "2606:4700::1111",
            "2001:db9::1",
            "2001:1::1",
            "2003::1",
            "::1:0:0",
            "::fffe:0:a00:1",
            "::ffff:1:a00:1",
            "::1:ffff:0:a00:1",
            "0:0:0:0:1::",
            "0:0:0:1::",
            "0:0:1::",
            "0:1::",
            "100:0:0:1::1",
            "100:0:1::1",
            "100:1::1",
            "2600::",
            "2600:0:1::",
            "64:ff9b:0:1::1",
            "64:ff9b:0:0:1::1",
            "64:ff9b:2::1",
            "::ffff:8.8.8.8",
        ] {
            assert!(public(allowed), "{allowed} is public");
        }
    }

    #[test]
    fn credentials_control_characters_and_the_url_length_are_refused() {
        assert!(
            !destination_url_ok("https://user@example.com/hook", false),
            "a user name alone"
        );
        assert!(
            !destination_url_ok("https://:pw@example.com/hook", false),
            "a password alone"
        );
        assert!(!email_shaped("ops\u{7}@example.com"), "a control character");
        let none = json!({});
        let url = |n: usize| {
            format!(
                "https://example.com/{}",
                "a".repeat(n - "https://example.com/".len())
            )
        };
        assert!(problems("webhook", &url(2_048), &none, false).is_empty());
        assert_eq!(problems("webhook", &url(2_049), &none, false).len(), 1);
    }
}
