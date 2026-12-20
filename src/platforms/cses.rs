use anyhow::Result;
use reqwest::Client;
use scraper::{Html, Selector};

use super::{pre_text, PlatformClient};
use crate::data::models::*;

const CSES_BASE: &str = "https://cses.fi";

pub struct CsesClient {
    client: Client,
}

impl CsesClient {
    pub fn new() -> Self {
        CsesClient {
            client: Client::builder()
                .user_agent("cpos/0.1")
                .build()
                .unwrap_or_default(),
        }
    }

    /// Read solved/attempted task ids from a logged-in CSES session. CSES marks
    /// each task on the problemset list with a `.task-score` span whose class is
    /// `full` (solved) or `zero` (attempted) once you're authenticated.
    /// Returns `(solved, attempted)`.
    pub async fn fetch_solved(&self, session: &str) -> Result<(Vec<String>, Vec<String>)> {
        let url = format!("{CSES_BASE}/problemset/list/");
        let session = parse_session_cookie(session)?;
        let response = self
            .client
            .get(&url)
            .header("Cookie", format!("PHPSESSID={session}"))
            .send()
            .await?
            .error_for_status()?;
        let redirected_to_login = response.url().path().trim_end_matches('/') == "/login";
        let body = response.text().await?;

        parse_progress_page(&body, redirected_to_login)
    }

    /// Scrape the example input/output from a CSES task page.
    pub async fn fetch_samples(&self, problem_url: &str) -> Result<Vec<TestCase>> {
        let body = self
            .client
            .get(problem_url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        let tests = parse_cses_samples(&body);
        if tests.is_empty() {
            anyhow::bail!("no example found on the task page");
        }
        Ok(tests)
    }

    async fn scrape_problem_list(&self) -> Result<Vec<Problem>> {
        let url = format!("{CSES_BASE}/problemset/list");
        let body = self
            .client
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        let doc = Html::parse_document(&body);

        let h2_sel = Selector::parse("h2").unwrap();
        let task_list_sel = Selector::parse(".task-list").unwrap();
        let task_sel = Selector::parse(".task").unwrap();
        let link_sel = Selector::parse("a").unwrap();
        let score_sel = Selector::parse(".detail").unwrap();

        let mut problems = Vec::new();
        let categories: Vec<_> = doc.select(&h2_sel).collect();
        let task_lists: Vec<_> = doc.select(&task_list_sel).collect();

        for (cat_el, list_el) in categories.iter().zip(task_lists.iter()) {
            let category = cat_el.text().collect::<String>().trim().to_string();

            for task in list_el.select(&task_sel) {
                let name_and_link = task.select(&link_sel).next();
                let (name, task_id, url) = match name_and_link {
                    Some(a) => {
                        let name = a.text().collect::<String>().trim().to_string();
                        let href = a.value().attr("href").unwrap_or("");
                        let task_id = href
                            .rsplit('/')
                            .next()
                            .unwrap_or("")
                            .to_string();
                        let url = format!("{CSES_BASE}{href}");
                        (name, task_id, url)
                    }
                    None => continue,
                };

                let solved_count = task
                    .select(&score_sel)
                    .next()
                    .and_then(|el| {
                        el.text()
                            .collect::<String>()
                            .split('/')
                            .next()
                            .and_then(|count| count.trim().parse::<u64>().ok())
                    });

                problems.push(Problem {
                    platform: Platform::Cses,
                    id: task_id,
                    name,
                    url,
                    rating: None,
                    tags: vec![category.clone()],
                    category: Some(category.clone()),
                    solved_count,
                    status: SolveStatus::Unsolved,
                });
            }
        }

        if problems.is_empty() {
            anyhow::bail!("CSES problem list contained no tasks");
        }
        Ok(problems)
    }
}

fn parse_session_cookie(input: &str) -> Result<String> {
    let input = input.trim();
    let input = input
        .strip_prefix("Cookie:")
        .or_else(|| input.strip_prefix("cookie:"))
        .unwrap_or(input)
        .trim();

    let cookie_value = input
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find_map(|(name, value)| {
            (name.trim() == "PHPSESSID").then(|| value.trim().trim_matches('"'))
        });

    let value = match cookie_value {
        Some(value) => value,
        None if !input.contains('=') => input.trim_matches('"'),
        None => anyhow::bail!("Cookie input must be the PHPSESSID value or include PHPSESSID=..."),
    };
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        anyhow::bail!("PHPSESSID cookie value is empty or contains whitespace");
    }
    Ok(value.to_string())
}

