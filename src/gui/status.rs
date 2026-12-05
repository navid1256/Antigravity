//! The one line at the top of the window: is it working, and if not, what now.
//!
//! Everything below it is mechanism - which DNS answers, which route, which
//! switch - and a user who is not a programmer should not have to read any of
//! it to know whether Antigravity will answer. So the window's whole verdict is
//! derived here, as a pure function of facts the window already has, and it is
//! tested cell by cell: this is the sentence a user acts on.
//!
//! The rules that shaped it, each one a bug that shipped before:
//!
//! * **"Working" needs proof.** Only a model answer in the client's own log
//!   turns the card green. Silence after a refusal used to read as "fixed" -
//!   and silence is also exactly what a user who gave up produces (G50).
//! * **One action at most, and a real one.** A card that says what is wrong
//!   carries the button that fixes it, or says plainly that there is nothing
//!   to press.
//! * **What was done is said by the side that did it** (the relay's record),
//!   never inferred from a switch being on (I58).

use std::time::Duration;

use crate::gate::View;
use crate::ops::{Cap, Status};

pub const VPN_TRAFFIC_NOTICE: &str = "Unlocker traffic is routed through your VPN.\n\
    If you encounter errors, add the unlocker to your VPN app's exclusions.";

/// How the card is coloured, and how loud it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Proven working.
    Ok,
    /// Set up, nothing proven yet: waiting for the user's next message.
    Wait,
    /// A refusal was seen and is being dealt with.
    Fixing,
    /// Something only the user can do.
    Action,
    /// Switched off, or nothing to work on.
    Off,
}

/// The one button a card may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Turn everything on.
    EnableAll,
    /// Restart this program elevated.
    Elevate,
    /// Reinstall and restart the service.
    Repair,
    /// Open Google's verification page (`Facts::verify`) in the browser.
    Verify,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::EnableAll => "Enable all",
            Action::Elevate => "Restart as administrator",
            Action::Repair => "Repair",
            Action::Verify => "Verify account in browser",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headline {
    pub tone: Tone,
    pub title: String,
    pub detail: String,
    pub action: Option<Action>,
}

/// What the relay said it did about the last refusal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answered {
    pub acted: String,
    /// The route the refusal was pinned on (`routes::Kind::label()`), empty if bypassed.
    pub route: String,
    /// No tunnel of ours carried it: the client went to Google by itself.
    pub bypassed: bool,
}

impl Answered {
    pub fn via_free(&self) -> bool {
        self.route == crate::routes::Kind::Group.label()
    }
}

/// Everything the verdict is made of. Plain values, so a test can build any
/// state the window can be in.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// Windows and elevated (or not Windows, where nothing needs it).
    pub admin: bool,
    /// At least one Antigravity install was found.
    pub installs_found: bool,
    /// The account patch is on everywhere it can be.
    pub patch_on: bool,
    /// The 400 bypass is on: its DNS half, which everything else rides on - the
    /// local proxy lives in the same service, and the loopback door only opens
    /// once the relay answers the gate hosts.
    pub bypass_on: bool,
    pub relay_running: bool,
    pub relay_uses_vpn: bool,
    pub relay_outdated: bool,
    /// Our DNS rules are in. Without them nothing on the machine asks the
    /// service anything, however healthy it is.
    pub rules: bool,
    /// The relay's record is fresh, i.e. it is alive and saying what it does.
    pub relay_reporting: bool,
    /// The newest refusal in a client log (over the same twelve hours as
    /// `answer`): how long ago, and how many lines in the last ten minutes.
    pub refusal: Option<(Duration, usize)>,
    /// The newest model answer in a client log, how long ago.
    pub answer: Option<Duration>,
    /// The newest model generation connection drop, how long ago.
    pub dropped: Option<Duration>,
    /// The newest PAID gateway refusal or post-CONNECT drop, without secrets.
    pub paid_error: Option<(Duration, crate::gate::PaidFailure)>,
    /// The relay's answer to that refusal, when it wrote one after it.
    pub answered: Option<Answered>,
    /// The route the relay credited with the last answer.
    pub route: Option<String>,
    /// What keeps the local proxy from listening, as the relay diagnosed it.
    pub proxy_blocked: Option<crate::gate::Blocker>,
    /// What keeps the gate hosts' door on `:443` shut, the same way.
    pub door_blocked: Option<crate::gate::Blocker>,
    /// What keeps the DNS relay off `127.0.0.53:53`. Unlike the other two this
    /// listener cannot be moved - the NRPT rules name an address, not a port -
    /// so naming the holder is the whole of what can be done about it.
    pub dns_blocked: Option<crate::gate::Blocker>,
    /// The relay has run for minutes and nothing on the internet answered it.
    pub cut_off: bool,
    /// Whether this window itself reaches the internet - asked only while the
    /// relay is cut off, and what tells "no internet" from "something blocks
    /// the relay alone".
    pub net_ok: Option<bool>,
    /// The relay's own exe: the file an antivirus exception has to name.
    pub relay_exe: String,
    /// The newest time Google asked for the account to be verified: how long
    /// ago, and the page it gave. `headline` decides whether it still stands.
    pub verify: Option<(Duration, String)>,
    /// The newest 503 "no capacity" or 429 token/credit exhaustion in the last ten minutes:
    /// how long ago, kind, and the model it named (empty if none).
    pub overloaded: Option<(Duration, crate::ls_log::OverloadKind, String)>,
    /// The newest 401 in the last ten minutes: how long ago, and how many.
    pub unauthorized: Option<(Duration, usize)>,
    /// Whether FREE license (`Cap::GroupProxy`) is active and accepted.
    pub free_active: bool,
    /// Whether Antigravity is currently routed via PAID.
    pub paid_antigravity: bool,
    /// Running PAID apps that were started without the PAID proxy env var.
    pub paid_restart_needed: Vec<String>,
}

/// One 401 can be a token refreshed a moment late; a credential Google stopped
/// accepting fails every call, hundreds of times (G11).
const UNAUTH_LINES: usize = 2;

/// How long a verification demand stays on the card with no answer after it.
/// The page carries a one-time token; past this the client has usually asked
/// again and logged a fresh one, and an old link is more likely to fail than
/// help.
const VERIFY_FOR: Duration = Duration::from_secs(30 * 60);

/// About three refused turns (each writes four lines) with no answer in
/// between: past that, "send it again" has been tried and did not help.
const STUCK_LINES: usize = 12;

/// How long a refusal is "happening now" and the card says «Fixing». After it,
/// with no answer since, the card asks for a check instead: nothing is being
/// fixed any more, and nothing has been shown to work either.
const FIXING_FOR: Duration = Duration::from_secs(10 * 60);

/// How far *before* a refusal the relay's note may be stamped and still be an
/// answer to it: the whole-second quantisation both stamps carry, and nothing
/// more. A note stamped earlier is an answer to something else (I58).
const EPISODE_SLACK: u64 = 3;

