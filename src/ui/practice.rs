//! The Practice tab — the merged Recommend + Target view, driven entirely by
//! the central engine in `engine::practice` (the same one behind /recommend).

use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::{App, PracticeFilterField};
use crate::engine::practice::Mode;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    if app.practice_filter_open {
        draw_filters(frame, app, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(frame, app, chunks[0]);
    draw_list(frame, app, chunks[1]);
    draw_help(frame, app, chunks[2]);
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let block = t.panel("Practice");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::new();

    // Mode strip: every mode, the active one highlighted.
    let mut mode_spans = vec![Span::raw(" ")];
    for (i, m) in Mode::ALL.iter().enumerate() {
        if i > 0 {
            mode_spans.push(Span::styled(" · ", Style::default().fg(t.dim)));
        }
        if *m == app.practice_mode {
            mode_spans.push(Span::styled(
                m.label(),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ));
        } else {
            mode_spans.push(Span::styled(m.label(), Style::default().fg(t.dim)));
        }
    }
    mode_spans.push(Span::styled("  ·  platform ", Style::default().fg(t.dim)));
    mode_spans.push(Span::styled(
        app.practice_platform_filter.label(),
        Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
    ));
    lines.push(Line::from(mode_spans));

    // Status line: level, goal, readiness, active filters.
    if let Some(report) = &app.practice {
        let s = &report.summary;
        let mut spans = vec![
            Span::raw(" "),
            Span::styled("level ≈", Style::default().fg(t.dim)),
            Span::styled(
                s.level.to_string(),
                Style::default().fg(t.fg).add_modifier(Modifier::BOLD),
            ),
        ];
        if let Some(official) = s.official_rating {
            spans.push(Span::styled(
                format!("  rated {official}"),
                Style::default().fg(t.dim),
            ));
        }
        spans.push(Span::styled("  goal ", Style::default().fg(t.dim)));
        spans.push(Span::styled(
            format!("{} {}", s.goal, s.goal_rank),
            Style::default().fg(t.accent),
        ));
        if let Some(pct) = s.readiness_pct {
            spans.push(Span::styled(
                format!("  readiness {pct}%"),
                Style::default().fg(if pct >= 70 { t.success } else { t.warning }),
            ));
        }
        if !app.practice_tags.is_empty() {
            spans.push(Span::styled(
                format!(
                    "  include ({}): {}",
                    app.practice_tag_match.label(),
                    app.practice_tags.join(",")
                ),
                Style::default().fg(t.warning),
            ));
        }
        if !app.practice_exclude_tags.is_empty() {
            spans.push(Span::styled(
                format!("  exclude: {}", app.practice_exclude_tags.join(",")),
                Style::default().fg(t.warning),
            ));
        }
        if let Some(y) = app.practice_min_year {
            spans.push(Span::styled(
                format!("  ≥{y}"),
                Style::default().fg(t.warning),
            ));
        }
        lines.push(Line::from(spans));

        // Weak-topic strip from the skill model.
        let mut weak_spans = vec![Span::styled(" weak: ", Style::default().fg(t.dim))];
        if s.weak_tags.is_empty() {
            weak_spans.push(Span::styled(
                "none detected yet — sync more history",
                Style::default().fg(t.dim),
            ));
        }
        for (i, w) in s.weak_tags.iter().take(5).enumerate() {
            if i > 0 {
                weak_spans.push(Span::styled("  ", Style::default()));
            }
            weak_spans.push(Span::styled(w.tag.clone(), Style::default().fg(t.warning)));
            weak_spans.push(Span::styled(
                format!(" ≈{}", w.skill),
                Style::default().fg(t.dim),
            ));
        }
        lines.push(Line::from(weak_spans));
    } else {
        lines.push(Line::from(Span::styled(
            " Press 'r' to sync — recommendations come from your solve history.",
            Style::default().fg(t.dim),
        )));
    }

    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_filters(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let outer = t.panel("Practice Filters");
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Min(2),
            Constraint::Length(2),
        ])
        .split(inner);

    frame.render_widget(
        Paragraph::new("Filter recommendations by problem tags. Separate multiple tags with commas.")
            .style(Style::default().fg(t.dim)),
        chunks[0],
    );

    draw_filter_field(
        frame,
        app.practice_filter_field == PracticeFilterField::Include,
        chunks[1],
        "Include tags",
        &app.practice_include_buf,
        t,
    );
    draw_filter_field(
        frame,
        app.practice_filter_field == PracticeFilterField::Exclude,
        chunks[2],
        "Exclude tags",
        &app.practice_exclude_buf,
        t,
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Include matching: ", Style::default().fg(t.dim)),
            Span::styled(
                app.practice_filter_match.label(),
                Style::default().fg(t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  (F2 to toggle)", Style::default().fg(t.dim)),
        ])),
        chunks[3],
    );

    let suggestions = app.practice_tag_suggestions();
    let mut suggestion_lines = vec![Line::from(Span::styled(
        "Suggestions (Tab completes the first match):",
        Style::default().fg(t.dim),
    ))];
    if suggestions.is_empty() {
        suggestion_lines.push(Line::from(Span::styled(
            "  Type a tag prefix to see matching tags.",
            Style::default().fg(t.dim),
        )));
    } else {
        suggestion_lines.extend(suggestions.iter().map(|tag| {
            Line::from(Span::styled(format!("  {tag}"), Style::default().fg(t.accent_dim)))
        }));
    }
    frame.render_widget(Paragraph::new(suggestion_lines), chunks[4]);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("F3", Style::default().fg(t.accent)),
            Span::styled(" switch field  ", Style::default().fg(t.dim)),
            Span::styled("F2", Style::default().fg(t.accent)),
            Span::styled(" toggle AND/OR  ", Style::default().fg(t.dim)),
            Span::styled("Enter", Style::default().fg(t.accent)),
            Span::styled(" apply  ", Style::default().fg(t.dim)),
            Span::styled("Esc", Style::default().fg(t.accent)),
            Span::styled(" cancel", Style::default().fg(t.dim)),
        ])),
        chunks[5],
    );
}

