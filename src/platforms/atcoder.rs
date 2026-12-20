use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use reqwest::header::{IF_MODIFIED_SINCE, IF_NONE_MATCH};
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::PlatformClient;
use crate::data::config::Config;
use crate::data::models::*;

const RESOURCES: &str = "https://kenkoooo.com/atcoder/resources";
const AI_TAGS: &str = "https://atcoder-tagged-backend.onrender.com/problems/all";
const API: &str = "https://kenkoooo.com/atcoder/atcoder-api/v3";
const ATCODER: &str = "https://atcoder.jp";
const SUBMISSION_PAGE_SIZE: usize = 500;

pub struct AtCoderClient {
    client: Client,
}

#[derive(Debug, Deserialize)]
struct AtCoderProblem {
    id: String,
    #[serde(default)]
    contest_id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    solver_count: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ProblemModel {
    difficulty: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct AtCoderSubmission {
    id: u64,
    epoch_second: i64,
    problem_id: String,
    #[serde(default)]
    language: String,
    result: String,
    #[serde(default)]
    execution_time: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct AtCoderContest {
    id: String,
    start_epoch_second: i64,
    duration_second: u64,
    title: String,
}

/// Bulk AtCoder AI-tagged problems response:
/// `{ "success": true, "message": { "total": N, "items": [...] } }`.
#[derive(Debug, Deserialize)]
struct AiTaggedResponse {
    #[serde(default)]
    success: bool,
    message: Option<AiTaggedMessage>,
}

#[derive(Debug, Deserialize)]
struct AiTaggedMessage {
    #[serde(default)]
    items: Vec<AiTaggedProblem>,
}

#[derive(Debug, Deserialize)]
struct AiTaggedProblem {
    id: String,
    /// Comma-separated topic list; `null` when the model has no tags yet.
    #[serde(default)]
    tags: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct BulkCacheMeta {
    etag: Option<String>,
    last_modified: Option<String>,
}

fn bulk_cache_paths_in(dir: &Path, cache_name: &str) -> (PathBuf, PathBuf) {
    (
        dir.join(format!("{cache_name}.json")),
        dir.join(format!("{cache_name}.meta.json")),
    )
}

fn bulk_cache_paths(cache_name: &str) -> (PathBuf, PathBuf) {
    bulk_cache_paths_in(&Config::data_dir().join("atcoder"), cache_name)
}

fn write_cache_file(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, contents)?;
    fs::rename(&temp, path)
}

fn split_ai_tags(raw: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    raw.split(',')
        .map(|tag| {
            tag.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_ascii_lowercase()
        })
        .filter(|tag| !tag.is_empty() && seen.insert(tag.clone()))
        .collect()
}

fn tags_by_problem_id(response: AiTaggedResponse) -> HashMap<String, Vec<String>> {
    let mut out = HashMap::new();
    if !response.success {
        return out;
    }
    let Some(message) = response.message else {
        return out;
    };
    for item in message.items {
        let tags = item.tags.as_deref().map(split_ai_tags).unwrap_or_default();
        if !tags.is_empty() {
            out.insert(item.id, tags);
        }
    }
    out
}

fn build_problems(
    problems: Vec<AtCoderProblem>,
    models: &HashMap<String, ProblemModel>,
    ai_tags: &HashMap<String, Vec<String>>,
) -> Vec<Problem> {
    problems
        .into_iter()
        .filter(|problem| !problem.id.is_empty() && !problem.contest_id.is_empty())
        .map(|p| {
            let model_rating = models.get(&p.id).and_then(|model| model.difficulty);
            let rating = model_rating
                .filter(|difficulty| difficulty.is_finite())
                .map(|difficulty| difficulty.round().max(0.0) as u32);
            let series = contest_series(&p.contest_id);
            let name = if p.name.is_empty() { p.title } else { p.name };
            // Trust the AI topic tags when present; contest series remains the
            // fallback for untagged/older tasks and is always in `category`.
            let tags = match ai_tags.get(&p.id) {
                Some(tags) if !tags.is_empty() => tags.clone(),
                _ => series.clone().into_iter().collect(),
            };
            Problem {
                platform: Platform::AtCoder,
                id: p.id.clone(),
                name,
                url: format!("{ATCODER}/contests/{}/tasks/{}", p.contest_id, p.id),
                rating,
                tags,
                category: series,
                solved_count: p.solver_count,
                status: SolveStatus::Unsolved,
            }
        })
        .collect()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AtCoderRatingChange {
    #[serde(rename = "IsRated")]
    is_rated: bool,
    #[serde(rename = "ContestName")]
    contest_name: String,
    #[serde(rename = "OldRating")]
    old_rating: i32,
    #[serde(rename = "NewRating")]
    new_rating: i32,
    #[serde(rename = "EndTime")]
    end_time: DateTime<Utc>,
}

impl AtCoderClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("CPOS/1.0 (competitive programming tracker)")
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap_or_default(),
        }
    }

    pub async fn fetch_samples(&self, problem_url: &str) -> Result<Vec<TestCase>> {
        let body = self
            .client
            .get(problem_url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        let tests = parse_samples(&body);
        if tests.is_empty() {
            bail!("no samples found on the AtCoder problem page");
        }
        Ok(tests)
    }

    /// Fetch a bulk JSON dataset and cache the raw response locally. On later
    /// syncs conditional request headers avoid re-downloading unchanged files;
    /// if the network fails the last valid local copy is reused.
    async fn fetch_cached_json<T: DeserializeOwned>(
        &self,
        url: &str,
        cache_name: &str,
    ) -> Result<T> {
        let (body_path, meta_path) = bulk_cache_paths(cache_name);
        self.fetch_cached_json_at(url, cache_name, &body_path, &meta_path)
            .await
    }

    async fn fetch_cached_json_at<T: DeserializeOwned>(
        &self,
        url: &str,
        cache_name: &str,
        body_path: &Path,
        meta_path: &Path,
    ) -> Result<T> {
        let cached_body = fs::read_to_string(body_path).ok();
        let meta: Option<BulkCacheMeta> = fs::read_to_string(meta_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok());

        let mut request = self.client.get(url);
        if let Some(meta) = &meta {
            if let Some(etag) = &meta.etag {
                request = request.header(IF_NONE_MATCH, etag);
            }
            if let Some(last_modified) = &meta.last_modified {
                request = request.header(IF_MODIFIED_SINCE, last_modified);
            }
        }

        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                if let Some(parsed) = cached_body
                    .as_deref()
                    .and_then(|body| serde_json::from_str::<T>(body).ok())
                {
                    return Ok(parsed);
                }
                return Err(anyhow::Error::new(error)).context(format!("fetching {url}"));
            }
        };

        if response.status() == StatusCode::NOT_MODIFIED {
            let Some(body) = cached_body else {
                bail!("{url} returned 304 Not Modified without a local cache");
            };
            return serde_json::from_str(&body)
                .with_context(|| format!("parsing cached {cache_name}"));
        }

        let response = response
            .error_for_status()
            .with_context(|| format!("fetching {url}"))?;
        let etag = response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let last_modified = response
            .headers()
            .get("last-modified")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let body = response.text().await?;

        match serde_json::from_str::<T>(&body) {
            Ok(parsed) => {
                let _ = write_cache_file(body_path, body.as_bytes());
                if let Ok(meta_json) = serde_json::to_string(&BulkCacheMeta {
                    etag,
                    last_modified,
                }) {
                    let _ = write_cache_file(meta_path, meta_json.as_bytes());
                }
                Ok(parsed)
            }
            Err(error) => {
                if let Some(parsed) = cached_body
                    .as_deref()
                    .and_then(|body| serde_json::from_str::<T>(body).ok())
                {
                    return Ok(parsed);
                }
                Err(error).with_context(|| format!("parsing {url}"))
            }
        }
    }