/// Whether the relay's note answers a refusal stamped at `refusal_at`.
fn answers(episode_at: u64, refusal_at: u64) -> bool {
    episode_at.saturating_add(EPISODE_SLACK) >= refusal_at
}

impl Facts {
    /// Read off a status snapshot and the gate watcher's last view, which is
    /// `gate_age` old: the watcher sends an age measured at its own tick and
    /// then stays quiet while nothing changes, so the front end ages its copy.
    /// Both front ends (window and terminal) call this, so they cannot answer
    /// differently.
    pub fn read(s: &Status, gate: &View, gate_age: Duration) -> Facts {
        let aged = |ago: Duration| ago + gate_age;
        // Newest over twelve hours, so an old refusal still outranks an older
        // answer; counted over the last ten minutes, which is what "it keeps
        // happening" means.
        let refusal = gate
            .refused_long
            .map(|x| (aged(x.ago), gate.seen.map_or(0, |s| s.count)));
        let answer = gate.answered.map(|x| aged(x.ago));
        // The relay's record is only worth anything while the relay runs: a record
        // outlives its writer by up to `STALE_AFTER`, and "intercepted by the bypass" about a
        // dead service is the worst sentence this card could say (I58).
        let relay = gate.relay.as_ref().filter(|_| s.relay_running);
        let answered = refusal.and_then(|(ago, _)| {
            if ago > crate::gate::RECENT {
                return None;
            }
            let refusal_at = crate::gate::now_unix().saturating_sub(ago.as_secs());
            relay
                .and_then(|r| r.last_400.as_ref())
                .filter(|e| answers(e.at, refusal_at))
                .map(|e| Answered {
                    acted: e.acted.clone(),
                    route: e.route.clone(),
                    bypassed: e.bypassed,
                })
        });
        let paid_antigravity = crate::paid::antigravity_enabled();
        let paid_error = relay.and_then(|r| r.last_paid_error.as_ref()).and_then(|err| {
            let now = crate::gate::now_unix();
            let err_ago = Duration::from_secs(now.saturating_sub(err.at));
            (err_ago <= crate::gate::RECENT).then(|| (err_ago, err.clone()))
        });
        let route = answer.and_then(|ago| {
            let answer_at = crate::gate::now_unix().saturating_sub(ago.as_secs());
            let proof = relay?.last_ok.as_ref()?;
            (proof.at.saturating_add(EPISODE_SLACK) >= answer_at
                && proof.at <= answer_at.saturating_add(10)
                && !proof.route.is_empty())
            .then(|| proof.route.clone())
        });
        Facts {
            admin: s.admin || !cfg!(target_os = "windows"),
            installs_found: s.installs.iter().any(|r| r.path.is_some()),
            patch_on: s.client_patch.is_on(),
            bypass_on: paid_antigravity || s.bypass_on(),
            relay_running: s.relay_running,
            relay_uses_vpn: s.relay_running
                && (relay.is_some_and(|r| r.vpn_traffic)
                    || matches!(
                        s.relay_egress,
                        Some(crate::egress::ClientEgress::Tunnel | crate::egress::ClientEgress::Mixed)
                    )),
            relay_outdated: s.relay_outdated,
            // Rules are only owed while the DNS switch is on: a route running alone
            // (own proxy, group, exits) has none by design.
            rules: paid_antigravity || s.rules || !s.dns.is_on() || !cfg!(target_os = "windows"),
            relay_reporting: relay.is_some(),
            refusal,
            answer,
            dropped: gate.dropped.map(|s| aged(s.ago)),
            paid_error,
            answered,
            route,
            proxy_blocked: blocker(relay, "proxy"),
            door_blocked: blocker(relay, "door"),
            dns_blocked: blocker(relay, "dns"),
            cut_off: !crate::dns_forwarder::free_checks_paused()
                && relay.is_some_and(crate::gate::Report::cut_off),
            net_ok: gate.net_ok,
            relay_exe: relay.map(|r| r.exe.clone()).unwrap_or_default(),
            verify: gate.verify.as_ref().map(|v| (aged(v.ago), v.url.clone())),
            overloaded: gate
                .overloaded
                .as_ref()
                .map(|o| (aged(o.ago), o.kind, o.model.clone())),
            unauthorized: gate.unauthorized.map(|u| (aged(u.ago), u.count)),
            free_active: matches!(s.group_proxy, crate::ops::State::On),
            paid_antigravity,
            paid_restart_needed: s.paid_restart_needed.clone(),
        }
    }
}

fn blocker(relay: Option<&crate::gate::Report>, what: &str) -> Option<crate::gate::Blocker> {
    relay?.blockers.iter().find(|b| b.what == what).cloned()
}

