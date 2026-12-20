//! The central practice engine — one scoring core behind the TUI Practice tab
//! and the browser companion's Recommend tab (via `GET /recommend`).
//!
//! What it models, per user, from the full local history:
//! - **Per-tag skill**: a recency-decayed, clean-solve-weighted 75th percentile
//!   of the ratings you've ACed in that tag. Solves bled through many WAs count
//!   less than first-try ACs; last year's grind counts less than last week's.
//! - **Freshness**: problems are dated by their contest (joined through the
//!   contests table, contest-id ordering as fallback), so recommendations skew
//!   to recent problemsets instead of decade-old classics.
//! - **Fragility**: attempted-but-never-solved problems are tracked separately
//!   and surface through the `upsolve` mode and skill discounts.
//!
//! Query modes:
//! - `auto`     — balanced: learning zone + weak topics + fresh problems.
//! - `weakness` — heaviest on the tags your skill lags behind your level.
//! - `push`     — above your ceiling on your strongest tags.
//! - `refresh`  — spaced repetition: topics you knew but haven't touched lately.
//! - `upsolve`  — problems you attempted and never got accepted.
//! - `explore`  — core topics you have never solved, at an accessible level.
//! - `plan`     — the goal-driven rung-by-rung curriculum (the old Target tab).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Utc};
use serde::Serialize;

use crate::data::models::*;
use crate::engine::noi;
use crate::engine::target;

pub const DEFAULT_COUNT: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Auto,
    Weakness,
    Push,
    Refresh,
    Upsolve,
    Explore,
    Plan,
}

impl Mode {
    pub const ALL: [Mode; 7] = [
        Mode::Auto,
        Mode::Weakness,
        Mode::Push,
        Mode::Refresh,
        Mode::Upsolve,
        Mode::Explore,
        Mode::Plan,
    ];

    pub fn parse(s: &str) -> Mode {
        match s.trim().to_lowercase().as_str() {
            "weakness" | "weak" => Mode::Weakness,
            "push" | "stretch" => Mode::Push,
            "refresh" | "rusty" => Mode::Refresh,
            "upsolve" | "redeem" | "unfinished" => Mode::Upsolve,
            "explore" | "new" => Mode::Explore,
            "plan" | "target" | "roadmap" => Mode::Plan,
            _ => Mode::Auto,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Mode::Auto => "Auto",
            Mode::Weakness => "Weakness",
            Mode::Push => "Push",
            Mode::Refresh => "Refresh",
            Mode::Upsolve => "Upsolve",
            Mode::Explore => "Explore",
            Mode::Plan => "Plan",
        }
    }

