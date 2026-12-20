use std::collections::HashMap;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;

use super::PlatformClient;
use crate::data::models::*;

const RESOURCES: &str = "https://kenkoooo.com/atcoder/resources";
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

    async fn fetch_problems_with_models(&self) -> Result<Vec<Problem>> {
        let (problem_response, model_response) = tokio::try_join!(
            self.client
                .get(format!("{RESOURCES}/merged-problems.json"))
                .send(),
            self.client
                .get(format!("{RESOURCES}/problem-models.json"))
                .send()
        )?;
        let problems: Vec<AtCoderProblem> = problem_response
            .error_for_status()?
            .json()
            .await
            .context("parsing AtCoder Problems problem list")?;
        let models: HashMap<String, ProblemModel> = model_response
            .error_for_status()?
            .json()
            .await
            .context("parsing AtCoder Problems difficulty models")?;

        let problems: Vec<Problem> = problems
            .into_iter()
            .filter(|problem| !problem.id.is_empty() && !problem.contest_id.is_empty())
            .map(|p| {
                let model_rating = models.get(&p.id).and_then(|model| model.difficulty);
                let rating = model_rating
                    .filter(|difficulty| difficulty.is_finite())
                    .map(|difficulty| difficulty.round().max(0.0) as u32);
                let series = contest_series(&p.contest_id);
                let name = if p.name.is_empty() { p.title } else { p.name };
                Problem {
                    platform: Platform::AtCoder,
                    id: p.id.clone(),
                    name,
                    url: format!("{ATCODER}/contests/{}/tasks/{}", p.contest_id, p.id),
                    rating,
                    // AtCoder does not publish topic tags; contest series is
                    // useful for filtering without presenting it as a topic.
                    tags: series.clone().into_iter().collect(),
                    category: series,
                    solved_count: p.solver_count,
                    status: SolveStatus::Unsolved,
                }
            })
            .collect();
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
            .client
            .get(format!("{RESOURCES}/contests.json"))
            .send()
            .await?
            .error_for_status()?
            .json()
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
}