fn draw_filter_field(
    frame: &mut Frame,
    selected: bool,
    area: Rect,
    title: &str,
    value: &str,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if selected {
            theme.accent
        } else {
            theme.border
        }));
    let input = if selected {
        format!("{value}▏")
    } else {
        value.to_string()
    };
    frame.render_widget(
        Paragraph::new(input)
            .style(Style::default().fg(theme.fg))
            .block(block),
        area,
    );
}

fn draw_list(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let mode = app.practice_mode;
    let block = t.panel(&format!("{} — {}", mode.label(), mode.describe()));

    let Some(report) = &app.practice else {
        frame.render_widget(
            Paragraph::new("  Nothing yet — set your Codeforces handle in Config and press 'r'.")
                .style(Style::default().fg(t.dim))
                .block(block),
            area,
        );
        return;
    };
    if report.recs.is_empty() {
        frame.render_widget(
            Paragraph::new(
                "  No matches for this mode/filter. Try clearing the tag filter (f), the year floor (y), or another mode (m).",
            )
            .style(Style::default().fg(t.dim))
            .block(block),
            area,
        );
        return;
    }

    let mut headers = vec![
        Cell::from("  Problem"),
        Cell::from("Name"),
        Cell::from("Rating"),
        Cell::from("Year"),
    ];
    if app.config.show_problem_tags {
        headers.push(Cell::from("Tags"));
    }
    headers.push(Cell::from("Why"));
    let header = Row::new(headers).style(t.header_style());

    let visible = (area.height.saturating_sub(4)) as usize;
    let start = if app.practice_selected >= visible {
        app.practice_selected - visible + 1
    } else {
        0
    };

    let rows: Vec<Row> = report
        .recs
        .iter()
        .enumerate()
        .skip(start)
        .take(visible.max(1))
        .map(|(i, rec)| {
            let p = &rec.problem;
            let selected = i == app.practice_selected;
            let row_style = if selected {
                t.selection()
            } else {
                Style::default().fg(t.fg)
            };
            let marker = if selected { "▸" } else { " " };
            let why = display_why(&rec.reasons, app.config.show_problem_tags);
            let mut cells = vec![
                Cell::from(Line::from(vec![
                    Span::styled(format!(" {marker} "), Style::default().fg(t.accent)),
                    Span::styled(p.display_id().to_string(), Style::default().fg(t.dim)),
                ])),
                Cell::from(p.name.clone()),
                Cell::from(p.difficulty_label())
                    .style(Style::default().fg(t.rating_color(p.rating))),
                Cell::from(rec.year.map(|y| y.to_string()).unwrap_or_else(|| "—".into()))
                    .style(Style::default().fg(t.dim)),
            ];
            if app.config.show_problem_tags {
                cells.push(Cell::from(p.tags_label()).style(Style::default().fg(t.accent_dim)));
            }
            cells.push(Cell::from(why).style(Style::default().fg(t.dim)));
            Row::new(cells).style(row_style)
        })
        .collect();

    let mut widths = vec![
        Constraint::Length(11),
        Constraint::Min(18),
        Constraint::Length(7),
        Constraint::Length(6),
    ];
    if app.config.show_problem_tags {
        widths.push(Constraint::Min(12));
    }
    widths.push(Constraint::Min(24));

    frame.render_widget(Table::new(rows, widths).header(header).block(block), area);
}

