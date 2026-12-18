//! Raw source view with line numbers and search highlighting.

use egui::{FontId, Key, Ui};

use super::search::SearchState;

/// Draws the source view. Returns `true` if the user copied a selection.
pub(super) fn show(
    ui: &mut Ui,
    text_content: &str,
    search: &mut SearchState,
    word_wrap: bool,
    base: f32,
    content_width: f32,
) -> bool {
    let line_number_color = ui.visuals().weak_text_color();
    let mut copy_toast = false;

    let font_id = FontId::new(base * 0.92, egui::FontFamily::Monospace);
    let total_lines = text_content.lines().count().max(1);
    let line_num_digits = format!("{}", total_lines).len().max(3);
    let digit_width = ui
        .fonts_mut(|f| f.glyph_width(&font_id, '0'))
        .max(base * 0.58);
    let gutter_width = (line_num_digits as f32 + 2.0) * digit_width;
    let code_width = (content_width - gutter_width).max(80.0);

    let max_line_len = text_content
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0);
    let max_text_width = (max_line_len as f32 + 4.0) * digit_width;
    let text_width = if word_wrap {
        code_width
    } else {
        max_text_width.max(code_width)
    };

    let start_pos = ui.cursor().min;

    let has_search = search.is_open && !search.matches_source.is_empty();
    let active_idx = search.active_index;
    let matches_source = if has_search {
        search.matches_source.clone()
    } else {
        Vec::new()
    };

    let match_bg = egui::Color32::from_rgba_unmultiplied(
        ui.visuals().warn_fg_color.r(),
        ui.visuals().warn_fg_color.g(),
        ui.visuals().warn_fg_color.b(),
        90,
    );
    let active_match_bg = egui::Color32::from_rgba_unmultiplied(
        ui.visuals().error_fg_color.r(),
        ui.visuals().error_fg_color.g(),
        ui.visuals().error_fg_color.b(),
        150,
    );

    ui.horizontal_top(|ui| {
        ui.add_space(gutter_width);

        let mut content = text_content;
        let layouter_font_id = font_id.clone();
        let mut layouter = move |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
            let max_w = if word_wrap { wrap_width } else { f32::INFINITY };
            let text = buf.as_str();
            let text_color = ui.visuals().text_color();

            let mut layout_job = egui::text::LayoutJob::default();
            layout_job.wrap.max_width = max_w;
            layout_job.keep_trailing_whitespace = true;

            if matches_source.is_empty() {
                layout_job.append(
                    text,
                    0.0,
                    egui::TextFormat::simple(layouter_font_id.clone(), text_color),
                );
            } else {
                let mut cursor = 0;
                for (i, r) in matches_source.iter().enumerate() {
                    let start = r.start.min(text.len());
                    let end = r.end.min(text.len());
                    if start < cursor {
                        continue;
                    }
                    if start > cursor {
                        layout_job.append(
                            &text[cursor..start],
                            0.0,
                            egui::TextFormat::simple(layouter_font_id.clone(), text_color),
                        );
                    }
                    let is_active = (i + 1) == active_idx;
                    let bg = if is_active { active_match_bg } else { match_bg };
                    layout_job.append(
                        &text[start..end],
                        0.0,
                        egui::TextFormat {
                            font_id: layouter_font_id.clone(),
                            color: text_color,
                            background: bg,
                            ..Default::default()
                        },
                    );
                    cursor = end;
                }
                if cursor < text.len() {
                    layout_job.append(
                        &text[cursor..text.len()],
                        0.0,
                        egui::TextFormat::simple(layouter_font_id.clone(), text_color),
                    );
                }
            }

            ui.fonts_mut(|f| f.layout_job(layout_job))
        };

        let output = if word_wrap {
            egui::TextEdit::multiline(&mut content)
                .id_salt("source_text_edit")
                .font(font_id.clone())
                .text_color(ui.visuals().text_color())
                .desired_width(text_width)
                .desired_rows(1)
                .frame(egui::Frame::NONE)
                .margin(egui::Margin::ZERO)
                .layouter(&mut layouter)
                .show(ui)
        } else {
            egui::ScrollArea::horizontal()
                .id_salt("source_hscroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::TextEdit::multiline(&mut content)
                        .id_salt("source_text_edit")
                        .font(font_id.clone())
                        .text_color(ui.visuals().text_color())
                        .desired_width(text_width)
                        .desired_rows(1)
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .layouter(&mut layouter)
                        .show(ui)
                })
                .inner
        };

        if search.should_scroll_source {
            if search.active_index > 0 && search.active_index <= search.matches_source.len() {
                let active_range = &search.matches_source[search.active_index - 1];
                let char_count = text_content
                    .get(..active_range.start.min(text_content.len()))
                    .map_or_else(|| text_content.chars().count(), |s| s.chars().count());
                let local_rect = output
                    .galley
                    .pos_from_cursor(egui::text::CCursor::new(char_count));
                let world_rect = local_rect.translate(output.galley_pos.to_vec2());
                ui.scroll_to_rect(world_rect, Some(egui::Align::Center));
            }
            search.should_scroll_source = false;
        }

        // Paint non-selectable line numbers aligned with each logical line
        let painter = ui.painter();
        let right_x = start_pos.x + gutter_width - (digit_width * 0.8);
        let mut line_num = 1;
        let mut is_new_line = true;

        for placed_row in &output.galley.rows {
            if is_new_line {
                let row_y = output.galley_pos.y + placed_row.pos.y;
                if ui.is_rect_visible(egui::Rect::from_min_size(
                    egui::pos2(start_pos.x, row_y),
                    egui::vec2(gutter_width, placed_row.size.y),
                )) {
                    painter.text(
                        egui::pos2(right_x, row_y),
                        egui::Align2::RIGHT_TOP,
                        line_num.to_string(),
                        font_id.clone(),
                        line_number_color,
                    );
                }
                line_num += 1;
            }
            is_new_line = placed_row.ends_with_newline;
        }

        // Handle Cmd/Ctrl+C copy of selected text
        if let Some(cursor_range) = output.cursor_range
            && !cursor_range.is_empty()
        {
            let copy_requested = ui.input(|i| {
                (i.modifiers.command_only() && i.key_pressed(Key::C))
                    || i.events.iter().any(|e| matches!(e, egui::Event::Copy))
            });
            if copy_requested {
                let selected_text = cursor_range.slice_str(text_content);
                if !selected_text.is_empty() {
                    ui.ctx().copy_text(selected_text.to_string());
                    copy_toast = true;
                }
            }
        }
    });

    copy_toast
}