fn parse_progress_page(
    body: &str,
    redirected_to_login: bool,
) -> Result<(Vec<String>, Vec<String>)> {
    let doc = Html::parse_document(body);
    let account_sel = Selector::parse(".account").unwrap();
    let is_login_page = redirected_to_login
        || doc.select(&account_sel).any(|account| {
            account
                .value()
                .attr("href")
                .is_some_and(|href| href.trim_end_matches('/') == "/login")
        });
    if is_login_page {
        anyhow::bail!(
            "CSES did not accept the PHPSESSID cookie — copy the current PHPSESSID value from cses.fi and try again"
        );
    }

    let task_sel = Selector::parse(".task").unwrap();
    let link_sel = Selector::parse("a").unwrap();
    let score_sel = Selector::parse(".task-score").unwrap();
    let tasks: Vec<_> = doc.select(&task_sel).collect();
    if tasks.is_empty()
        || tasks
            .iter()
            .all(|task| task.select(&score_sel).next().is_none())
    {
        anyhow::bail!(
            "CSES problem list loaded, but CPOS could not find task status markers; the page format may have changed"
        );
    }

    let mut solved = Vec::new();
    let mut attempted = Vec::new();

    for task in tasks {
        let Some(a) = task.select(&link_sel).next() else {
            continue;
        };
        let task_id = a
            .value()
            .attr("href")
            .unwrap_or("")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string();
        if task_id.is_empty() {
            continue;
        }
        if let Some(score) = task.select(&score_sel).next() {
            let class = score.value().attr("class").unwrap_or("");
            if class.split_whitespace().any(|c| c == "full") {
                solved.push(task_id);
            } else if class.split_whitespace().any(|c| c == "zero") {
                attempted.push(task_id);
            }
        }
    }

    Ok((solved, attempted))
}

/// Pull example tests from a CSES task page. CSES renders each example block
/// as a `<pre>` element inside the content area, ordered input then output.
fn parse_cses_samples(body: &str) -> Vec<TestCase> {
    let doc = Html::parse_document(body);
    let pre_sel = Selector::parse(".content pre, .md pre").unwrap();

    let pres: Vec<String> = doc
        .select(&pre_sel)
        .map(pre_text)
        .filter(|s| !s.trim().is_empty())
        .collect();

    pres.chunks(2)
        .filter(|pair| pair.len() == 2)
        .map(|pair| TestCase {
            input: pair[0].clone(),
            expected_output: pair[1].clone(),
            input_block_sizes: Vec::new(),
            output_block_sizes: Vec::new(),
            input_output_offset: 0,
        })
        .collect()
}

impl PlatformClient for CsesClient {
    fn platform(&self) -> Platform {
        Platform::Cses
    }

    async fn fetch_problems(&self) -> Result<Vec<Problem>> {
        self.scrape_problem_list().await
    }

    async fn fetch_submissions(&self, _handle: &str) -> Result<Vec<Submission>> {
        Ok(Vec::new())
    }

    async fn fetch_rating_history(&self, _handle: &str) -> Result<Vec<RatingChange>> {
        Ok(Vec::new())
    }

    async fn fetch_contests(&self) -> Result<Vec<Contest>> {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_progress_page, parse_session_cookie};

    #[test]
    fn accepts_raw_php_session_id_and_cookie_formats() {
        assert_eq!(parse_session_cookie("session123").unwrap(), "session123");
        assert_eq!(
            parse_session_cookie("PHPSESSID=session123").unwrap(),
            "session123"
        );
        assert_eq!(
            parse_session_cookie("Cookie: other=x; PHPSESSID=session123; theme=dark").unwrap(),
            "session123"
        );
    }

    #[test]
    fn rejects_cookie_headers_without_php_session_id() {
        assert!(parse_session_cookie("other=x; theme=dark").is_err());
    }

    #[test]
    fn detects_login_without_misclassifying_an_empty_progress_list() {
        let login = r#"<a class="account" href="/login">Login</a>"#;
        assert!(parse_progress_page(login, false).is_err());

        let empty_progress = r#"
            <a class="account" href="/user/alice">alice</a>
            <li class="task">
                <a href="/problemset/task/1068">Weird Algorithm</a>
                <span class="task-score icon "></span>
            </li>
        "#;
        assert_eq!(
            parse_progress_page(empty_progress, false).unwrap(),
            (Vec::<String>::new(), Vec::<String>::new())
        );
    }

    #[test]
    fn parses_solved_and_attempted_task_classes() {
        let html = r#"
            <a class="account" href="/user/alice">alice</a>
            <li class="task">
                <a href="/problemset/task/1068">Solved</a>
                <span class="task-score full"></span>
            </li>
            <li class="task">
                <a href="/problemset/task/1083">Attempted</a>
                <span class="task-score zero"></span>
            </li>
        "#;
        let (solved, attempted) = parse_progress_page(html, false).unwrap();
        assert_eq!(solved, vec!["1068"]);
        assert_eq!(attempted, vec!["1083"]);
    }
}