fn display_why(reasons: &[String], show_problem_tags: bool) -> String {
    if show_problem_tags {
        return reasons.first().cloned().unwrap_or_default();
    }

    let generic = reasons.iter().find_map(|reason| {
        if reason.starts_with("unfinished:") {
            Some("upsolve an unfinished attempt")
        } else if reason.starts_with("new core topic for you:") {
            Some("explore a new topic")
        } else if reason.starts_with("weak topic ") {
            Some("improve on a weak topic")
        } else if reason.starts_with("rusty:") {
            Some("refresh a rusty topic")
        } else if reason.starts_with("stretch at ") {
            Some("stretch your abilities")
        } else if reason.starts_with("consolidate at ") {
            Some("reinforce familiar skills")
        } else if reason.starts_with("in your zone at ") {
            Some("practice at a suitable difficulty")
        } else {
            None
        }
    });

    generic.unwrap_or("practice this problem").to_string()
}

fn draw_help(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let total = app.practice.as_ref().map(|r| r.recs.len()).unwrap_or(0);
    let pos = if total > 0 {
        format!("  {}/{}  ", app.practice_selected + 1, total)
    } else {
        "  ".to_string()
    };
    let key = |k: &'static str| Span::styled(k, Style::default().fg(t.accent).add_modifier(Modifier::BOLD));
    let txt = |s: &'static str| Span::styled(s, Style::default().fg(t.dim));
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(pos, Style::default().fg(t.dim)),
            key("j/k "),
            txt("move  "),
            key("enter "),
            txt("solve  "),
            key("m "),
            txt("mode  "),
            key("p/P "),
            txt("platform  "),
            key("f "),
            txt("filters  "),
            key("y "),
            txt("recency  "),
            key("n "),
            txt("NOI weight  goal in Config"),
        ])),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::display_why;

    #[test]
    fn hidden_problem_tags_use_a_generic_reason() {
        let reasons = vec![
            "weak topic trees: your skill ≈1000 vs level 1300".to_string(),
            "stretch at 1400 (+100) vs your trees ≈1300".to_string(),
        ];

        assert_eq!(display_why(&reasons, false), "improve on a weak topic");
    }

    #[test]
    fn shown_problem_tags_keep_the_original_reason() {
        let reasons = vec!["weak topic trees: your skill ≈1000 vs level 1300".to_string()];

        assert_eq!(
            display_why(&reasons, true),
            "weak topic trees: your skill ≈1000 vs level 1300"
        );
    }
}