/// A provider's name as it is shown: an acronym stays one, anything else gets
/// one capital.
pub fn provider_name(name: &str) -> String {
    // Keep the built-in provider name as its owner writes it.
    match name {
        "dns-ai.ru" => return "DNS-AI.ru".to_string(),
        _ => {}
    }
    let lead: String = name.chars().take_while(|c| c.is_alphabetic()).collect();
    if lead.eq_ignore_ascii_case("dns") {
        return name.to_uppercase();
    }
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The master switch of the bypass: what it is called and what it does.
pub const BYPASS_TEXT: (&str, &str) = (
    "Bypass error 400 in AI chat",
    "Automatically finds a working route to Google servers and switches if the route \
     stops working — with or without a VPN.",
);

/// What a switch is called and what it does, in both front ends.
pub fn switch_text(cap: Cap) -> (&'static str, &'static str) {
    match cap {
        Cap::ClientPatch => (
            "Account sign-in from restricted regions",
            "Allows Google account sign-in from a restricted region.",
        ),
        Cap::Watchdog => (
            "Auto-patch",
            "Automatically patches detected Antigravity installations — immediately after installation and after every update that removes the patch.",
        ),
        Cap::Dns => (
            "Bypass via DNS",
            "A service on this computer resolves the names of two Google servers through \
             unblocking services. The bypass cannot work without it.",
        ),
        Cap::LocalProxy => (
            "Local proxy",
            "Antigravity's connections to these two servers go through a local proxy on \
             your computer: it selects a route that actually works and switches \
             automatically. The contents are not decrypted — the proxy only forwards bytes.",
        ),
        Cap::GroupProxy => (
            "FREE license",
            "The group's dedicated server: only model requests go through it.",
        ),
        Cap::OwnProxy => (
            "Custom HTTP proxy",
            "Your own proxy in an allowed country — always tried first. \
             Format: username:password@host:port — or just host:port without a password, \
             for example ivan:secret@203.0.113.9:3128. Only HTTP proxies are supported; SOCKS will not \
             work. Google may reject datacenter proxies even in an allowed country.",
        ),
        Cap::DnsRotation => (
            "Rotate between servers",
            "On: queries go to all enabled servers, and answers are checked \
             against a reference resolver. Off: only the first \
             enabled server in the list is used, with no fallback.",
        ),
    }
}

/// The card for a listener the relay could not bind, by what stopped it.
///
/// Every text ends in something the user can do; the relay retries each minute,
/// so the fixes that need no restart say so.
fn blocked(b: &crate::gate::Blocker, exe: &str) -> Headline {
    let port = b.addr.rsplit(':').next().unwrap_or(&b.addr);
    let effect = match b.what.as_str() {
        "door" => "Antigravity contacts Google outside the bypass and receives error 400",
        "dns" => "address substitution is not working, and requests to Google are slower",
        _ => "the error 400 bypass is only partially working",
    };
    // Port 53 held by a service is the one case where the image name is worse
    // than useless: it is `svchost.exe`, which the user cannot act on. What
    // actually holds it is nearly always Internet Connection Sharing, started
    // behind the user's back by the Hyper-V default switch, the mobile hotspot
    // or a virtual machine - so that is what the card says instead.
    let system_holder = b.by.is_empty() || b.by.eq_ignore_ascii_case("svchost.exe");
    if b.what == "dns" && b.cause == "held" && system_holder {
        return Headline {
            tone: Tone::Action,
            title: format!("Port {port} is held by a system service"),
            detail: format!(
                "A Windows system service holds port {port}, so {effect}. This is usually \
                 «Internet Connection Sharing (ICS)», enabled by Hyper-V, \
                 mobile hotspot, or virtual machines. Open «Services», stop \
                 «Internet Connection Sharing (ICS)» and set its startup type to \
                 «Disabled». The bypass will claim the port automatically within a minute."
            ),
            action: Some(Action::Repair),
        };
    }
    let (title, detail) = match b.cause.as_str() {
        "held" => {
            let who = if b.by.is_empty() {
                "another program".to_string()
            } else {
                format!("the program «{}»", b.by)
            };
            (
                format!("Port {port} is held by another program"),
                format!(
                    "On this computer, port {port} is held by {who}, so {effect}. Close it \
                     or disable its web server — the bypass will claim the port within a minute. \
                     Or click «Repair»."
                ),
            )
        }
        "reserved" => (
            format!("Windows reserved port {port}"),
            format!(
                "Port {port} is reserved by the system — Hyper-V, WSL, and Docker \
                 can do this, so {effect}. Open a command prompt as administrator, run \
                 «net stop winnat», then «net start winnat» and click «Repair»."
            ),
        ),
        "denied" => (
            "Antivirus is blocking the bypass".to_string(),
            format!(
                "Antivirus or a firewall is preventing the bypass service from opening port {port}, so \
                 {effect}. Add {} to your antivirus exclusions — the bypass will start working within \
                 a minute. Or click «Repair».",
                exe_or_default(exe)
            ),
        ),
        _ => (
            format!("Port {port} is unavailable"),
            format!(
                "The bypass service cannot open port {port} ({}), so {effect}. Click \
                 Repair; if that does not help, {}",
                b.error,
                super::report::when_stuck()
            ),
        ),
    };
    Headline {
        tone: Tone::Action,
        title,
        detail,
        action: Some(Action::Repair),
    }
}

/// The relay's exe as it reported it, or where it is installed by default.
fn exe_or_default(exe: &str) -> String {
    if !exe.is_empty() {
        exe.to_string()
    } else if cfg!(target_os = "windows") {
        r"C:\ProgramData\AGUnlocker\ag_dns.exe".to_string()
    } else {
        "~/.local/share/agunlocker/ag_proxy".to_string()
    }
}

pub fn exclusion_path(f: &Facts, h: &Headline) -> Option<String> {
    let exe = exe_or_default(&f.relay_exe);
    h.detail.contains(&exe).then_some(exe)
}

/// One blocker as a line of the report: what, where, why.
pub fn blocker_line(b: &crate::gate::Blocker) -> String {
    let what = match b.what.as_str() {
        "door" => "local gate-host addresses",
        "dns" => "DNS-relay",
        _ => "local proxy",
    };
    let why = match b.cause.as_str() {
        "held" if !b.by.is_empty() => format!("port held by program «{}»", b.by),
        "held" => "port held by another program".to_string(),
        "reserved" => "port reserved by Windows (Hyper-V/WSL/Docker)".to_string(),
        "denied" => "access denied — antivirus or firewall".to_string(),
        _ => "unknown cause".to_string(),
    };
    format!("{what} ({}): {why} — {}", b.addr, b.error)
}

pub fn headline(f: &Facts) -> Headline {
    // Nothing to work on. Said first: every other card assumes Antigravity is
    // installed, and a button that patches nothing is not an action.
    if !f.installs_found && !f.patch_on && !f.bypass_on {
        return Headline {
            tone: Tone::Off,
            title: "Antigravity not found".into(),
            detail: "Install Antigravity or specify its folder below — use the pencil next to the relevant row."
                .into(),
            action: None,
        };
    }

    // Google itself stopped the account until it is verified. Above everything
    // the bypass says: no route and no switch changes this, only the user in a
    // browser - and the client does not always offer the button for it.
    // Only while nothing has answered since: an answer after it means the
    // account was verified, whatever the log still says.
    let verify_due = f
        .verify
        .as_ref()
        .filter(|(ago, _)| *ago <= VERIFY_FOR && f.answer.is_none_or(|a| a > *ago));
    if let Some((ago, _)) = verify_due {
        return Headline {
            tone: Tone::Action,
            title: "Account verification required by Google".into(),
            detail: format!(
                "Google requested account verification — {}. Antigravity does not always show \
                 a button for this. Click below to open Google's page in your default \
                 browser — sign in there with the same account. After \
                 verification, send your message in Antigravity again.",
                ago_text(*ago)
            ),
            action: Some(Action::Verify),
        };
    }

    // Google errors the bypass cannot fix and must not be blamed for: both mean
    // the request got past the gate. Only while nothing has answered since.
    let unanswered = |ago: Duration| f.answer.is_none_or(|a| a > ago);
    let unauthorized = f
        .unauthorized
        .filter(|(ago, n)| *ago <= crate::gate::RECENT && *n >= UNAUTH_LINES && unanswered(*ago));
    if let Some((ago, _)) = unauthorized {
        return Headline {
            tone: Tone::Action,
            title: "Antigravity needs you to sign in again".into(),
            detail: format!(
                "Google returns error 401 — {}: Antigravity's credentials no longer \
                 match. Sign out of Antigravity and sign in again. The bypass cannot fix this \
                 error.",
                ago_text(ago)
            ),
            action: None,
        };
    }
    // A refusal newer than the 503/429 is the news; the 503/429 was an earlier turn.
    let overloaded = f.overloaded.as_ref().filter(|(ago, _, _)| {
        *ago <= crate::gate::RECENT
            && unanswered(*ago)
            && f.refusal.is_none_or(|(r, _)| r > *ago)
            && f.dropped.is_none_or(|d| d > *ago)
    });
    if let Some((ago, kind, model)) = overloaded {
        let which = if model.is_empty() {
            String::new()
        } else {
            format!(" for model «{model}»")
        };
        return match kind {
            crate::ls_log::OverloadKind::Capacity => Headline {
                tone: Tone::Action,
                title: "Google servers are overloaded".into(),
                detail: format!(
                    "Google returned error 503 — {}: no capacity is available{which}. The bypass \
                     did not cause this; the request reached Google. Try another model in \
                     Antigravity or try again later.",
                    ago_text(*ago)
                ),
                action: None,
            },
            crate::ls_log::OverloadKind::Quota => Headline {
                tone: Tone::Action,
                title: "Token limit reached".into(),
                detail: format!(
                    "Google returned error 429 — {}: the account has reached its token or credit \
                     limit{which}. The bypass did not cause this; the request reached Google. Try \
                     another model in Antigravity, switch accounts, or wait for the limit to reset.",
                    ago_text(*ago)
                ),
                action: None,
            },
        };
    }

    // The bypass needs an administrator to install and to repair. Asked for
    // only when there is something it would install or repair.
    let service_broken = f.bypass_on && (!f.relay_running || f.relay_outdated || !f.rules);
    if !f.admin && (!f.bypass_on || service_broken) {
        return Headline {
            tone: Tone::Action,
            title: "Administrator rights required".into(),
            detail: "They are required to install or repair the error 400 bypass. Account sign-in unlocking \
                     works without them."
                .into(),
            action: Some(Action::Elevate),
        };
    }

    if !f.patch_on || !f.bypass_on {
        let what = match (f.patch_on, f.bypass_on) {
            (false, false) => "Account sign-in unlocking and the error 400 bypass are off.",
            (false, true) => "Account sign-in unlocking is off.",
            _ => "The error 400 bypass is off.",
        };
        let closes = if f.patch_on {
            ""
        } else {
            " Antigravity will close for a few seconds."
        };
        return Headline {
            tone: Tone::Off,
            title: "Some features are off".into(),
            detail: format!("{what}{closes}"),
            action: Some(Action::EnableAll),
        };
    }

    if service_broken {
        return Headline {
            tone: Tone::Action,
            title: if !f.relay_running {
                "Bypass service is not running".into()
            } else if f.relay_outdated {
                "Bypass service is outdated".into()
            } else {
                "Bypass service is only partially working".into()
            },
            detail: "Without it, error 400 cannot be bypassed. The button reinstalls and starts it.".into(),
            action: Some(Action::Repair),
        };
    }

    // Something on this machine keeps part of the relay down (P53). Said with
    // the thing to do about it - the 400 it causes says nothing of the sort.
    if let Some(b) = &f.proxy_blocked {
        return blocked(b, &f.relay_exe);
    }
    // The DNS listener is the other half the relay cannot open by itself. Below
    // the proxy because the proxy carries everything while it is up, and above
    // "cut off" because a dead `:53` is a named, fixable cause and being cut
    // off is a guess.
    if let Some(b) = &f.dns_blocked {
        return blocked(b, &f.relay_exe);
    }
    if f.cut_off {
        match f.net_ok {
            Some(true) => {
                return Headline {
                    tone: Tone::Action,
                    title: "Antivirus or firewall is blocking the bypass".into(),
                    detail: format!(
                        "The bypass service has been unable to connect to any \
                         server for several minutes, although other programs have internet access. This can happen when \
                        antivirus software or a firewall is blocking it. Add file {} to your \
                        antivirus, firewall, or VPN exclusions, then click Repair.",
                        exe_or_default(&f.relay_exe)
                    ),
                    action: Some(Action::Repair),
                }
            }
            Some(false) => {
                return Headline {
                    tone: Tone::Off,
                    title: "No internet connection".into(),
                    detail: "Neither the bypass service nor the unlocker can connect to servers on the \
                             internet. Check your connection. If internet access works, antivirus \
                             or a firewall may have blocked both programs: add them to your \
                             exclusions."
                        .into(),
                    action: None,
                }
            }
            None => {}
        }
    }

    if !f.paid_restart_needed.is_empty() {
        let apps = f.paid_restart_needed.join(", ");
        return Headline {
            tone: Tone::Action,
            title: format!("Restart required for {apps}"),
            detail: format!("Restart {apps} to activate PAID mode."),
            action: None,
        };
    }

    if let Some(ago) = f
        .dropped
        .filter(|ago| unanswered(*ago) && f.refusal.is_none_or(|(r, _)| r > *ago))
    {
        let extra = f
            .paid_error
            .as_ref()
            .filter(|(err_ago, _)| unanswered(*err_ago))
            .map(|(_, err)| {
                format!(
                    " {} ({}, ID {}). See the Log tab for details.",
                    err.summary, err.host, err.conn_id
                )
            })
            .unwrap_or_default();
        return Headline {
            tone: Tone::Action,
            title: "The model request was interrupted".into(),
            detail: format!(
                "Antigravity lost its connection {}.{extra} Send your message again to check the connection.",
                ago_text(ago)
            ),
            action: None,
        };
    }

    if let Some((err_ago, err)) = f
        .paid_error
        .as_ref()
        .filter(|(ago, _)| unanswered(*ago) && f.refusal.is_none_or(|(r, _)| r > *ago))
    {
        return Headline {
            tone: Tone::Action,
            title: "PAID server failure".into(),
            detail: format!(
                "{} ({}, ID {}) — {}. See the Log tab for details.",
                err.summary,
                err.host,
                err.conn_id,
                ago_text(*err_ago)
            ),
            action: None,
        };
    }

    // A refusal newer than the newest answer is the live problem.
    let refused_last = match (f.refusal, f.answer) {
        (Some((r, _)), Some(a)) => r < a,
        (Some(_), None) => true,
        _ => false,
    };
    if refused_last {
        // With the door shut, Antigravity's calls go around the bypass: that
        // is the cause, and «Fixing» would promise a fix the relay cannot make.
        if let Some(b) = &f.door_blocked {
            return blocked(b, &f.relay_exe);
        }
        let (ago, lines) = f.refusal.unwrap_or_default();
        let via_free = f.answered.as_ref().is_some_and(Answered::via_free);
        let suggest_free = !via_free && !f.free_active && !f.paid_antigravity;
        let free_hint = if suggest_free {
            " A FREE license is recommended for a more reliable bypass."
        } else {
            ""
        };
        if ago > FIXING_FOR {
            return Headline {
                tone: Tone::Wait,
                title: "Check required".into(),
                detail: format!(
                    "The last attempt returned error 400 — {}, and no model has responded since. \
                     Send a message in Antigravity: if the error occurs again, the bypass will detect it \
                     and automatically switch routes.{free_hint}",
                    ago_text(ago)
                ),
                action: None,
            };
        }
        if lines >= STUCK_LINES {
            let detail = if via_free {
                format!(
                    "Most recent error: {}. Error 400 came through the FREE route. Restart \
                     Antigravity and send your message again. If that does not help, {}",
                    ago_text(ago),
                    super::report::when_stuck()
                )
            } else {
                format!(
                    "Most recent error: {}. The bypass tries routes automatically, but none has \
                     worked yet.{free_hint} \
                     If you use a VPN or proxy, try turning it off or changing its server, \
                     then send your message again. If that does not help, {}",
                    ago_text(ago),
                    super::report::when_stuck()
                )
            };
            return Headline {
                tone: Tone::Action,
                title: "Error 400 keeps recurring".into(),
                detail,
                action: None,
            };
        }
        let detail = match &f.answered {
            Some(a) if a.via_free() => {
                if !a.acted.is_empty() {
                    format!(
                        "Error 400 — {}. {}. Restart Antigravity and send your message again.",
                        ago_text(ago),
                        capitalise(&a.acted)
                    )
                } else {
                    format!(
                        "Error 400 — {} (FREE route). Restart Antigravity and send your message again.",
                        ago_text(ago)
                    )
                }
            }
            Some(a) if a.bypassed => format!(
                "Error 400 — {}. Antigravity contacted Google outside the bypass; within a minute its \
                 requests will go through the bypass. Send your message again — if that does not help, \
                 restart Antigravity.{free_hint}",
                ago_text(ago)
            ),
            Some(a) if !a.acted.is_empty() => format!(
                "Error 400 — {}. {}. Send your message again.{free_hint}",
                ago_text(ago),
                capitalise(&a.acted)
            ),
            _ => format!(
                "Error 400 — {}. The bypass detected it and is adjusting. Send your message again.{free_hint}",
                ago_text(ago)
            ),
        };
        return Headline {
            tone: Tone::Fixing,
            title: "Fixing".into(),
            detail,
            action: None,
        };
    }

    if let Some(ago) = f.answer {
        let route = f
            .route
            .as_deref()
            .filter(|r| !r.is_empty())
            .map(|r| format!(" · path: {r}"))
            .unwrap_or_default();
        return Headline {
            tone: Tone::Ok,
            title: "Working".into(),
            detail: format!("The model responded {}{route}.", ago_text(ago)),
            action: None,
        };
    }

    if !f.relay_reporting {
        return Headline {
            tone: Tone::Wait,
            title: "Service is starting".into(),
            detail: "This takes up to a minute. Then send a message in Antigravity.".into(),
            action: None,
        };
    }

    Headline {
        tone: Tone::Wait,
        title: "Everything is enabled".into(),
        detail: "Send a message in Antigravity chat — confirmation will appear here when the model \
                 responds."
            .into(),
        action: None,
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// «just now», «22 seconds ago», «3 minutes ago», «2 hours ago».
pub fn ago_text(d: Duration) -> String {
    let secs = d.as_secs();
    if secs < 15 {
        return "just now".to_string();
    }
    if secs < 60 {
        return format!(
            "{} {} ago",
            secs,
            plural(secs, "second", "seconds")
        );
    }
    let mins = secs / 60;
    if mins < 60 {
        return format!(
            "{} {} ago",
            mins,
            plural(mins, "minute", "minutes")
        );
    }
    let hours = mins / 60;
    format!("{} {} ago", hours, plural(hours, "hour", "hours"))
}

/// Return the English singular or plural form.
pub fn plural(n: u64, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 { one } else { many }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn working() -> Facts {
        Facts {
            admin: true,
            installs_found: true,
            patch_on: true,
            bypass_on: true,
            relay_running: true,
            relay_outdated: false,
            rules: true,
            relay_reporting: true,
            ..Facts::default()
        }
    }

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    /// G50, the report that started this: a refusal, then quiet. Quiet is not
    /// proof - the card must not turn green without a model answer after it.
    #[test]
    fn silence_after_a_refusal_is_not_working() {
        let f = Facts {
            refusal: Some((secs(300), 4)),
            answered: Some(Answered {
                acted: "selecting Google server addresses again".into(),
                route: String::new(),
                bypassed: false,
            }),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Fixing);
        assert!(
            h.detail.contains("Send your message again"),
            "{}",
            h.detail
        );
    }

    #[test]
    fn an_answer_after_the_refusal_is_working_and_says_by_which_path() {
        let f = Facts {
            refusal: Some((secs(300), 4)),
            answer: Some(secs(60)),
            route: Some("built-in exit".into()),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Ok);
        assert_eq!(h.title, "Working");
        assert!(h.detail.contains("1 minute ago"), "{}", h.detail);
        assert!(h.detail.contains("built-in exit"), "{}", h.detail);
    }

    /// Found live: an answer, then a refusal, then quiet. Once the refusal is
    /// older than the fixing window the card must not fall back to the answer
    /// before it and say «Working».
    #[test]
    fn an_old_refusal_after_the_last_answer_asks_for_a_check_not_a_green_card() {
        let f = Facts {
            refusal: Some((secs(13 * 60), 0)),
            answer: Some(secs(14 * 60)),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Wait);
        assert_eq!(h.title, "Check required");
        // And an answer after that same refusal is working again.
        let f = Facts {
            refusal: Some((secs(13 * 60), 0)),
            answer: Some(secs(60)),
            ..working()
        };
        assert_eq!(headline(&f).tone, Tone::Ok);
    }

    #[test]
    fn a_refusal_after_the_last_answer_is_the_live_problem() {
        let f = Facts {
            refusal: Some((secs(20), 4)),
            answer: Some(secs(600)),
            ..working()
        };
        assert_eq!(headline(&f).tone, Tone::Fixing);
    }

    #[test]
    fn set_up_and_unproven_asks_for_a_message_and_claims_nothing() {
        let h = headline(&working());
        assert_eq!(h.tone, Tone::Wait);
        assert!(!h.detail.contains("working"), "{}", h.detail);
        assert_eq!(h.action, None);
    }

    #[test]
    fn a_client_that_went_around_us_is_told_so_and_what_to_do() {
        let f = Facts {
            refusal: Some((secs(10), 4)),
            answered: Some(Answered {
                acted: String::new(),
                route: String::new(),
                bypassed: true,
            }),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Fixing);
        assert!(h.detail.contains("outside the bypass"), "{}", h.detail);
        assert!(
            h.detail.contains("restart Antigravity"),
            "{}",
            h.detail
        );
    }

    #[test]
    fn many_refusals_with_no_answer_stop_promising_and_say_what_to_try() {
        let f = Facts {
            refusal: Some((secs(10), STUCK_LINES)),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Action);
        assert_eq!(
            h.detail.contains("Save report"),
            super::super::report::ENABLED,
            "{}",
            h.detail
        );
    }

    #[test]
    fn switched_off_offers_the_one_button_and_warns_when_it_closes_antigravity() {
        let f = Facts {
            patch_on: false,
            bypass_on: false,
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.action, Some(Action::EnableAll));
        assert!(h.detail.contains("will close"), "{}", h.detail);
        // Only the bypass off: nothing gets closed.
        let f = Facts {
            bypass_on: false,
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.action, Some(Action::EnableAll));
        assert!(!h.detail.contains("will close"), "{}", h.detail);
    }

    #[test]
    fn without_admin_the_button_is_elevation_but_only_when_there_is_work_for_it() {
        let f = Facts {
            admin: false,
            bypass_on: false,
            ..working()
        };
        assert_eq!(headline(&f).action, Some(Action::Elevate));
        // Everything is installed and running: an unelevated window has nothing
        // to ask for.
        let f = Facts {
            admin: false,
            answer: Some(secs(30)),
            ..working()
        };
        assert_eq!(headline(&f).tone, Tone::Ok);
    }

    #[test]
    fn a_dead_or_old_service_is_repaired_by_one_button() {
        let f = Facts {
            relay_running: false,
            ..working()
        };
        let h = headline(&f);
        assert_eq!((h.tone, h.action), (Tone::Action, Some(Action::Repair)));
        let f = Facts {
            relay_outdated: true,
            ..working()
        };
        assert_eq!(headline(&f).title, "Bypass service is outdated");
        // Running, current, and still useless: nothing asks it anything.
        let f = Facts {
            rules: false,
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.action, Some(Action::Repair));
        assert_eq!(h.title, "Bypass service is only partially working");
    }

    #[test]
    fn nothing_installed_is_said_without_a_button() {
        let f = Facts {
            installs_found: false,
            patch_on: false,
            bypass_on: false,
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Off);
        assert_eq!(h.action, None);
    }

    #[test]
    fn english_plural_forms() {
        let minutes = |n| plural(n, "minute", "minutes");
        assert_eq!(minutes(1), "minute");
        assert_eq!(minutes(2), "minutes");
        assert_eq!(minutes(5), "minutes");
        assert_eq!(minutes(11), "minutes");
        assert_eq!(minutes(21), "minutes");
        assert_eq!(minutes(22), "minutes");
        assert_eq!(minutes(0), "minutes");
    }

    #[test]
    fn an_age_reads_as_a_person_would_say_it() {
        assert_eq!(ago_text(secs(3)), "just now");
        assert_eq!(ago_text(secs(22)), "22 seconds ago");
        assert_eq!(ago_text(secs(61)), "1 minute ago");
        assert_eq!(ago_text(secs(9 * 60)), "9 minutes ago");
        assert_eq!(ago_text(secs(2 * 3600 + 5)), "2 hours ago");
        assert_eq!(ago_text(secs(5 * 3600)), "5 hours ago");
    }

    #[test]
    fn an_acronym_stays_an_acronym_and_everything_else_gets_one_capital() {
        assert_eq!(provider_name("dns-ai.ru"), "DNS-AI.ru");
        assert_eq!(provider_name("custom DNS"), "Custom DNS");
        assert_eq!(provider_name("dns.example"), "DNS.EXAMPLE");
        // Must not panic on a name the pool could grow later.
        assert_eq!(provider_name(""), "");
        assert_eq!(provider_name("1.1.1.1"), "1.1.1.1");
    }

    #[test]
    fn only_a_note_written_after_the_refusal_answers_it() {
        assert!(answers(1_000, 1_000));
        assert!(answers(1_015, 1_000));
        assert!(answers(998, 1_000));
        assert!(!answers(940, 1_000));
        assert!(!answers(0, 1_000));
        assert!(answers(u64::MAX, 1_000));
        assert!(!answers(0, u64::MAX));
    }

    fn blocker(what: &str, cause: &str, by: &str) -> crate::gate::Blocker {
        crate::gate::Blocker {
            what: what.into(),
            addr: if what == "door" {
                "127.65.71.1:443"
            } else {
                "127.0.0.1:53129"
            }
            .into(),
            cause: cause.into(),
            by: by.into(),
            error: "os error 10013".into(),
        }
    }

    /// P53: a proxy the relay cannot bind is said with the fix, even while the
    /// model still answers through what is left of the bypass.
    #[test]
    fn a_blocked_proxy_says_what_to_add_to_the_antivirus() {
        let f = Facts {
            answer: Some(secs(5)),
            proxy_blocked: Some(blocker("proxy", "denied", "")),
            relay_exe: r"C:\ProgramData\AGUnlocker\ag_dns.exe".into(),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.tone, Tone::Action);
        assert_eq!(h.title, "Antivirus is blocking the bypass");
        assert!(
            h.detail.contains(r"C:\ProgramData\AGUnlocker\ag_dns.exe"),
            "{}",
            h.detail
        );
        assert!(h.detail.contains("53129"), "{}", h.detail);
        assert_eq!(h.action, Some(Action::Repair));
    }

    /// The door matters when the 400 is happening: then it is the reason, named
    /// with the program holding the port. While answers come, it is not news.
    #[test]
    fn a_shut_door_is_the_reason_for_a_refusal_and_names_who_holds_443() {
        let door = Some(blocker("door", "held", "vmware-hostd.exe"));
        let refused = Facts {
            refusal: Some((secs(20), 4)),
            door_blocked: door.clone(),
            ..working()
        };
        let h = headline(&refused);
        assert_eq!(h.tone, Tone::Action);
        assert_eq!(h.title, "Port 443 is held by another program");
        assert!(h.detail.contains("«vmware-hostd.exe»"), "{}", h.detail);
        let answering = Facts {
            answer: Some(secs(5)),
            refusal: Some((secs(60), 4)),
            door_blocked: door,
            ..working()
        };
        assert_eq!(headline(&answering).tone, Tone::Ok);
    }

    #[test]
    fn a_reserved_port_asks_for_winnat_to_be_restarted() {
        let f = Facts {
            refusal: Some((secs(20), 4)),
            door_blocked: Some(blocker("door", "reserved", "")),
            ..working()
        };
        let h = headline(&f);
        assert_eq!(h.title, "Windows reserved port 443");
        assert!(h.detail.contains("net stop winnat"), "{}", h.detail);
    }

    /// A relay nothing answers: blocked if this window gets out, offline if it
    /// does not, and no verdict before the window has asked.
    #[test]
    fn a_cut_off_relay_is_told_apart_from_a_machine_with_no_internet() {
        let blocked = Facts {
            cut_off: true,
            net_ok: Some(true),
            ..working()
        };
        let h = headline(&blocked);
        assert_eq!(h.title, "Antivirus or firewall is blocking the bypass");
        assert_eq!(h.action, Some(Action::Repair));
        assert!(exclusion_path(&blocked, &h).is_some());
        let denied = Facts {
            dns_blocked: Some(crate::gate::Blocker {
                what: "dns".into(),
                addr: "127.0.0.1:53".into(),
                cause: "denied".into(),
                by: String::new(),
                error: "access denied".into(),
            }),
            ..working()
        };
        let hd = headline(&denied);
        assert!(exclusion_path(&denied, &hd).is_some());
        let ok = working();
        assert!(exclusion_path(&ok, &headline(&ok)).is_none());
        let offline = Facts {
            cut_off: true,
            net_ok: Some(false),
            ..working()
        };
        assert_eq!(headline(&offline).title, "No internet connection");
        let unasked = Facts {
            cut_off: true,
            net_ok: None,
            ..working()
        };
        assert_eq!(headline(&unasked).title, "Everything is enabled");
    }

    /// Google stopped the account: the card says so above everything, red, with
    /// the one button that helps - even with the bypass switched off, which has
    /// nothing to do with it.
    #[test]
    fn a_verification_demand_tops_the_card_until_an_answer_follows() {
        let url = "https://accounts.google.com/signin/continue?a=1&b=2".to_string();
        let asked = Facts {
            verify: Some((secs(120), url.clone())),
            answer: Some(secs(900)),
            bypass_on: false,
            ..working()
        };
        let h = headline(&asked);
        assert_eq!(h.tone, Tone::Action);
        assert_eq!(h.action, Some(Action::Verify));

        let answered_since = Facts {
            verify: Some((secs(120), url.clone())),
            answer: Some(secs(30)),
            ..working()
        };
        assert_ne!(headline(&answered_since).action, Some(Action::Verify));

        let stale = Facts {
            verify: Some((VERIFY_FOR + secs(1), url)),
            ..working()
        };
        assert_ne!(headline(&stale).action, Some(Action::Verify));
    }

    /// A 503 is Google out of capacity, not the bypass: the card says to pick
    /// another model, and lets go once a model answers or a 400 comes after it.
    #[test]
    fn a_503_asks_for_another_model_until_an_answer_follows() {
        let busy = Facts {
            overloaded: Some((
                secs(60),
                crate::ls_log::OverloadKind::Capacity,
                "gemini-3.8-flash-high".into(),
            )),
            answer: Some(secs(900)),
            ..working()
        };
        let h = headline(&busy);
        assert_eq!(h.title, "Google servers are overloaded");
        assert!(h.detail.contains("gemini-3.8-flash-high"), "{}", h.detail);
        assert!(h.detail.contains("another model"), "{}", h.detail);

        let answered = Facts {
            overloaded: Some((
                secs(60),
                crate::ls_log::OverloadKind::Capacity,
                String::new(),
            )),
            answer: Some(secs(10)),
            ..working()
        };
        assert_ne!(headline(&answered).title, "Google servers are overloaded");

        let refused_after = Facts {
            overloaded: Some((
                secs(300),
                crate::ls_log::OverloadKind::Capacity,
                String::new(),
            )),
            refusal: Some((secs(30), 4)),
            ..working()
        };
        assert_ne!(headline(&refused_after).title, "Google servers are overloaded");
    }

    #[test]
    fn a_429_reports_token_limit_exhausted() {
        let quota = Facts {
            overloaded: Some((secs(45), crate::ls_log::OverloadKind::Quota, String::new())),
            answer: Some(secs(900)),
            ..working()
        };
        let h = headline(&quota);
        assert_eq!(h.title, "Token limit reached");
        assert!(h.detail.contains("429"), "{}", h.detail);
        assert!(h.detail.contains("token or credit limit"), "{}", h.detail);

        let answered = Facts {
            answer: Some(secs(10)),
            ..quota.clone()
        };
        assert_ne!(headline(&answered).title, "Token limit reached");

        let refused_after = Facts {
            refusal: Some((secs(20), 4)),
            ..quota
        };
        assert_ne!(headline(&refused_after).title, "Token limit reached");
    }

    #[test]
    fn a_dropped_generation_supersedes_an_old_answer() {
        let mut f = Facts {
            answer: Some(secs(2100)),
            dropped: Some(secs(30)),
            ..working()
        };
        assert_eq!(headline(&f).title, "The model request was interrupted");
        f.answer = Some(secs(5));
        assert_eq!(headline(&f).tone, Tone::Ok);
    }

    /// A 401 that keeps coming is a credential Google no longer accepts: the
    /// card asks for a re-login; a single one is a token refreshed late.
    #[test]
    fn repeated_401_asks_to_sign_in_again() {
        let bad = Facts {
            unauthorized: Some((secs(30), 12)),
            ..working()
        };
        let h = headline(&bad);
        assert_eq!(h.title, "Antigravity needs you to sign in again");
        assert!(h.detail.contains("Sign out"), "{}", h.detail);

        let once = Facts {
            unauthorized: Some((secs(30), 1)),
            ..working()
        };
        assert_ne!(headline(&once).title, h.title);

        let answered = Facts {
            unauthorized: Some((secs(30), 12)),
            answer: Some(secs(5)),
            ..working()
        };
        assert_ne!(headline(&answered).title, h.title);
    }

    #[test]
    fn paid_error_and_dropped_with_cause_surface_conn_id_and_summary() {
        let err = crate::gate::PaidFailure {
            at: crate::gate::now_unix().saturating_sub(15),
            conn_id: "c778899".into(),
            host: "daily-cloudcode-pa.googleapis.com:443".into(),
            stage: "pre_connect_status".into(),
            status: 503,
            reason: "store_timeout".into(),
            summary: "Store license check failed (503)".into(),
        };
        let f_only = Facts {
            paid_error: Some((secs(15), err.clone())),
            answer: Some(secs(600)),
            ..working()
        };
        let h_only = headline(&f_only);
        assert_eq!(h_only.tone, Tone::Action);
        assert_eq!(h_only.title, "PAID server failure");
        assert!(h_only.detail.contains("c778899"), "{}", h_only.detail);
        assert!(
            h_only.detail.contains("Store license check failed (503)"),
            "{}",
            h_only.detail
        );

        let f_drop = Facts {
            dropped: Some(secs(10)),
            paid_error: Some((secs(12), err)),
            answer: Some(secs(600)),
            ..working()
        };
        let h_drop = headline(&f_drop);
        assert_eq!(h_drop.title, "The model request was interrupted");
        assert!(h_drop.detail.contains("c778899"), "{}", h_drop.detail);
        assert!(h_drop.detail.contains("Log"), "{}", h_drop.detail);

        let recovered = Facts {
            answer: Some(secs(2)),
            ..f_drop
        };
        assert_eq!(headline(&recovered).tone, Tone::Ok);
    }

    #[test]
    fn facts_read_requires_relay_last_ok_proof_for_route_badge() {
        let mut s = Status {
            admin: true,
            installs: Vec::new(),
            client_patch: crate::ops::State::On,
            watchdog: crate::ops::State::On,
            dns: crate::ops::State::On,
            local_proxy: crate::ops::State::On,
            own_proxy: crate::ops::State::Off,
            group_proxy: crate::ops::State::Off,
            own_proxy_configured: false,
            group_proxy_configured: false,
            dns_rotation: crate::ops::State::Off,
            vpn: None,
            own_proxy_text: String::new(),
            custom_dns_text: String::new(),
            relay_outdated: false,
            relay_running: true,
            rules: true,
            providers: Vec::new(),
            paid_apps: Vec::new(),
            paid_restart_needed: Vec::new(),
            relay_egress: None,
        };
        s.installs.push(crate::ops::InstallRow {
            label: "Antigravity 2.0",
            path: Some("C:\\AG".into()),
            patched: Some(true),
            manual: false,
        });
        let now = crate::gate::now_unix();
        let no_proof_view = View {
            answered: Some(crate::ls_log::Sighting {
                ago: secs(10),
                count: 1,
            }),
            relay: Some(crate::gate::Report {
                at: now,
                last_ok: None,
                ..Default::default()
            }),
            ..Default::default()
        };
        let facts_no_proof = Facts::read(&s, &no_proof_view, Duration::ZERO);
        assert_eq!(facts_no_proof.route, None);

        let paid_proof_view = View {
            answered: Some(crate::ls_log::Sighting {
                ago: secs(2),
                count: 1,
            }),
            relay: Some(crate::gate::Report {
                at: now,
                last_ok: Some(crate::gate::Proof {
                    at: now.saturating_sub(2),
                    route: crate::routes::PAID_LABEL.into(),
                }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let facts_paid_proof = Facts::read(&s, &paid_proof_view, Duration::ZERO);
        assert_eq!(
            facts_paid_proof.route.as_deref(),
            Some(crate::routes::PAID_LABEL)
        );
    }

    #[test]
    fn non_free_400_advises_getting_free_only_when_free_is_inactive() {
        let fixing_no_free = Facts {
            refusal: Some((secs(20), 4)),
            answered: Some(Answered {
                acted: "built-in exit route deferred for 5 min".into(),
                route: crate::routes::Kind::Exits.label().into(),
                bypassed: false,
            }),
            free_active: false,
            ..working()
        };
        let h_fixing = headline(&fixing_no_free);
        assert_eq!(h_fixing.tone, Tone::Fixing);
        assert!(
            h_fixing
                .detail
                .contains("A FREE license is recommended"),
            "{}",
            h_fixing.detail
        );
        assert!(
            !h_fixing.detail.contains("Restart Antigravity"),
            "{}",
            h_fixing.detail
        );

        let stuck_no_free = Facts {
            refusal: Some((secs(20), STUCK_LINES)),
            ..fixing_no_free.clone()
        };
        let h_stuck = headline(&stuck_no_free);
        assert_eq!(h_stuck.tone, Tone::Action);
        assert!(
            h_stuck.detail.contains("A FREE license is recommended"),
            "{}",
            h_stuck.detail
        );

        let fixing_with_free = Facts {
            free_active: true,
            ..fixing_no_free.clone()
        };
        let h_with_free = headline(&fixing_with_free);
        assert!(
            !h_with_free.detail.contains("FREE"),
            "{}",
            h_with_free.detail
        );

        let fixing_with_paid = Facts {
            paid_antigravity: true,
            ..fixing_no_free
        };
        let h_with_paid = headline(&fixing_with_paid);
        assert!(
            !h_with_paid.detail.contains("FREE"),
            "{}",
            h_with_paid.detail
        );
    }

    #[test]
    fn free_400_advises_restarting_antigravity_without_suggesting_free() {
        let free_route = crate::routes::Kind::Group.label().to_string();
        let fixing_free = Facts {
            refusal: Some((secs(15), 4)),
            answered: Some(Answered {
                acted: "group proxy route deferred for 5 min".into(),
                route: free_route.clone(),
                bypassed: false,
            }),
            free_active: true,
            ..working()
        };
        let h_fixing = headline(&fixing_free);
        assert_eq!(h_fixing.tone, Tone::Fixing);
        assert!(
            h_fixing.detail.contains("Restart Antigravity"),
            "{}",
            h_fixing.detail
        );
        assert!(
            !h_fixing.detail.contains("A FREE license is recommended"),
            "{}",
            h_fixing.detail
        );

        let fixing_free_no_acted = Facts {
            answered: Some(Answered {
                acted: String::new(),
                route: free_route,
                bypassed: false,
            }),
            ..fixing_free.clone()
        };
        let h_no_acted = headline(&fixing_free_no_acted);
        assert!(
            h_no_acted.detail.contains("Restart Antigravity"),
            "{}",
            h_no_acted.detail
        );

        let stuck_free = Facts {
            refusal: Some((secs(15), STUCK_LINES)),
            ..fixing_free
        };
        let h_stuck = headline(&stuck_free);
        assert_eq!(h_stuck.tone, Tone::Action);
        assert!(
            h_stuck.detail.contains("Restart Antigravity"),
            "{}",
            h_stuck.detail
        );
        assert!(
            !h_stuck.detail.contains("A FREE license is recommended"),
            "{}",
            h_stuck.detail
        );
    }

    #[test]
    fn facts_read_tracks_last_400_route_and_free_active_state() {
        let mut s = Status {
            admin: true,
            installs: Vec::new(),
            client_patch: crate::ops::State::On,
            watchdog: crate::ops::State::On,
            dns: crate::ops::State::On,
            local_proxy: crate::ops::State::On,
            own_proxy: crate::ops::State::Off,
            group_proxy: crate::ops::State::On,
            own_proxy_configured: false,
            group_proxy_configured: true,
            dns_rotation: crate::ops::State::Off,
            vpn: None,
            own_proxy_text: String::new(),
            custom_dns_text: String::new(),
            relay_outdated: false,
            relay_running: true,
            rules: true,
            providers: Vec::new(),
            paid_apps: Vec::new(),
            paid_restart_needed: Vec::new(),
            relay_egress: None,
        };
        let now = crate::gate::now_unix();
        let view = View {
            refused_long: Some(crate::ls_log::Sighting {
                ago: secs(5),
                count: 4,
            }),
            seen: Some(crate::ls_log::Sighting {
                ago: secs(5),
                count: 4,
            }),
            relay: Some(crate::gate::Report {
                at: now,
                last_400: Some(crate::gate::Episode {
                    at: now.saturating_sub(4),
                    count: 4,
                    acted: "route deferred".into(),
                    route: crate::routes::Kind::Group.label().into(),
                    bypassed: false,
                }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let f_on = Facts::read(&s, &view, Duration::ZERO);
        assert!(f_on.free_active);
        assert!(f_on.answered.as_ref().is_some_and(Answered::via_free));

        for inactive in [
            crate::ops::State::Off,
            crate::ops::State::Partial("rejected".into()),
            crate::ops::State::OffNote("disabled".into()),
        ] {
            s.group_proxy = inactive;
            assert!(!Facts::read(&s, &view, Duration::ZERO).free_active);
        }
    }

    #[test]
    fn paid_restart_needed_asks_user_to_restart_specific_apps() {
        let f1 = Facts {
            paid_restart_needed: vec!["Antigravity 2.0".into()],
            ..working()
        };
        let h1 = headline(&f1);
        assert_eq!(h1.tone, Tone::Action);
        assert_eq!(h1.title, "Restart required for Antigravity 2.0");
        assert!(h1.detail.contains("Restart Antigravity 2.0 to activate PAID mode"));

        let f2 = Facts {
            paid_restart_needed: vec!["Antigravity 2.0".into(), "Codex CLI".into()],
            ..working()
        };
        let h2 = headline(&f2);
        assert_eq!(h2.tone, Tone::Action);
        assert_eq!(h2.title, "Restart required for Antigravity 2.0, Codex CLI");
        assert!(h2.detail.contains("Antigravity 2.0, Codex CLI"));

        let f_clear = working();
        assert_eq!(headline(&f_clear).tone, Tone::Wait);
    }
}
