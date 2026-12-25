//! `status` and `watch` run the engine here, in this process, and record nothing (ADR 0001).

use config::Config;
use engine::{Command, Engine, Shared};
use std::{
    sync::MutexGuard,
    thread,
    time::{Duration, Instant},
};
use verdict::{Finding, Outcome, Rule, Step};

/// `status` measures at least this long: a fault must last `verdict.sustain_s` (5 s) before the
/// Verdict names it, and the first Rounds take a moment.
pub const MEASURE: Duration = Duration::from_secs(8);
/// It goes on this long at most, for a fault that began late.
const LONGEST: Duration = Duration::from_secs(20);

/// The engine, measuring in this process with its History in memory only.
pub struct Measurement {
    engine: Engine,
    config: Config,
}

impl Measurement {
    pub fn start(mut config: Config) -> Self {
        // Nobody is away from a command they just ran.
        config.pause_when_idle = false;
        if let Some(why) = probe::icmp_blocked() {
            eprintln!("blinkengraphs: {why}");
        }
        let m = Self {
            engine: Engine::start(config.clone(), None, false, || {}, Box::new(|| false)),
            config,
        };
        // Rounds sent while a launch settles are dropped, and a slow Probe's next is a minute
        // off: the Captive-portal member's. Starting the Probes again sends each one now.
        while m
            .shared()
            .history
            .pause_end()
            .is_some_and(|t| t > model::now_f64())
        {
            thread::sleep(Duration::from_millis(50));
        }
        m.engine
            .send(Command::Reconfigure(Box::new(m.config.clone())));
        m
    }

    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.engine.shared.lock().unwrap()
    }

    /// The status once there is a Verdict to give.
    pub fn settled(&self) -> ipc::Status {
        let start = Instant::now();
        loop {
            thread::sleep(Duration::from_millis(100));
            let ran = start.elapsed();
            if ran < MEASURE {
                continue;
            }
            let answered = {
                let s = self.shared();
                settled(&s.findings, &s.walk)
            };
            let status = self.status();
            if ran >= LONGEST || answered && !undecided(&status) {
                return status;
            }
        }
    }

    pub fn status(&self) -> ipc::Status {
        let s = self.shared();
        let public = s
            .public
            .iter()
            .flat_map(|[v4, v6]| [(false, v4), (true, v6)])
            .map(|(v6, r)| probe::public::line(v6, r).0)
            .collect();
        meters::status(
            &s.history,
            &self.config,
            &s.findings,
            &s.links,
            public,
            s.paused,
            model::now(),
        )
    }
}

/// Whether the Verdict has its answer: it is judging, and it doesn't say All clear while a rule
/// that fires waits out `sustain_s`.
fn settled(findings: &[Finding], walk: &[Step]) -> bool {
    let waiting = matches!(
        findings.first().and_then(|f| f.rule),
        Some(Rule::Checking | Rule::Resuming)
    );
    let clear = findings.iter().all(|f| f.rule.is_none());
    !waiting && !(clear && walk.iter().any(|s| s.outcome == Outcome::Fired))
}

/// Whether it says All clear while a Probe answers only sometimes. A few Rounds of random loss
/// fall on either side of a rule's threshold, so more of them decide it.
fn undecided(s: &ipc::Status) -> bool {
    s.findings.iter().all(|f| f.rule.is_none())
        && s.links
            .iter()
            .flat_map(|l| &l.probes)
            .any(|p| !p.denied && p.loss > 0.0 && p.loss < 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ipc::{LinkStatus, ProbeStatus, Status};
    use verdict::{FaultDomain, Severity};

    #[test]
    fn status_waits_for_a_firing_rule_to_show() {
        let finding = |rule| Finding {
            rule,
            domain: FaultDomain::Isp,
            severity: Severity::Warn,
            headline: String::new(),
        };
        let step = |outcome| Step {
            outcome,
            check: "ISP",
            detail: String::new(),
            reads: vec![],
        };
        let clear = [finding(None)];
        assert!(!settled(&[finding(Some(Rule::Resuming))], &[]));
        assert!(!settled(&[finding(Some(Rule::Checking))], &[]));
        assert!(settled(&clear, &[step(Outcome::Passed)]));
        assert!(!settled(&clear, &[step(Outcome::Fired)]));
        assert!(settled(
            &[finding(Some(Rule::IspLoss))],
            &[step(Outcome::Fired)]
        ));
        assert!(settled(&[finding(Some(Rule::Offline))], &[]));
    }

    #[test]
    fn all_clear_with_some_loss_measures_on() {
        let status = |rule: Option<&str>, loss, denied| Status {
            findings: vec![ipc::Finding {
                rule: rule.map(String::from),
                ..Default::default()
            }],
            links: vec![LinkStatus {
                probes: vec![ProbeStatus {
                    loss,
                    denied,
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(undecided(&status(None, 0.2, false)));
        assert!(!undecided(&status(None, 0.0, false)));
        // One that never answers, such as IPv6 where there is none, is not loss.
        assert!(!undecided(&status(None, 1.0, false)));
        assert!(!undecided(&status(None, 0.2, true)));
        assert!(!undecided(&status(Some("isp-loss"), 0.2, false)));
    }
}