    pub fn describe(&self) -> &'static str {
        match self {
            Mode::Auto => "balanced mix: learning zone, weak topics, fresh problems",
            Mode::Weakness => "attack the tags where your skill lags your level",
            Mode::Push => "above your ceiling, on your strongest topics",
            Mode::Refresh => "topics you knew but haven't touched in a while",
            Mode::Upsolve => "upsolve: problems you attempted but never got accepted",
            Mode::Explore => "core topics you've never solved, at an entry level",
            Mode::Plan => "rung-by-rung curriculum toward your goal rating",
        }
    }

    pub fn next(&self) -> Mode {
        let i = Mode::ALL.iter().position(|m| m == self).unwrap_or(0);
        Mode::ALL[(i + 1) % Mode::ALL.len()]
    }

    pub fn prev(&self) -> Mode {
        let i = Mode::ALL.iter().position(|m| m == self).unwrap_or(0);
        Mode::ALL[(i + Mode::ALL.len() - 1) % Mode::ALL.len()]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PracticeQuery {
    pub mode: Mode,
    /// Restrict recommendations to one platform, or include all platforms.
    pub platform: Option<Platform>,
    /// Lowercased tag filters; matched according to `tag_match`.
    pub tags: Vec<String>,
    pub exclude_tags: Vec<String>,
    pub tag_match: TagMatch,
    /// AtCoder's independent rating, used to score AtCoder tasks on their own scale.
    pub atcoder_rating: Option<u32>,
    pub min_rating: Option<u32>,
    pub max_rating: Option<u32>,
    /// Only problems from contests in or after this year (freshness hard filter).
    pub min_year: Option<i32>,
    pub count: usize,
    /// Goal rating; defaults to the next rank milestone above the user.
    pub goal: Option<u32>,
    /// Extra rating points above the mode's usual target, for learning modes.
    pub difficulty_offset: u32,
    /// Weight recommendations by Singapore NOI / IOI Syllabus topic relevance.
    pub noi_weighted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TagMatch {
    And,
    #[default]
    Or,
}

impl TagMatch {
    pub fn label(self) -> &'static str {
        match self {
            Self::And => "AND",
            Self::Or => "OR",
        }
    }
}

impl Default for PracticeQuery {
    fn default() -> Self {
        Self {
            mode: Mode::Auto,
            platform: None,
            tags: Vec::new(),
            exclude_tags: Vec::new(),
            tag_match: TagMatch::Or,
            atcoder_rating: None,
            min_rating: None,
            max_rating: None,
            min_year: None,
            count: DEFAULT_COUNT,
            goal: None,
            difficulty_offset: 0,
            noi_weighted: true,
        }
    }
}

/// Parse an HTTP query string (`mode=weakness&tags=dp,graphs&min=1200…`).
pub fn parse_query(qs: &str) -> PracticeQuery {
    parse_query_with_defaults(qs, PracticeQuery::default())
}

/// Like [`parse_query`], using caller-provided defaults for values not present
/// in the query string (for example the saved NOI-weighting preference).
pub fn parse_query_with_defaults(qs: &str, mut q: PracticeQuery) -> PracticeQuery {
    for pair in qs.split('&') {
        let mut it = pair.splitn(2, '=');
        let key = it.next().unwrap_or("");
        let val = url_decode(it.next().unwrap_or(""));
        match key {
            "mode" => q.mode = Mode::parse(&val),
            "tags" => {
                q.tags = val
                    .split(',')
                    .map(|t| t.trim().to_lowercase())
                    .filter(|t| !t.is_empty())
                    .collect()
            }
            "exclude" | "exclude_tags" => {
                q.exclude_tags = val
                    .split(',')
                    .map(|t| t.trim().to_lowercase())
                    .filter(|t| !t.is_empty())
                    .collect()
            }
            "min" | "min_rating" => q.min_rating = val.parse().ok(),
            "max" | "max_rating" => q.max_rating = val.parse().ok(),
            "year" | "min_year" => q.min_year = val.parse().ok(),
            "count" => {
                if let Ok(n) = val.parse::<usize>() {
                    q.count = n.clamp(1, 100);
                }
            }
            "goal" => q.goal = val.parse().ok().map(target::clamp_target),
            "noi" | "noi_weighted" => {
                q.noi_weighted = !matches!(
                    val.trim().to_ascii_lowercase().as_str(),
                    "0" | "false" | "off" | "no"
                );
            }
            _ => {}
        }
    }
    q
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            // %XX decode; fall back to the raw byte on bad input
            match std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                Some(v) => {
                    out.push(v);
                    i += 3;
                }
                None => {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Debug, Clone, Serialize)]
pub struct TagSkill {
    pub tag: String,
    /// Estimated comfortable rating in this tag.
    pub skill: u32,
    /// How much (decayed) evidence backs the estimate.
    pub volume: f64,
    pub solved: u32,
    /// Distinct problems attempted but never ACed.
    pub attempted_only: u32,
    /// Days since the last submission touching this tag.
    pub days_since: Option<i64>,
    /// True when this tag drags noticeably below the user's overall level.
    pub weak: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PracticeRec {
    pub problem: Problem,
    pub score: f64,
    pub reasons: Vec<String>,
    /// Contest year, when the contest is known.
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PracticeSummary {
    /// Practice level estimated from solves (blended with official rating).
    pub level: u32,
    pub official_rating: Option<u32>,
    pub goal: u32,
    pub goal_rank: &'static str,
    /// 0..100 goal readiness (from the curriculum analysis), when history exists.
    pub readiness_pct: Option<u32>,
    pub total_solved: usize,
    pub mode: Mode,
    pub mode_note: &'static str,
    /// Weakest curriculum tags first (the ones worth practicing).
    pub weak_tags: Vec<TagSkill>,
    pub strong_tags: Vec<TagSkill>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PracticeReport {
    pub summary: PracticeSummary,
    pub recs: Vec<PracticeRec>,
}

// ---------------------------------------------------------------------------
// history digestion

struct ProblemHistory {
    rating: Option<u32>,
    tags: Vec<String>,
    first_ac: Option<chrono::DateTime<Utc>>,
    attempts_before_ac: u32,
    total_attempts: u32,
    last_touch: chrono::DateTime<Utc>,
}

fn digest_history(submissions: &[Submission]) -> HashMap<String, ProblemHistory> {
    // Order submissions oldest → newest per problem so "attempts before AC"
    // means what it says. get_submissions returns newest-first; don't rely on it.
    let mut by_problem: HashMap<String, Vec<&Submission>> = HashMap::new();
    for s in submissions {
        by_problem.entry(submission_key(s)).or_default().push(s);
    }
    let mut out = HashMap::new();
    for (key, mut subs) in by_problem {
        subs.sort_by_key(|s| s.submitted_at);
        let mut h = ProblemHistory {
            rating: None,
            tags: Vec::new(),
            first_ac: None,
            attempts_before_ac: 0,
            total_attempts: 0,
            last_touch: subs[0].submitted_at,
        };
        for s in &subs {
            h.total_attempts += 1;
            h.last_touch = h.last_touch.max(s.submitted_at);
            if h.rating.is_none() {
                h.rating = s.rating;
            }
            if h.tags.is_empty() && !s.tags.is_empty() {
                h.tags = noi::canonical_tags(&s.tags);
            }
            if s.verdict == Verdict::Accepted && h.first_ac.is_none() {
                h.first_ac = Some(s.submitted_at);
                h.attempts_before_ac = h.total_attempts - 1;
            }
        }
        out.insert(key, h);
    }
    out
}

/// Weight of one solve as skill evidence: decays with age, discounted when the
/// AC needed many wrong attempts.
fn solve_weight(days_old: f64, wa_before_ac: u32) -> f64 {
    let decay = 0.5_f64.powf(days_old / 240.0).max(0.05);
    let clean = 1.0 / (1.0 + 0.3 * wa_before_ac as f64);
    decay * clean
}

fn weighted_percentile(mut values: Vec<(u32, f64)>, pct: f64) -> Option<u32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by_key(|(r, _)| *r);
    let total: f64 = values.iter().map(|(_, w)| w).sum();
    if total <= 0.0 {
        return values.last().map(|(r, _)| *r);
    }
    let cut = total * pct;
    let mut acc = 0.0;
    for (r, w) in &values {
        acc += w;
        if acc >= cut {
            return Some(*r);
        }
    }
    values.last().map(|(r, _)| *r)
}

fn compute_skills(
    history: &HashMap<String, ProblemHistory>,
    now: chrono::DateTime<Utc>,
) -> (HashMap<String, TagSkill>, Option<u32>) {
    let mut per_tag: HashMap<String, Vec<(u32, f64)>> = HashMap::new();
    let mut per_tag_meta: HashMap<String, (u32, u32, Option<i64>)> = HashMap::new(); // solved, attempted_only, min days
    let mut overall: Vec<(u32, f64)> = Vec::new();

    for h in history.values() {
        let days_since = (now - h.last_touch).num_days();
        let solved = h.first_ac.is_some();
        if let (Some(rating), Some(ac_at)) = (h.rating, h.first_ac) {
            let w = solve_weight((now - ac_at).num_days().max(0) as f64, h.attempts_before_ac);
            overall.push((rating, w));
            for tag in &h.tags {
                per_tag.entry(tag.clone()).or_default().push((rating, w));
            }
        }
        for tag in &h.tags {
            let meta = per_tag_meta.entry(tag.clone()).or_insert((0, 0, None));
            if solved {
                meta.0 += 1;
            } else {
                meta.1 += 1;
            }
            meta.2 = Some(match meta.2 {
                Some(d) => d.min(days_since),
                None => days_since,
            });
        }
    }

    let overall_level = weighted_percentile(overall, 0.75);

    let mut skills = HashMap::new();
    for (tag, samples) in per_tag {
        let volume: f64 = samples.iter().map(|(_, w)| w).sum();
        let skill = weighted_percentile(samples, 0.75).unwrap_or(800);
        let (solved, attempted_only, days_since) =
            per_tag_meta.get(&tag).copied().unwrap_or((0, 0, None));
        skills.insert(
            tag.clone(),
            TagSkill {
                tag,
                skill,
                volume,
                solved,
                attempted_only,
                days_since,
                weak: false, // filled in once the level is known
            },
        );
    }
    // Tags attempted but never solved still deserve an entry (deep weakness).
    for (tag, (solved, attempted_only, days_since)) in &per_tag_meta {
        if *solved == 0 && !skills.contains_key(tag) {
            skills.insert(
                tag.clone(),
                TagSkill {
                    tag: tag.clone(),
                    skill: overall_level.unwrap_or(1000).saturating_sub(300),
                    volume: 0.0,
                    solved: 0,
                    attempted_only: *attempted_only,
                    days_since: *days_since,
                    weak: true,
                },
            );
        }
    }

    (skills, overall_level)
}

// ---------------------------------------------------------------------------
// freshness

/// Map each problem to its contest's start year. Contest ids are the numeric
/// prefix of CF problem ids ("1974B" → 1974). When the contests table doesn't
/// know a contest, approximate by linear interpolation over known contests —
/// CF ids grow roughly monotonically with time.
struct FreshnessIndex {
    year_by_contest: HashMap<String, i32>,
    id_year_fit: Option<(f64, f64)>, // (slope, intercept) year ≈ slope*id + intercept
    now_year: i32,
}

impl FreshnessIndex {
    fn build(contests: &[Contest], now: chrono::DateTime<Utc>) -> Self {
        let mut year_by_contest = HashMap::new();
        let mut points: Vec<(f64, f64)> = Vec::new();
        for c in contests {
            if c.start_time.timestamp() > 0 {
                year_by_contest.insert(c.id.clone(), c.start_time.year());
            }
            if c.platform == Platform::Codeforces
                && let Ok(id) = c.id.parse::<u32>()
            {
                let year = c.start_time.year();
                points.push((id as f64, year as f64));
            }
        }
        let id_year_fit = if points.len() >= 10 {
            let n = points.len() as f64;
            let sx: f64 = points.iter().map(|(x, _)| x).sum();
            let sy: f64 = points.iter().map(|(_, y)| y).sum();
            let sxx: f64 = points.iter().map(|(x, _)| x * x).sum();
            let sxy: f64 = points.iter().map(|(x, y)| x * y).sum();
            let denom = n * sxx - sx * sx;
            if denom.abs() > f64::EPSILON {
                let slope = (n * sxy - sx * sy) / denom;
                let intercept = (sy - slope * sx) / n;
                Some((slope, intercept))
            } else {
                None
            }
        } else {
            None
        };
        Self {
            year_by_contest,
            id_year_fit,
            now_year: now.year(),
        }
    }

    fn contest_of(problem_id: &str) -> Option<u32> {
        let digits: String = problem_id
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        digits.parse().ok()
    }

    fn year_of(&self, problem: &Problem) -> Option<i32> {
        if problem.platform == Platform::AtCoder {
            let contest_id = problem.id.split_once('_')?.0;
            return self.year_by_contest.get(contest_id).copied();
        }
        if problem.platform == Platform::Codeforces {
            let cid = Self::contest_of(&problem.id)?;
            if let Some(year) = self.year_by_contest.get(&cid.to_string()) {
                return Some(*year);
            }
            return self
                .id_year_fit
                .map(|(m, b)| (m * cid as f64 + b).round() as i32)
                .map(|year| year.clamp(2010, self.now_year));
        }
        None
    }

    /// 0..1, 1.0 = this year, decaying with a ~3 year half-life.
    fn freshness(&self, year: Option<i32>) -> f64 {
        match year {
            Some(y) => {
                let age = (self.now_year - y).max(0) as f64;
                0.5_f64.powf(age / 3.0)
            }
            None => 0.25, // unknown age: assume oldish
        }
    }
}

// ---------------------------------------------------------------------------
// scoring

struct ModeWeights {
    zone: f64,
    learn: f64,
    fresh: f64,
    quality: f64,
    refresh: f64,
    novelty: f64,
    upsolve: f64,
    /// Weight of Singapore NOI / IOI syllabus topic relevance.
    noi: f64,
    /// Preferred gap above the anchor skill, and its tolerance.
    gap_center: f64,
    gap_sigma: f64,
}

// Compare the two ratings on the CF scale; a 300+ point gap is substantial.
const ATCODER_CF_DISCREPANCY_THRESHOLD: u32 = 300;

fn atcoder_to_codeforces(rating: u32) -> Option<u32> {
    (rating >= 400).then(|| (0.78 * rating as f64 + 750.0).round() as u32)
}

fn codeforces_to_atcoder(rating: u32) -> Option<u32> {
    (rating >= 1000).then(|| (1.28 * (rating as f64 - 750.0)).round() as u32)
}

fn atcoder_target_level(atcoder_rating: Option<u32>, codeforces_rating: u32) -> u32 {
    let Some(atcoder_rating) = atcoder_rating else {
        return codeforces_to_atcoder(codeforces_rating).unwrap_or(codeforces_rating);
    };
    let Some(atcoder_as_codeforces) = atcoder_to_codeforces(atcoder_rating) else {
        return atcoder_rating;
    };
    let Some(codeforces_as_atcoder) = codeforces_to_atcoder(codeforces_rating) else {
        return atcoder_rating;
    };
    if codeforces_rating > atcoder_as_codeforces
        && codeforces_rating - atcoder_as_codeforces >= ATCODER_CF_DISCREPANCY_THRESHOLD
    {
        codeforces_as_atcoder
    } else {
        atcoder_rating
    }
}

fn weights_for(mode: Mode) -> ModeWeights {
    match mode {
        Mode::Auto => ModeWeights {
            zone: 3.0,
            learn: 2.2,
            fresh: 1.6,
            quality: 0.8,
            refresh: 0.4,
            novelty: 0.6,
            upsolve: 0.3,
            noi: 2.2,
            gap_center: 200.0,
            gap_sigma: 150.0,
        },
        Mode::Weakness => ModeWeights {
            zone: 2.4,
            learn: 3.6,
            fresh: 1.1,
            quality: 0.6,
            refresh: 0.3,
            novelty: 0.4,
            upsolve: 0.3,
            noi: 1.8,
            gap_center: 100.0,
            gap_sigma: 130.0,
        },
        Mode::Push => ModeWeights {
            zone: 3.6,
            learn: 0.4,
            fresh: 1.5,
            quality: 0.9,
            refresh: 0.0,
            novelty: 0.0,
            upsolve: 0.0,
            noi: 1.4,
            gap_center: 350.0,
            gap_sigma: 140.0,
        },
        Mode::Refresh => ModeWeights {
            zone: 2.4,
            learn: 0.4,
            fresh: 1.0,
            quality: 0.6,
            refresh: 3.4,
            novelty: 0.0,
            upsolve: 0.2,
            noi: 1.4,
            gap_center: 0.0,
            gap_sigma: 130.0,
        },
        Mode::Upsolve => ModeWeights {
            zone: 1.2,
            learn: 0.8,
            fresh: 0.4,
            quality: 0.3,
            refresh: 0.0,
            novelty: 0.0,
            upsolve: 4.0,
            noi: 1.0,
            gap_center: 100.0,
            gap_sigma: 250.0,
        },
        Mode::Explore => ModeWeights {
            zone: 2.2,
            learn: 0.4,
            fresh: 1.2,
            quality: 1.4,
            refresh: 0.0,
            novelty: 3.6,
            upsolve: 0.0,
            noi: 2.4,
            gap_center: -50.0,
            gap_sigma: 140.0,
        },
        Mode::Plan => ModeWeights {
            zone: 0.0,
            learn: 0.0,
            fresh: 0.0,
            quality: 0.0,
            refresh: 0.0,
            novelty: 0.0,
            upsolve: 0.0,
            noi: 0.0,
            gap_center: 0.0,
            gap_sigma: 1.0,
        },
    }
}

fn tag_filters_match(
    canonical_tags: &[String],
    wanted: &[String],
    excluded: &[String],
    tag_match: TagMatch,
) -> bool {
    let included = match tag_match {
        TagMatch::And => wanted.iter().all(|wanted| canonical_tags.contains(wanted)),
        TagMatch::Or => {
            wanted.is_empty() || wanted.iter().any(|wanted| canonical_tags.contains(wanted))
        }
    };
    included
        && !excluded
            .iter()
            .any(|excluded| canonical_tags.contains(excluded))
}

/// Precomputed, query-independent data for the practice engine.
///
/// Mode/filter changes reuse these cached canonical tags, skill model, solved
/// sets, freshness index, and the last target plan (keyed by goal + NOI
/// weighting). Rebuild this whenever problem/submission/contest data changes.
pub struct PracticeIndex {
    now: chrono::DateTime<Utc>,
    history: HashMap<String, ProblemHistory>,
    skills: HashMap<String, TagSkill>,
    level: u32,
    official_rating: Option<u32>,
    solved: HashSet<String>,
    attempted: HashSet<String>,
    has_history: bool,
    problem_keys: Vec<String>,
    problem_tags: Vec<Vec<String>>,
    problem_noi: Vec<f64>,
    problem_years: Vec<Option<i32>>,
    problem_freshness: Vec<f64>,
    fresh_idx: FreshnessIndex,
    plan_cache: RefCell<Option<(u32, bool, target::TargetPlan)>>,
    report_cache: RefCell<HashMap<PracticeQuery, PracticeReport>>,
}

impl PracticeIndex {
    pub fn build(
        problems: &[Problem],
        submissions: &[Submission],
        contests: &[Contest],
        official_rating: Option<u32>,
    ) -> Self {
        let now = Utc::now();
        let history = digest_history(submissions);
        let (mut skills, computed_level) = compute_skills(&history, now);

        // Level: solve-derived estimate, floored by the official rating
        // (contest performance is real evidence even when practice history is
        // thin).
        let level = match (computed_level, official_rating) {
            (Some(c), Some(o)) => c.max(o),
            (Some(c), None) => c,
            (None, Some(o)) => o,
            (None, None) => 1200,
        };
        for s in skills.values_mut() {
            s.weak =
                s.solved == 0 || s.skill + 150 < level || (s.volume < 1.0 && s.attempted_only > 0);
        }

        // Solved / attempted sets (CSES progress arrives via Problem.status).
        let mut solved: HashSet<String> = problems
            .iter()
            .filter(|p| p.status == SolveStatus::Solved)
            .map(problem_key)
            .collect();
        let mut attempted: HashSet<String> = problems
            .iter()
            .filter(|p| p.status == SolveStatus::Attempted)
            .map(problem_key)
            .collect();
        for (key, h) in &history {
            if h.first_ac.is_some() {
                solved.insert(key.clone());
            } else {
                attempted.insert(key.clone());
            }
        }
        let has_history = !history.is_empty() || !solved.is_empty();
        let problem_keys = problems.iter().map(problem_key).collect();
        let problem_tags: Vec<Vec<String>> = problems
            .iter()
            .map(|p| noi::canonical_tags(&p.tags))
            .collect();
        let problem_noi = problem_tags
            .iter()
            .map(|tags| noi::relevance_canonical(tags))
            .collect();
        let fresh_idx = FreshnessIndex::build(contests, now);
        let problem_years: Vec<Option<i32>> =
            problems.iter().map(|p| fresh_idx.year_of(p)).collect();
        let problem_freshness = problem_years
            .iter()
            .map(|year| fresh_idx.freshness(*year))
            .collect();

        Self {
            now,
            history,
            skills,
            level,
            official_rating,
            solved,
            attempted,
            has_history,
            problem_keys,
            problem_tags,
            problem_noi,
            problem_years,
            problem_freshness,
            fresh_idx,
            plan_cache: RefCell::new(None),
            report_cache: RefCell::new(HashMap::new()),
        }
    }

    fn plan_for(
        &self,
        goal: u32,
        noi_weighted: bool,
        submissions: &[Submission],
        problems: &[Problem],
    ) -> target::TargetPlan {
        let cached = {
            let guard = self.plan_cache.borrow();
            guard.as_ref().and_then(|(cached_goal, cached_noi, plan)| {
                (*cached_goal == goal && *cached_noi == noi_weighted).then(|| plan.clone())
            })
        };
        if let Some(plan) = cached {
            return plan;
        }
        let plan = target::analyze_target_weighted(
            submissions,
            problems,
            self.official_rating,
            goal,
            noi_weighted,
        );
        *self.plan_cache.borrow_mut() = Some((goal, noi_weighted, plan.clone()));
        plan
    }

    /// Build the full practice report for a query from cached data.
    pub fn report(
        &self,
        problems: &[Problem],
        submissions: &[Submission],
        query: &PracticeQuery,
    ) -> PracticeReport {
        if let Some(report) = self.report_cache.borrow().get(query) {
            return report.clone();
        }
        debug_assert_eq!(problems.len(), self.problem_keys.len());
        debug_assert_eq!(problems.len(), self.problem_tags.len());
        debug_assert_eq!(problems.len(), self.problem_noi.len());
        let now = self.now;
        let level = self.level;
        let skills = &self.skills;
        let goal = query
            .goal
            .unwrap_or_else(|| target::next_milestone_above(self.official_rating.unwrap_or(level)));

        let wanted_tags = noi::canonical_tags(&query.tags);
        let excluded_tags = noi::canonical_tags(&query.exclude_tags);
        let passes = |tags: &[String]| -> bool {
            tag_filters_match(tags, &wanted_tags, &excluded_tags, query.tag_match)
        };

        // Goal readiness and Plan reuse one curriculum analysis. Plan mode
        // always needs it; other modes only need readiness when history exists.
        let plan_analysis = if self.has_history || query.mode == Mode::Plan {
            Some(self.plan_for(goal, query.noi_weighted, submissions, problems))
        } else {
            None
        };
        let readiness_pct = if self.has_history {
            plan_analysis.as_ref().map(|plan| plan.readiness_pct)
        } else {
            None
        };

        let summary = |mode: Mode, skills: &HashMap<String, TagSkill>| -> PracticeSummary {
            let mut curriculum: Vec<&TagSkill> = skills
                .values()
                .filter(|s| target::topic_essential_canonical(&s.tag).is_some())
                .collect();
            curriculum.sort_by(|a, b| a.skill.cmp(&b.skill));
            let weak_tags = curriculum
                .iter()
                .filter(|s| s.weak)
                .take(6)
                .map(|s| (*s).clone())
                .collect();
            let strong_tags = curriculum
                .iter()
                .rev()
                .filter(|s| !s.weak && s.volume >= 1.5)
                .take(3)
                .map(|s| (*s).clone())
                .collect();
            PracticeSummary {
                level,
                official_rating: self.official_rating,
                goal,
                goal_rank: target::rank_name(goal),
                readiness_pct,
                total_solved: self.solved.len(),
                mode,
                mode_note: mode.describe(),
                weak_tags,
                strong_tags,
            }
        };

        // Plan mode delegates to the curriculum planner and keeps its ordering.
        if query.mode == Mode::Plan {
            let plan = plan_analysis
                .unwrap_or_else(|| self.plan_for(goal, query.noi_weighted, submissions, problems));
            let total = plan.steps.len().max(1) as f64;
            let fresh_idx = &self.fresh_idx;
            let recs = plan
                .steps
                .into_iter()
                .filter(|step| {
                    query
                        .platform
                        .is_none_or(|platform| step.problem.platform == platform)
                })
                .filter(|step| passes(&noi::canonical_tags(&step.problem.tags)))
                .take(query.count)
                .enumerate()
                .map(|(i, step)| {
                    let year = fresh_idx.year_of(&step.problem);
                    PracticeRec {
                        problem: step.problem,
                        score: (total - i as f64) / total,
                        reasons: vec![format!(
                            "{} rung {} · {}",
                            step.stage, step.band, step.reason
                        )],
                        year,
                    }
                })
                .collect();
            let report = PracticeReport {
                summary: summary(Mode::Plan, skills),
                recs,
            };
            self.cache_report(query, &report);
            return report;
        }

        let w = weights_for(query.mode);
        let atcoder_level = atcoder_target_level(query.atcoder_rating, level);
        let difficulty_offset = match query.mode {
            Mode::Auto | Mode::Weakness | Mode::Push | Mode::Explore => query
                .difficulty_offset
                .min(crate::data::config::MAX_PRACTICE_DIFFICULTY_OFFSET),
            Mode::Refresh | Mode::Upsolve | Mode::Plan => 0,
        };

        // Anchor skill for a problem: the weakest curriculum tag it carries —
        // the learning opportunity — or the overall level for tag-less/unknown
        // tags.
        let anchor_for = |tags: &[String], fallback_level: u32| -> (u32, Option<String>) {
            let mut best: Option<(u32, String)> = None;
            for t in tags {
                if target::topic_essential_canonical(t).is_none() {
                    continue;
                }
                let s = skills
                    .get(t)
                    .map(|s| s.skill)
                    .unwrap_or_else(|| level.saturating_sub(150));
                if best.as_ref().map(|(b, _)| s < *b).unwrap_or(true) {
                    best = Some((s, t.clone()));
                }
            }
            match best {
                Some((s, t)) => (s, Some(t)),
                None => (fallback_level, None),
            }
        };

        let mut scored: Vec<(f64, usize, String, Option<i32>, Vec<String>)> = Vec::new();
        for (idx, p) in problems.iter().enumerate() {
            if query
                .platform
                .is_some_and(|platform| p.platform != platform)
            {
                continue;
            }
            let key = &self.problem_keys[idx];
            if self.solved.contains(key) {
                continue;
            }
            let Some(rating) = p.rating else { continue };
            let candidate_level = if p.platform == Platform::AtCoder {
                atcoder_level
            } else {
                level
            };
            let was_attempted = self.attempted.contains(key);
            if query.mode == Mode::Upsolve && !was_attempted {
                continue;
            }

            let tags = &self.problem_tags[idx];
            if !passes(tags) {
                continue;
            }
            if let Some(min) = query.min_rating {
                if rating < min {
                    continue;
                }
            }
            if let Some(max) = query.max_rating {
                if rating > max {
                    continue;
                }
            }
            let year = self.problem_years[idx];
            if let Some(min_year) = query.min_year {
                if year.map(|y| y < min_year).unwrap_or(true) {
                    continue;
                }
            }
            // Guardrails when the user didn't pin a range: not far below level,
            // not hopelessly above it.
            if query.min_rating.is_none() {
                let floor = match query.mode {
                    Mode::Refresh => candidate_level.saturating_sub(250),
                    Mode::Upsolve => 0,
                    Mode::Explore => candidate_level.saturating_sub(400),
                    _ => candidate_level.saturating_sub(200),
                };
                if rating < floor {
                    continue;
                }
            }
            if query.max_rating.is_none()
                && rating
                    > candidate_level
                        .saturating_add(700)
                        .saturating_add(difficulty_offset)
            {
                continue;
            }

            let (anchor, anchor_tag) = anchor_for(tags, candidate_level);
            let gap = rating as f64 - anchor as f64;
            let zone = (-((gap - w.gap_center - difficulty_offset as f64).powi(2))
                / (2.0 * w.gap_sigma.powi(2)))
            .exp();

            // Learning value: the weakest curriculum tag this problem exercises.
            let mut learn = 0.0_f64;
            let mut learn_tag: Option<&TagSkill> = None;
            let mut novelty = 0.0_f64;
            let mut novelty_tag: Option<&str> = None;
            let mut refresh = 0.0_f64;
            let mut refresh_tag: Option<&TagSkill> = None;
            for t in tags {
                let Some(essential) = target::topic_essential_canonical(t) else {
                    continue;
                };
                match skills.get(t) {
                    Some(s) => {
                        let lag = ((level as f64 - s.skill as f64) / 300.0).clamp(0.0, 1.0);
                        let thin = (1.0 - s.volume / 4.0).clamp(0.0, 1.0);
                        let val = if s.solved == 0 {
                            1.0
                        } else {
                            lag * 0.65 + thin * 0.35
                        };
                        if val > learn {
                            learn = val;
                            learn_tag = Some(s);
                        }
                        if s.solved > 0 && s.volume >= 1.0 {
                            let days = s.days_since.unwrap_or(0) as f64;
                            let rusty = (days / 120.0).clamp(0.0, 1.0);
                            if rusty > refresh {
                                refresh = rusty;
                                refresh_tag = Some(s);
                            }
                        }
                    }
                    None => {
                        // Never touched this topic at all.
                        if essential <= goal + 200 {
                            if 1.0 > novelty {
                                novelty = 1.0;
                                novelty_tag = Some(t.as_str());
                            }
                            if 0.9 > learn {
                                learn = 0.9;
                            }
                        }
                    }
                }
            }

            let fresh = self.problem_freshness[idx];
            let quality = {
                let sc = p.solved_count.unwrap_or(0) as f64;
                let q = ((sc + 1.0).ln() / (50_000.0_f64).ln()).clamp(0.0, 1.0);
                if sc < 200.0 { q * 0.6 } else { q }
            };
            let upsolve = if was_attempted {
                let days = self
                    .history
                    .get(key)
                    .map(|h| (now - h.last_touch).num_days())
                    .unwrap_or(365) as f64;
                (0.5_f64).powf(days / 180.0).max(0.15)
            } else {
                0.0
            };
            // Push wants strong tags, not weak ones.
            let push_affinity = if query.mode == Mode::Push {
                tags.iter()
                    .filter_map(|t| skills.get(t))
                    .map(|s| {
                        (s.volume / 4.0).clamp(0.0, 1.0)
                            * ((s.skill as f64 / level.max(1) as f64).min(1.2))
                    })
                    .fold(0.0, f64::max)
            } else {
                0.0
            };

            let noi_relevance = if query.noi_weighted {
                self.problem_noi[idx]
            } else {
                0.0
            };
            let mut score = w.zone * zone
                + w.learn * learn
                + w.fresh * fresh
                + w.quality * quality
                + w.refresh * refresh
                + w.novelty * novelty
                + w.upsolve * upsolve
                + w.noi * noi_relevance
                + push_affinity * 1.4;
            if !self.has_history {
                // Cold start: quality- and mid-band-led.
                score += (1.0 - ((rating as f64 - 1200.0).abs() / 400.0)).max(0.0);
            }

            // Reasons — the "why this teaches you something" strings.
            let mut reasons: Vec<String> = Vec::new();
            if query.mode == Mode::Upsolve && was_attempted {
                if let Some(h) = self.history.get(key) {
                    let days = (now - h.last_touch).num_days();
                    reasons.push(format!(
                        "unfinished: {} attempt{} — last try {}d ago",
                        h.total_attempts,
                        if h.total_attempts == 1 { "" } else { "s" },
                        days
                    ));
                }
            }
            if let Some(nt) = novelty_tag {
                reasons.push(format!("new core topic for you: {nt}"));
            } else if let Some(s) = learn_tag {
                if learn > 0.35 {
                    reasons.push(format!(
                        "weak topic {}: your skill ≈{} vs level {}",
                        s.tag, s.skill, level
                    ));
                }
            }
            if query.mode == Mode::Refresh {
                if let Some(s) = refresh_tag {
                    reasons.push(format!(
                        "rusty: no {} activity in {}d",
                        s.tag,
                        s.days_since.unwrap_or(0)
                    ));
                }
            }
            match anchor_tag {
                Some(t) if gap.abs() >= 50.0 => reasons.push(format!(
                    "{} at {} ({}{}) vs your {} ≈{}",
                    if gap > 0.0 { "stretch" } else { "consolidate" },
                    rating,
                    if gap > 0.0 { "+" } else { "" },
                    gap as i64,
                    t,
                    anchor
                )),
                _ => reasons.push(format!(
                    "in your zone at {rating} (level ≈{candidate_level})"
                )),
            }
            if let Some(y) = year {
                if y >= self.fresh_idx.now_year - 2 {
                    reasons.push(format!("{y} contest"));
                }
            }
            if was_attempted && query.mode != Mode::Upsolve {
                reasons.push("you've started this one".into());
            }
            reasons.truncate(3);

            let primary = tags.first().cloned().unwrap_or_else(|| "misc".into());
            scored.push((score, idx, primary, year, reasons));
        }

        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        // Diversify: cap repeats of the same leading tag and the same rating bucket.
        let count = query.count.max(1);
        let tag_cap = (count / 4).max(2);
        let rating_cap = (count / 4).max(2);
        let mut tag_seen: HashMap<String, usize> = HashMap::new();
        let mut band_seen: HashMap<u32, usize> = HashMap::new();
        let mut picked: Vec<PracticeRec> = Vec::new();
        let mut skipped = Vec::new();
        for (score, idx, primary, year, reasons) in scored {
            if picked.len() >= count {
                break;
            }
            let band = problems[idx].rating.unwrap_or(0) / 100;
            let t = tag_seen.get(&primary).copied().unwrap_or(0);
            let b = band_seen.get(&band).copied().unwrap_or(0);
            if t >= tag_cap || b >= rating_cap {
                skipped.push((score, idx, primary, year, reasons));
                continue;
            }
            *tag_seen.entry(primary).or_insert(0) += 1;
            *band_seen.entry(band).or_insert(0) += 1;
            picked.push(PracticeRec {
                problem: problems[idx].clone(),
                score,
                reasons,
                year,
            });
        }
        for (score, idx, _, year, reasons) in skipped {
            if picked.len() >= count {
                break;
            }
            picked.push(PracticeRec {
                problem: problems[idx].clone(),
                score,
                reasons,
                year,
            });
        }

        let report = PracticeReport {
            summary: summary(query.mode, skills),
            recs: picked,
        };
        self.cache_report(query, &report);
        report
    }

    fn cache_report(&self, query: &PracticeQuery, report: &PracticeReport) {
        const MAX_CACHED_REPORTS: usize = 16;
        let mut cache = self.report_cache.borrow_mut();
        if cache.len() >= MAX_CACHED_REPORTS && !cache.contains_key(query) {
            if let Some(oldest) = cache.keys().next().cloned() {
                cache.remove(&oldest);
            }
        }
        cache.insert(query.clone(), report.clone());
    }
}

/// Build the full practice report for a query.
pub fn build_report(
    problems: &[Problem],
    submissions: &[Submission],
    contests: &[Contest],
    official_rating: Option<u32>,
    query: &PracticeQuery,
) -> PracticeReport {
    let index = PracticeIndex::build(problems, submissions, contests, official_rating);
    index.report(problems, submissions, query)
}

fn problem_key(p: &Problem) -> String {
    format!("{:?}:{}", p.platform, p.id)
}

fn submission_key(s: &Submission) -> String {
    format!("{:?}:{}", s.platform, s.problem_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn prob(id: &str, rating: u32, tags: &[&str], solved_count: u64) -> Problem {
        Problem {
            platform: Platform::Codeforces,
            id: id.into(),
            name: id.into(),
            url: format!("https://codeforces.com/problemset/problem/{id}"),
            rating: Some(rating),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            category: None,
            solved_count: Some(solved_count),
            status: SolveStatus::Unsolved,
        }
    }

    fn sub(pid: &str, verdict: Verdict, rating: u32, tags: &[&str], days_ago: i64) -> Submission {
        Submission {
            platform: Platform::Codeforces,
            id: format!("s-{pid}-{verdict:?}-{days_ago}"),
            problem_id: pid.into(),
            problem_name: pid.into(),
            verdict,
            language: "cpp".into(),
            time_ms: None,
            memory_kb: None,
            submitted_at: Utc::now() - Duration::days(days_ago),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            rating: Some(rating),
        }
    }

    fn contest(id: u32, years_ago: i64) -> Contest {
        Contest {
            platform: Platform::Codeforces,
            id: id.to_string(),
            name: format!("Round {id}"),
            url: String::new(),
            start_time: Utc::now() - Duration::days(365 * years_ago),
            duration_seconds: 7200,
            phase: ContestPhase::Finished,
        }
    }

    #[test]
    fn cached_index_matches_fresh_reports_across_modes_and_noi_toggle() {
        let subs = vec![
            sub("10A", Verdict::Accepted, 1300, &["math"], 10),
            sub("11A", Verdict::Accepted, 1200, &["greedy"], 20),
            sub("12B", Verdict::WrongAnswer, 1400, &["dp"], 5),
            sub("12B", Verdict::Accepted, 1400, &["dp"], 4),
            sub("13C", Verdict::WrongAnswer, 1600, &["graphs"], 2),
        ];
        let problems = vec![
            prob("100A", 1300, &["math"], 5000),
            prob("101B", 1500, &["dp"], 4000),
            prob("102C", 1600, &["graphs"], 3000),
            prob("103D", 1700, &["geometry"], 2000),
        ];
        let contests = vec![contest(100, 1), contest(101, 0), contest(102, 0)];
        let index = PracticeIndex::build(&problems, &subs, &contests, Some(1400));

        for mode in Mode::ALL {
            for noi_weighted in [true, false] {
                let query = PracticeQuery {
                    mode,
                    count: 4,
                    goal: Some(1700),
                    noi_weighted,
                    ..Default::default()
                };
                let cached = index.report(&problems, &subs, &query);
                let fresh = build_report(&problems, &subs, &contests, Some(1400), &query);
                let cached_ids: Vec<_> = cached.recs.iter().map(|r| &r.problem.id).collect();
                let fresh_ids: Vec<_> = fresh.recs.iter().map(|r| &r.problem.id).collect();
                assert_eq!(cached_ids, fresh_ids, "mode={mode:?} noi={noi_weighted}");
                let cached_reasons: Vec<_> = cached.recs.iter().map(|r| &r.reasons).collect();
                let fresh_reasons: Vec<_> = fresh.recs.iter().map(|r| &r.reasons).collect();
                assert_eq!(cached_reasons, fresh_reasons);
                assert_eq!(cached.summary.readiness_pct, fresh.summary.readiness_pct);
                assert_eq!(cached.summary.goal, fresh.summary.goal);
                assert_eq!(cached.summary.total_solved, fresh.summary.total_solved);
            }
        }
    }

    #[test]
    fn identical_practice_queries_reuse_the_cached_report() {
        let problems = vec![prob("100A", 1300, &["dp"], 5000)];
        let index = PracticeIndex::build(&problems, &[], &[], Some(1200));
        let query = PracticeQuery::default();

        let first = index.report(&problems, &[], &query);
        let cached_count = index.report_cache.borrow().len();
        let second = index.report(&problems, &[], &query);

        assert_eq!(cached_count, 1);
        assert_eq!(index.report_cache.borrow().len(), cached_count);
        assert_eq!(first.recs[0].problem.id, second.recs[0].problem.id);
        assert_eq!(first.recs[0].reasons, second.recs[0].reasons);
    }

    #[test]
    fn platform_filter_limits_recommendations_to_the_selected_platform() {
        let mut cses = prob("1", 1300, &["dp"], 5000);
        cses.platform = Platform::Cses;
        let mut atcoder = prob("abc_a", 1300, &["dp"], 5000);
        atcoder.platform = Platform::AtCoder;
        let problems = vec![prob("100A", 1300, &["dp"], 5000), cses, atcoder];

        for platform in [Platform::Codeforces, Platform::Cses, Platform::AtCoder] {
            let query = PracticeQuery {
                platform: Some(platform),
                atcoder_rating: (platform == Platform::AtCoder).then_some(1200),
                count: 10,
                ..Default::default()
            };
            let report = build_report(&problems, &[], &[], Some(1200), &query);

            assert!(!report.recs.is_empty());
            assert!(
                report
                    .recs
                    .iter()
                    .all(|rec| rec.problem.platform == platform),
                "platform filter returned a recommendation from another platform"
            );
        }
    }

    #[test]
    fn parse_query_roundtrip() {
        let q = parse_query(
            "mode=weakness&tags=dp,binary%20search&min=1200&max=1800&year=2023&count=15&goal=1600",
        );
        assert_eq!(q.mode, Mode::Weakness);
        assert_eq!(q.tags, vec!["dp".to_string(), "binary search".to_string()]);
        assert_eq!(q.min_rating, Some(1200));
        assert_eq!(q.max_rating, Some(1800));
        assert_eq!(q.min_year, Some(2023));
        assert_eq!(q.count, 15);
        assert_eq!(q.goal, Some(1600));
        assert_eq!(q.difficulty_offset, 0);
        let plus = parse_query("tags=two+pointers");
        assert_eq!(plus.tags, vec!["two pointers".to_string()]);
    }

    #[test]
    fn challenge_offset_moves_learning_recommendations_harder() {
        let problems = vec![
            prob("100A", 1200, &[], 5000),
            prob("101A", 1400, &[], 5000),
            prob("102A", 1600, &[], 5000),
            prob("103A", 1800, &[], 5000),
        ];
        let base = PracticeQuery {
            mode: Mode::Auto,
            count: 4,
            ..Default::default()
        };
        let harder = PracticeQuery {
            difficulty_offset: 200,
            ..base.clone()
        };

        let regular = build_report(&problems, &[], &[], Some(1200), &base);
        let challenging = build_report(&problems, &[], &[], Some(1200), &harder);

        assert_eq!(regular.recs[0].problem.rating, Some(1400));
        assert_eq!(challenging.recs[0].problem.rating, Some(1600));
    }

    #[test]
    fn challenge_offset_does_not_change_refresh_recommendations() {
        let problems = vec![
            prob("100A", 1200, &[], 5000),
            prob("101A", 1400, &[], 5000),
            prob("102A", 1600, &[], 5000),
        ];
        let base = PracticeQuery {
            mode: Mode::Refresh,
            count: 3,
            ..Default::default()
        };
        let harder = PracticeQuery {
            difficulty_offset: 500,
            ..base.clone()
        };

        let regular = build_report(&problems, &[], &[], Some(1200), &base);
        let challenging = build_report(&problems, &[], &[], Some(1200), &harder);

        let regular_ids: Vec<_> = regular.recs.iter().map(|rec| &rec.problem.id).collect();
        let challenging_ids: Vec<_> = challenging.recs.iter().map(|rec| &rec.problem.id).collect();
        assert_eq!(regular_ids, challenging_ids);
    }

    #[test]
    fn weakness_mode_prefers_lagging_tag() {
        // Strong at math (1500s), weak at dp (only an old 900 with many WAs).
        let mut subs = vec![
            sub("10A", Verdict::Accepted, 1500, &["math"], 10),
            sub("11A", Verdict::Accepted, 1500, &["math"], 12),
            sub("12A", Verdict::Accepted, 1450, &["math"], 15),
            sub("13A", Verdict::WrongAnswer, 900, &["dp"], 200),
            sub("13A", Verdict::WrongAnswer, 900, &["dp"], 199),
        ];
        subs.push(sub("13A", Verdict::Accepted, 900, &["dp"], 198));
        let problems = vec![
            prob("100A", 1500, &["math"], 8000),
            prob("101B", 1500, &["dp"], 8000),
        ];
        let q = PracticeQuery {
            mode: Mode::Weakness,
            count: 2,
            ..Default::default()
        };
        let report = build_report(&problems, &subs, &[], Some(1400), &q);
        assert_eq!(report.recs.len(), 2);
        assert_eq!(
            report.recs[0].problem.id, "101B",
            "dp problem should lead: {:?}",
            report.recs[0].reasons
        );
        assert!(report.summary.weak_tags.iter().any(|t| t.tag == "dp"));
    }

    #[test]
    fn freshness_prefers_recent_contest() {
        let subs = vec![
            sub("500A", Verdict::Accepted, 1200, &["greedy"], 20),
            sub("501A", Verdict::Accepted, 1250, &["greedy"], 25),
        ];
        // Same rating/tags/popularity; one from an old contest, one recent.
        let problems = vec![
            prob("100A", 1400, &["greedy"], 5000),  // contest 100 = old
            prob("2000A", 1400, &["greedy"], 5000), // contest 2000 = recent
        ];
        let contests = vec![contest(100, 12), contest(2000, 0)];
        let q = PracticeQuery {
            mode: Mode::Auto,
            count: 2,
            ..Default::default()
        };
        let report = build_report(&problems, &subs, &contests, Some(1200), &q);
        assert_eq!(
            report.recs[0].problem.id, "2000A",
            "recent contest should lead"
        );
        assert_eq!(report.recs[0].year, Some(Utc::now().year()));
    }

    #[test]
    fn atcoder_contest_years_are_used_by_the_freshness_filter() {
        let year = Utc::now().year();
        let problem = Problem {
            platform: Platform::AtCoder,
            id: "abc999_a".into(),
            name: "AtCoder problem".into(),
            url: "https://atcoder.jp/contests/abc999/tasks/abc999_a".into(),
            rating: Some(1300),
            tags: vec!["abc".into()],
            category: Some("abc".into()),
            solved_count: Some(500),
            status: SolveStatus::Unsolved,
        };
        let contest = Contest {
            platform: Platform::AtCoder,
            id: "abc999".into(),
            name: "AtCoder Beginner Contest 999".into(),
            url: "https://atcoder.jp/contests/abc999".into(),
            start_time: Utc::now(),
            duration_seconds: 7200,
            phase: ContestPhase::Finished,
        };
        let query = PracticeQuery {
            min_year: Some(year),
            atcoder_rating: Some(1200),
            count: 10,
            ..Default::default()
        };
        let report = build_report(&[problem], &[], &[contest], Some(1200), &query);

        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].year, Some(year));
    }

    #[test]
    fn min_year_filter_drops_old_problems() {
        let problems = vec![
            prob("100A", 1300, &["math"], 5000),
            prob("2000A", 1300, &["math"], 5000),
        ];
        let contests = vec![contest(100, 12), contest(2000, 0)];
        let q = PracticeQuery {
            min_year: Some(Utc::now().year() - 1),
            count: 10,
            ..Default::default()
        };
        let report = build_report(&problems, &[], &contests, Some(1200), &q);
        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].problem.id, "2000A");
    }

    #[test]
    fn upsolve_mode_returns_only_attempted() {
        let subs = vec![
            sub("42A", Verdict::WrongAnswer, 1300, &["dp"], 30),
            sub("50B", Verdict::Accepted, 1200, &["math"], 10),
        ];
        let problems = vec![
            prob("42A", 1300, &["dp"], 3000),
            prob("60C", 1300, &["dp"], 3000),
        ];
        let q = PracticeQuery {
            mode: Mode::Upsolve,
            count: 5,
            ..Default::default()
        };
        let report = build_report(&problems, &subs, &[], Some(1200), &q);
        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].problem.id, "42A");
        assert!(report.recs[0].reasons[0].contains("unfinished"));
    }

    #[test]
    fn explore_mode_surfaces_untouched_core_topics() {
        let subs = vec![
            sub("1A", Verdict::Accepted, 1400, &["math"], 5),
            sub("2A", Verdict::Accepted, 1400, &["math"], 6),
            sub("3A", Verdict::Accepted, 1450, &["greedy"], 7),
        ];
        let problems = vec![
            prob("10A", 1300, &["math"], 9000),
            prob("11B", 1300, &["graphs"], 9000), // never touched
        ];
        let q = PracticeQuery {
            mode: Mode::Explore,
            count: 2,
            ..Default::default()
        };
        let report = build_report(&problems, &subs, &[], Some(1400), &q);
        assert_eq!(report.recs[0].problem.id, "11B");
        assert!(
            report.recs[0]
                .reasons
                .iter()
                .any(|r| r.contains("new core topic"))
        );
    }

    #[test]
    fn tag_filter_restricts_results() {
        let problems = vec![
            prob("1A", 1300, &["dp"], 5000),
            prob("2B", 1300, &["geometry"], 5000),
        ];
        let q = PracticeQuery {
            tags: vec!["dp".into()],
            count: 10,
            ..Default::default()
        };
        let report = build_report(&problems, &[], &[], Some(1200), &q);
        assert!(
            report
                .recs
                .iter()
                .all(|r| r.problem.tags.iter().any(|t| t == "dp"))
        );
        assert_eq!(report.recs.len(), 1);
    }

    #[test]
    fn tag_filters_support_and_matching_and_exclusions() {
        let problems = vec![
            prob("1A", 1300, &["dp", "geometry"], 5000),
            prob("2B", 1300, &["dp"], 5000),
            prob("3C", 1300, &["dp", "geometry", "math"], 5000),
        ];
        let query = PracticeQuery {
            tags: vec!["dp".into(), "geometry".into()],
            exclude_tags: vec!["math".into()],
            tag_match: TagMatch::And,
            count: 10,
            ..Default::default()
        };
        let report = build_report(&problems, &[], &[], Some(1200), &query);
        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].problem.id, "1A");
    }

    #[test]
    fn atcoder_tasks_use_the_independent_atcoder_rating_for_practice() {
        let mut problem = prob("abc999_a", 2700, &["abc"], 1000);
        problem.platform = Platform::AtCoder;
        let query = PracticeQuery {
            atcoder_rating: Some(2700),
            count: 10,
            ..Default::default()
        };
        let report = build_report(&[problem], &[], &[], Some(1200), &query);

        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].problem.platform, Platform::AtCoder);
    }

    #[test]
    fn atcoder_target_uses_native_rating_or_higher_converted_codeforces_rating() {
        assert_eq!(atcoder_target_level(Some(1500), 1900), 1500);
        assert_eq!(atcoder_target_level(Some(1500), 2200), 1500);
        assert_eq!(atcoder_target_level(Some(1500), 2300), 1984);
        assert_eq!(atcoder_target_level(Some(2000), 1200), 2000);
        assert_eq!(atcoder_target_level(None, 1500), 960);
        assert_eq!(atcoder_target_level(None, 2200), 1856);
        assert_eq!(atcoder_target_level(None, 900), 900);
    }

    #[test]
    fn atcoder_recommendations_use_the_converted_higher_codeforces_level() {
        let mut problems = vec![
            prob("abc_a", 1400, &["dp"], 5000),
            prob("abc_b", 1800, &["dp"], 5000),
            prob("abc_c", 2000, &["dp"], 5000),
        ];
        for problem in &mut problems {
            problem.platform = Platform::AtCoder;
        }
        let query = PracticeQuery {
            atcoder_rating: Some(1000),
            count: 10,
            ..Default::default()
        };
        let report = build_report(&problems, &[], &[], Some(2200), &query);
        let ratings: Vec<_> = report
            .recs
            .iter()
            .filter_map(|rec| rec.problem.rating)
            .collect();

        assert!(ratings.contains(&1800), "recommended ratings: {ratings:?}");
        assert!(!ratings.contains(&1400), "recommended ratings: {ratings:?}");
    }

    #[test]
    fn solved_problems_never_recommended() {
        let subs = vec![sub("7A", Verdict::Accepted, 1300, &["dp"], 3)];
        let problems = vec![prob("7A", 1300, &["dp"], 5000)];
        let report = build_report(&problems, &subs, &[], Some(1200), &PracticeQuery::default());
        assert!(report.recs.is_empty());
    }

    #[test]
    fn bled_solves_count_less_than_clean_ones() {
        // Ten clean 1600 ACs vs ten 1600 ACs each after 4 WAs: the clean history
        // must produce an equal or higher dp skill than the bled history.
        let clean: Vec<Submission> = (0..10)
            .map(|i| sub(&format!("c{i}"), Verdict::Accepted, 1600, &["dp"], 10 + i))
            .collect();
        let mut bled: Vec<Submission> = Vec::new();
        for i in 0..10 {
            for _ in 0..4 {
                bled.push(sub(
                    &format!("b{i}"),
                    Verdict::WrongAnswer,
                    1600,
                    &["dp"],
                    12 + i,
                ));
            }
            bled.push(sub(
                &format!("b{i}"),
                Verdict::Accepted,
                1600,
                &["dp"],
                10 + i,
            ));
        }
        // add a lower anchor so percentile has range
        let mut clean_all = clean;
        clean_all.push(sub("cl", Verdict::Accepted, 1000, &["dp"], 9));
        let mut bled_all = bled;
        bled_all.push(sub("bl", Verdict::Accepted, 1000, &["dp"], 9));

        let (skills_clean, _) = compute_skills(&digest_history(&clean_all), Utc::now());
        let (skills_bled, _) = compute_skills(&digest_history(&bled_all), Utc::now());
        let sc = skills_clean.get("dp").unwrap();
        let sb = skills_bled.get("dp").unwrap();
        assert!(
            sc.volume > sb.volume,
            "clean evidence should weigh more: {} vs {}",
            sc.volume,
            sb.volume
        );
    }

    #[test]
    fn plan_mode_returns_curriculum_steps() {
        const TAGS: [&str; 3] = ["dp", "math", "greedy"];
        let problems: Vec<Problem> = (0..40u32)
            .map(|i| {
                let tag = TAGS[(i % 3) as usize];
                prob(
                    &format!("{}A", 1000 + i),
                    1000 + (i % 10) * 100,
                    &[tag],
                    5000,
                )
            })
            .collect();
        let subs = vec![sub("999Z", Verdict::Accepted, 1100, &["math"], 5)];
        let q = PracticeQuery {
            mode: Mode::Plan,
            goal: Some(1400),
            count: 10,
            ..Default::default()
        };
        let report = build_report(&problems, &subs, &[], Some(1100), &q);
        assert!(!report.recs.is_empty());
        assert_eq!(report.summary.goal, 1400);
    }

    #[test]
    fn noi_relevance_breaks_ties_toward_singapore_noi_topics() {
        // Same rating, popularity and history: the core NOI topic beats an
        // explicitly excluded one even when listed second.
        let problems = vec![
            prob("1A", 1300, &["fft"], 5000),
            prob("2B", 1300, &["dp"], 5000),
        ];
        let query = PracticeQuery {
            mode: Mode::Auto,
            count: 2,
            ..Default::default()
        };
        let report = build_report(&problems, &[], &[], Some(1200), &query);

        assert_eq!(report.recs[0].problem.id, "2B");
        // The Why column keeps the original practice rationale messages.
        assert!(
            report.recs[0]
                .reasons
                .iter()
                .all(|reason| !reason.starts_with("NOI-style ")),
            "reasons: {:?}",
            report.recs[0].reasons
        );
    }

    #[test]
    fn noi_weighting_can_be_disabled() {
        let problems = vec![
            prob("1A", 1300, &["fft"], 5000),
            prob("2B", 1300, &["dp"], 5000),
        ];
        let weighted = build_report(
            &problems,
            &[],
            &[],
            Some(1200),
            &PracticeQuery {
                mode: Mode::Auto,
                count: 2,
                noi_weighted: true,
                ..Default::default()
            },
        );
        let plain = build_report(
            &problems,
            &[],
            &[],
            Some(1200),
            &PracticeQuery {
                mode: Mode::Auto,
                count: 2,
                noi_weighted: false,
                ..Default::default()
            },
        );

        let weighted_dp = weighted.recs.iter().find(|r| r.problem.id == "2B").unwrap();
        let plain_dp = plain.recs.iter().find(|r| r.problem.id == "2B").unwrap();
        let weighted_fft = weighted.recs.iter().find(|r| r.problem.id == "1A").unwrap();
        let plain_fft = plain.recs.iter().find(|r| r.problem.id == "1A").unwrap();
        // NOI weighting adds a relevance bonus, and that bonus is much larger
        // for a core NOI topic than for an excluded one.
        let dp_delta = weighted_dp.score - plain_dp.score;
        let fft_delta = weighted_fft.score - plain_fft.score;
        assert!(dp_delta > 0.0);
        assert!(dp_delta > fft_delta);
        assert_eq!(weighted.recs[0].problem.id, "2B");
    }

    #[test]
    fn query_can_disable_noi_weighting() {
        assert!(parse_query("mode=auto").noi_weighted);
        assert!(!parse_query("mode=auto&noi=0").noi_weighted);
        assert!(parse_query("mode=auto&noi=1").noi_weighted);
    }

    #[test]
    fn atcoder_ai_tags_match_codeforces_topic_aliases() {
        let mut problem = prob("abc300_f", 1400, &["graph theory", "shortest path"], 1200);
        problem.platform = Platform::AtCoder;
        let query = PracticeQuery {
            tags: vec!["graphs".into()],
            atcoder_rating: Some(1200),
            count: 5,
            ..Default::default()
        };
        let report = build_report(&[problem], &[], &[], Some(1200), &query);

        assert_eq!(report.recs.len(), 1);
        assert_eq!(report.recs[0].problem.id, "abc300_f");
    }

    #[test]
    fn atcoder_ai_tags_merge_into_canonical_skill_stats() {
        let subs = vec![sub(
            "abc300_f",
            Verdict::Accepted,
            1500,
            &["graph theory"],
            5,
        )];
        let (skills, _) = compute_skills(&digest_history(&subs), Utc::now());
        assert!(skills.contains_key("graphs"));
        assert!(!skills.contains_key("graph theory"));
        assert_eq!(skills["graphs"].solved, 1);
    }
}
