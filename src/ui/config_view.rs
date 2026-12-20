use ratatui::prelude::*;
use ratatui::widgets::*;

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App, area: Rect) {
    let t = &app.theme;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(3), Constraint::Length(1)])
        .split(area);

    let block = t.panel("Configuration");
    let inner = block.inner(chunks[0]);
    frame.render_widget(block, chunks[0]);

    let fields = app.config_fields();
    let mut lines: Vec<Line> = vec![Line::from("")];

    for (i, (label, value)) in fields.iter().enumerate() {
        let is_selected = i == app.config_selected;
        let display_value = if app.config_editing && is_selected {
            format!("{}_", app.config_edit_buf)
        } else if value.is_empty() {
            "(not set)".to_string()
        } else {
            value.clone()
        };

        let pointer = if is_selected { "▸ " } else { "  " };
        let label_style = if is_selected {
            Style::default().fg(t.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(t.fg)
        };
        let value_style = if value.is_empty() && !(app.config_editing && is_selected) {
            Style::default().fg(t.dim)
        } else {
            Style::default().fg(t.accent_dim)
        };

        lines.push(Line::from(vec![
            Span::styled(format!("  {pointer}"), Style::default().fg(t.accent)),
            Span::styled(format!("{label:<22}"), label_style),
            Span::styled(display_value, value_style),
        ]));
        lines.push(Line::from(""));
    }

    let selected_line = (app.config_selected * 2 + 1) as u16;
    let scroll = selected_line
        .saturating_add(1)
        .saturating_sub(inner.height)
        .min((fields.len() * 2 + 1).saturating_sub(inner.height as usize) as u16);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), inner);

    // Theme preview swatch row.
    let preview_block = t.panel("Theme Preview");
    let preview_inner = preview_block.inner(chunks[1]);
    frame.render_widget(preview_block, chunks[1]);

    let swatch = Paragraph::new(Line::from(vec![
        Span::raw(" "),
        Span::styled("████ ", Style::default().fg(t.accent)),
        Span::styled("████ ", Style::default().fg(t.accent_dim)),
        Span::styled("████ ", Style::default().fg(t.success)),
        Span::styled("████ ", Style::default().fg(t.warning)),
        Span::styled("████ ", Style::default().fg(t.danger)),
        Span::styled(format!("  {}", app.config.theme), Style::default().fg(t.dim)),
    ]));
    frame.render_widget(swatch, preview_inner);

    let key = |k: &'static str| Span::styled(k, Style::default().fg(t.accent).add_modifier(Modifier::BOLD));
    let lbl = |l: &'static str| Span::styled(l, Style::default().fg(t.dim));
    let help = Paragraph::new(Line::from(vec![
        Span::raw(" "),
        key("j/k"),
        lbl(" select  "),
        key("enter"),
        lbl(" edit / pick / toggle  "),
        key("S"),
        lbl(" setup  "),
        key("L"),
        lbl(" connect CSES  "),
        key("esc"),
        lbl(" cancel  Offset over mode target; ignored by Refresh/Upsolve/Plan"),
    ]));
    frame.render_widget(help, chunks[2]);
}