    async fn fetch_problems_with_models(&self) -> Result<Vec<Problem>> {
        let merged_url = format!("{RESOURCES}/merged-problems.json");
        let models_url = format!("{RESOURCES}/problem-models.json");
        let (problems_res, models_res, ai_res) = tokio::join!(
            self.fetch_cached_json::<Vec<AtCoderProblem>>(&merged_url, "merged-problems"),
            self.fetch_cached_json::<HashMap<String, ProblemModel>>(&models_url, "problem-models"),
            self.fetch_cached_json::<AiTaggedResponse>(AI_TAGS, "ai-tags"),
        );
        let problems = problems_res.context("parsing AtCoder Problems problem list")?;
        let models = models_res.context("parsing AtCoder Problems difficulty models")?;
        // AI tags are an enrichment source: if the service is temporarily
        // unavailable and uncached, keep the contest-series fallback tags.
        let ai_tags = ai_res.map(tags_by_problem_id).unwrap_or_default();

        let problems = build_problems(problems, &models, &ai_tags);
        if problems.is_empty() {
            bail!("AtCoder problem list contained no usable tasks");
        }
        Ok(problems)
    }

    pub async fn fetch_user_submissions(
        &self,
        handle: &str,
        from_second: i64,
        problems: &[Problem],
    ) -> Result<Vec<Submission>> {
        let metadata: HashMap<&str, &Problem> = problems
            .iter()
            .map(|problem| (problem.id.as_str(), problem))
            .collect();
        let mut cursor = from_second.max(0);
        let mut submissions = Vec::new();
        loop {
            let page: Vec<AtCoderSubmission> = self
                .client
                .get(format!("{API}/user/submissions"))
                .query(&[("user", handle), ("from_second", &cursor.to_string())])
                .send()
                .await?
                .error_for_status()?
                .json()
                .await
                .context("parsing AtCoder submission history")?;
            let page_len = page.len();
            let next_cursor = page.last().map(|submission| submission.epoch_second + 1);
            submissions.extend(page.into_iter().map(|submission| {
                let problem = metadata.get(submission.problem_id.as_str());
                Submission {
                    platform: Platform::AtCoder,
                    id: submission.id.to_string(),
                    problem_id: submission.problem_id,
                    problem_name: problem.map(|p| p.name.clone()).unwrap_or_default(),
                    verdict: parse_result(&submission.result),
                    language: submission.language,
                    time_ms: submission.execution_time,
                    memory_kb: None,
                    submitted_at: DateTime::from_timestamp(submission.epoch_second, 0)
                        .unwrap_or_else(Utc::now),
                    tags: problem.map(|p| p.tags.clone()).unwrap_or_default(),
                    rating: problem.and_then(|p| p.rating),
                }
            }));

            if page_len < SUBMISSION_PAGE_SIZE {
                break;
            }
            let Some(next_cursor) = next_cursor.filter(|next| *next > cursor) else {
                bail!("AtCoder submissions could not be paginated safely");
            };
            cursor = next_cursor;
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Ok(submissions)
    }

    async fn fetch_user_rating_history(&self, handle: &str) -> Result<Vec<RatingChange>> {
        let raw: Vec<AtCoderRatingChange> = self
            .client
            .get(format!("{ATCODER}/users/{handle}/history/json"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
            .context("parsing AtCoder rating history")?;
        Ok(raw
            .into_iter()
            .filter(|change| change.is_rated)
            .map(|change| RatingChange {
                contest_name: change.contest_name,
                old_rating: change.old_rating.max(0) as u32,
                new_rating: change.new_rating.max(0) as u32,
                timestamp: change.end_time,
            })
            .collect())
    }

    async fn fetch_contest_list(&self) -> Result<Vec<Contest>> {
        let raw: Vec<AtCoderContest> = self
            .fetch_cached_json(&format!("{RESOURCES}/contests.json"), "contests")
            .await
            .context("parsing AtCoder contest list")?;
        let now = Utc::now();
        Ok(raw
            .into_iter()
            .filter(|contest| contest.start_epoch_second > 0)
            .filter_map(|contest| {
                let start_time = DateTime::from_timestamp(contest.start_epoch_second, 0)?;
                let phase = if now < start_time {
                    ContestPhase::Before
                } else if now
                    < start_time
                        + chrono::Duration::seconds(
                            contest.duration_second.min(i64::MAX as u64) as i64
                        )
                {
                    ContestPhase::Running
                } else {
                    ContestPhase::Finished
                };
                Some(Contest {
                    platform: Platform::AtCoder,
                    id: contest.id.clone(),
                    name: contest.title,
                    url: format!("{ATCODER}/contests/{}", contest.id),
                    start_time,
                    duration_seconds: contest.duration_second,
                    phase,
                })
            })
            .collect())
    }
}

fn contest_series(contest_id: &str) -> Option<String> {
    let prefix: String = contest_id
        .chars()
        .take_while(|character| !character.is_ascii_digit())
        .collect();
    (!prefix.is_empty()).then(|| prefix.to_lowercase())
}

fn parse_result(result: &str) -> Verdict {
    match result {
        "AC" => Verdict::Accepted,
        "WA" => Verdict::WrongAnswer,
        "TLE" => Verdict::TimeLimitExceeded,
        "MLE" => Verdict::MemoryLimitExceeded,
        "RE" => Verdict::RuntimeError,
        "CE" => Verdict::CompilationError,
        _ => Verdict::Other,
    }
}

fn parse_samples(body: &str) -> Vec<TestCase> {
    use scraper::{Html, Selector};

    let document = Html::parse_document(body);
    let sections = Selector::parse("#task-statement .lang-en section").unwrap();
    let heading = Selector::parse("h3").unwrap();
    let pre = Selector::parse("pre").unwrap();
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();

    for section in document.select(&sections) {
        let title = section
            .select(&heading)
            .next()
            .map(|element| element.text().collect::<String>().to_lowercase())
            .unwrap_or_default();
        let Some(sample) = section.select(&pre).next() else {
            continue;
        };
        let value = sample.text().collect::<String>().trim().to_string();
        if title.starts_with("sample input") {
            inputs.push(value);
        } else if title.starts_with("sample output") {
            outputs.push(value);
        }
    }

    inputs
        .into_iter()
        .zip(outputs)
        .map(|(input, expected_output)| TestCase {
            input,
            expected_output,
            input_block_sizes: Vec::new(),
            output_block_sizes: Vec::new(),
            input_output_offset: 0,
        })
        .collect()
}

impl PlatformClient for AtCoderClient {
    fn platform(&self) -> Platform {
        Platform::AtCoder
    }

    async fn fetch_problems(&self) -> Result<Vec<Problem>> {
        self.fetch_problems_with_models().await
    }

    async fn fetch_submissions(&self, handle: &str) -> Result<Vec<Submission>> {
        let problems = self.fetch_problems_with_models().await?;
        self.fetch_user_submissions(handle, 0, &problems).await
    }

    async fn fetch_rating_history(&self, handle: &str) -> Result<Vec<RatingChange>> {
        self.fetch_user_rating_history(handle).await
    }

    async fn fetch_contests(&self) -> Result<Vec<Contest>> {
        self.fetch_contest_list().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contest_series_is_derived_from_contest_id() {
        assert_eq!(contest_series("abc042"), Some("abc".into()));
        assert_eq!(contest_series("jsc2021"), Some("jsc".into()));
        assert_eq!(contest_series(""), None);
    }

    #[test]
    fn maps_atcoder_results_to_shared_verdicts() {
        assert_eq!(parse_result("AC"), Verdict::Accepted);
        assert_eq!(parse_result("WA"), Verdict::WrongAnswer);
        assert_eq!(parse_result("WJ"), Verdict::Other);
    }

    #[test]
    fn parses_atcoder_sample_sections_in_order() {
        let html = r#"
          <div id="task-statement"><span class="lang-en">
            <section><h3>Sample Input 1</h3><pre>3
1 2 3</pre></section>
            <section><h3>Sample Output 1</h3><pre>6</pre></section>
          </span></div>"#;
        let tests = parse_samples(html);
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].input, "3\n1 2 3");
        assert_eq!(tests[0].expected_output, "6");
    }

    #[test]
    fn splits_ai_tag_string_and_deduplicates() {
        assert_eq!(
            split_ai_tags("counting,  Graph Theory, dp , counting,"),
            vec![
                "counting".to_string(),
                "graph theory".to_string(),
                "dp".to_string()
            ]
        );
    }

    #[test]
    fn reads_ai_tagged_api_message_items() {
        let raw = r#"{
            "success": true,
            "message": {
                "total": 2,
                "items": [
                    {"id": "abc300_a", "contest_id": "abc300", "problem_index": "A",
                     "name": "A", "title": "A", "solver_count": 10,
                     "tags": "implementation, math"},
                    {"id": "abc300_b", "contest_id": "abc300", "problem_index": "B",
                     "name": "B", "title": "B", "solver_count": 5, "tags": null}
                ]
            }
        }"#;
        let response: AiTaggedResponse = serde_json::from_str(raw).unwrap();
        let tags = tags_by_problem_id(response);
        assert_eq!(
            tags.get("abc300_a"),
            Some(&vec!["implementation".to_string(), "math".to_string()])
        );
        assert!(!tags.contains_key("abc300_b"));
    }

    #[test]
    fn merges_ai_tags_with_bulk_metadata_and_difficulty() {
        let problems = vec![AtCoderProblem {
            id: "abc300_a".into(),
            contest_id: "abc300".into(),
            name: "A".into(),
            title: "A".into(),
            solver_count: Some(42),
        }];
        let models = HashMap::from([(
            "abc300_a".to_string(),
            ProblemModel {
                difficulty: Some(1234.4),
            },
        )]);
        let ai_tags = HashMap::from([(
            "abc300_a".to_string(),
            vec!["implementation".to_string(), "math".to_string()],
        )]);
        let mapped = build_problems(problems, &models, &ai_tags);
        assert_eq!(mapped.len(), 1);
        assert_eq!(mapped[0].rating, Some(1234));
        assert_eq!(mapped[0].tags, vec!["implementation", "math"]);
        assert_eq!(mapped[0].category.as_deref(), Some("abc"));
        assert_eq!(mapped[0].solved_count, Some(42));
    }

    #[tokio::test]
    async fn cached_bulk_json_revalidates_and_falls_back_offline() {
        use std::sync::{Arc, Mutex};
        use std::time::{SystemTime, UNIX_EPOCH};
        use tiny_http::{Header, Response, Server};

        fn header_value(request: &tiny_http::Request, name: &str) -> Option<String> {
            request
                .headers()
                .iter()
                .find(|header| header.field.to_string().eq_ignore_ascii_case(name))
                .map(|header| header.value.to_string())
        }

        let server = Server::http("127.0.0.1:0").unwrap();
        let addr = server.server_addr().to_ip().unwrap();
        let url = format!("http://{addr}/sample.json");
        let seen_headers = Arc::new(Mutex::new(Vec::new()));
        let seen_in_thread = seen_headers.clone();
        let server_thread = std::thread::spawn(move || {
            for _ in 0..2 {
                let request = server.recv().unwrap();
                let if_none_match = header_value(&request, "if-none-match");
                seen_in_thread.lock().unwrap().push(if_none_match.clone());
                if if_none_match.is_some() {
                    request.respond(Response::empty(304)).unwrap();
                } else {
                    let etag = Header::from_bytes(&b"ETag"[..], &b"\"v1\""[..]).unwrap();
                    let response =
                        Response::from_string(r#"{"value":1}"#).with_header(etag);
                    request.respond(response).unwrap();
                }
            }
        });

        let dir = std::env::temp_dir().join(format!(
            "cpos-atcoder-cache-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let (body_path, meta_path) = bulk_cache_paths_in(&dir, "sample");
        // Short timeout so the offline fallback assertion does not wait for
        // the production 30s request timeout.
        let client = AtCoderClient {
            client: Client::builder()
                .timeout(Duration::from_millis(800))
                .build()
                .unwrap(),
        };

        let first: serde_json::Value = client
            .fetch_cached_json_at(&url, "sample", &body_path, &meta_path)
            .await
            .unwrap();
        let second: serde_json::Value = client
            .fetch_cached_json_at(&url, "sample", &body_path, &meta_path)
            .await
            .unwrap();
        assert_eq!(first["value"], 1);
        assert_eq!(second["value"], 1);
        assert!(body_path.exists());
        assert!(meta_path.exists());

        server_thread.join().unwrap();
        assert_eq!(
            *seen_headers.lock().unwrap(),
            vec![None, Some("\"v1\"".to_string())]
        );

        // The test server thread has exited, so this request fails to connect
        // and the client must reuse the cached copy.
        let offline: serde_json::Value = client
            .fetch_cached_json_at(&url, "sample", &body_path, &meta_path)
            .await
            .unwrap();
        assert_eq!(offline["value"], 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn falls_back_to_contest_series_when_ai_tags_are_missing() {
        let problems = vec![AtCoderProblem {
            id: "abc300_b".into(),
            contest_id: "abc300".into(),
            name: "B".into(),
            title: "B".into(),
            solver_count: None,
        }];
        let mapped = build_problems(problems, &HashMap::new(), &HashMap::new());
        assert_eq!(mapped[0].tags, vec!["abc"]);
    }
}
