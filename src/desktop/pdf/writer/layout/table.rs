use crate::core::omni::document::desktop::layout;

use super::flow::{Face, Flow, NORMAL, RIGHT, Style, measure, width};

pub(super) fn draw(
    flow: &mut Flow,
    headers: &[String],
    rows: &[Vec<String>],
    x: f32,
) -> Result<(), char> {
    if headers.is_empty() {
        return Ok(());
    }
    if headers.len() > 12 {
        return wide_table(flow, headers, rows, x);
    }
    let style = Style {
        size: 8.5,
        ..NORMAL
    };
    let header = Style {
        face: Face::Bold,
        ..style
    };
    let widths = layout::column_widths(headers, rows, RIGHT - x, 14.0, |text| measure(text, style));
    let heading_lines = wrapped(headers, &widths, header);
    let header_height = line_count(&heading_lines);
    flow.reserve((header_height + 1) as f32 * 13.0);
    row(flow, &heading_lines, &widths, x, header, "0.81 0.87 0.95")?;
    for (i, cells) in rows.iter().enumerate() {
        let cells = (0..headers.len())
            .map(|i| cells.get(i).cloned().unwrap_or_default())
            .collect::<Vec<_>>();
        let tint = if i % 2 == 0 {
            "0.94 0.96 0.98"
        } else {
            "0.98 0.98 0.99"
        };
        let lines = wrapped(&cells, &widths, style);
        let height = line_count(&lines);
        for offset in 0..height {
            let page = flow.pages.len();
            flow.reserve(13.0);
            if flow.pages.len() != page && header_height <= 8 {
                row(flow, &heading_lines, &widths, x, header, "0.81 0.87 0.95")?;
            }
            row_line(flow, &lines, &widths, x, style, tint, offset)?;
        }
    }
    flow.gap(8.0);
    Ok(())
}

fn wide_table(
    flow: &mut Flow,
    headers: &[String],
    rows: &[Vec<String>],
    x: f32,
) -> Result<(), char> {
    let style = Style {
        size: 8.5,
        ..NORMAL
    };
    for cells in rows {
        for (k, v) in headers.iter().zip(cells) {
            for line in wrap(&format!("{k}: {v}"), RIGHT - x, style) {
                flow.reserve(13.0);
                flow.put(x, flow.y - 9.0, &line, style)?;
                flow.gap(13.0);
            }
        }
        flow.gap(5.0);
    }
    Ok(())
}

fn wrapped(cells: &[String], widths: &[f32], style: Style) -> Vec<Vec<String>> {
    cells
        .iter()
        .zip(widths)
        .map(|(cell, col)| wrap(cell, *col - 12.0, style))
        .collect()
}

fn line_count(lines: &[Vec<String>]) -> usize {
    lines.iter().map(Vec::len).max().unwrap_or(1)
}

fn row(
    flow: &mut Flow,
    lines: &[Vec<String>],
    widths: &[f32],
    x: f32,
    style: Style,
    tint: &str,
) -> Result<(), char> {
    for i in 0..line_count(lines) {
        flow.reserve(13.0);
        row_line(flow, lines, widths, x, style, tint, i)?;
    }
    Ok(())
}

fn row_line(
    flow: &mut Flow,
    lines: &[Vec<String>],
    widths: &[f32],
    x: f32,
    style: Style,
    tint: &str,
    i: usize,
) -> Result<(), char> {
    let y = flow.y;
    let mut left = x;
    for (cell, col) in lines.iter().zip(widths) {
        flow.rect(left, y, *col - 0.6, 12.6, tint);
        if let Some(text) = cell.get(i) {
            flow.put(left + 6.0, y - 9.5, text, style)?;
        }
        left += col;
    }
    flow.gap(13.0);
    Ok(())
}

fn wrap(text: &str, max: f32, style: Style) -> Vec<String> {
    layout::wrap_words(
        text,
        max,
        3.0,
        |ch| width(ch, style.face, style.size),
        |text| measure(text, style),
    )
}
