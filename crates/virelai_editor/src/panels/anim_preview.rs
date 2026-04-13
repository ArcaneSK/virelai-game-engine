//! Animation preview panel.

use crate::state::EditorState;

/// Show the animation preview tab: sprite sheet settings, playback controls,
/// and a placeholder preview area.
pub fn show_anim_preview(ui: &mut egui::Ui, state: &mut EditorState) {
    ui.horizontal(|ui| {
        ui.label("Sprite sheet:");
        let mut path = state.anim_sheet_path.clone().unwrap_or_default();
        if ui.text_edit_singleline(&mut path).changed() {
            state.anim_sheet_path = if path.is_empty() { None } else { Some(path) };
        }
    });

    ui.horizontal(|ui| {
        ui.label("Cell size:");
        let mut w = state.anim_cell_width as f32;
        let mut h = state.anim_cell_height as f32;
        ui.add(egui::DragValue::new(&mut w).prefix("W: ").range(1.0..=1024.0));
        ui.add(egui::DragValue::new(&mut h).prefix("H: ").range(1.0..=1024.0));
        state.anim_cell_width = w as u32;
        state.anim_cell_height = h as u32;
    });

    ui.horizontal(|ui| {
        // Play/pause button.
        let label = if state.anim_playing { "Pause" } else { "Play" };
        if ui.button(label).clicked() {
            state.anim_playing = !state.anim_playing;
        }
        if ui.button("Reset").clicked() {
            state.anim_current_frame = 0;
            state.anim_elapsed = 0.0;
        }

        ui.label("FPS:");
        ui.add(
            egui::Slider::new(&mut state.anim_frame_rate, 1.0..=60.0)
                .step_by(1.0),
        );
    });

    ui.label(format!("Frame: {}", state.anim_current_frame));

    ui.separator();

    // Preview area: colored rectangle placeholder showing the current "frame".
    let preview_size = egui::vec2(
        state.anim_cell_width as f32,
        state.anim_cell_height as f32,
    );
    let (response, painter) = ui.allocate_painter(
        egui::vec2(preview_size.x.max(64.0), preview_size.y.max(64.0)),
        egui::Sense::hover(),
    );
    let rect = response.rect;

    // Draw a colored rect that changes color per frame to simulate animation.
    let frame = state.anim_current_frame;
    let hue = (frame as f32 * 0.1) % 1.0;
    let color = egui::ecolor::Hsva::new(hue, 0.6, 0.8, 1.0);
    let cell_rect = egui::Rect::from_min_size(
        rect.min,
        egui::vec2(
            (state.anim_cell_width as f32).min(rect.width()),
            (state.anim_cell_height as f32).min(rect.height()),
        ),
    );
    painter.rect_filled(cell_rect, 2.0, color);
    painter.rect_stroke(
        cell_rect,
        2.0,
        egui::Stroke::new(1.0, egui::Color32::WHITE),
        egui::StrokeKind::Outside,
    );
    painter.text(
        cell_rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("F{frame}"),
        egui::FontId::proportional(14.0),
        egui::Color32::WHITE,
    );

    // Advance animation if playing (use dt from egui).
    if state.anim_playing {
        let dt = ui.input(|i| i.stable_dt);
        state.anim_elapsed += dt;
        let frame_duration = 1.0 / state.anim_frame_rate;
        if state.anim_elapsed >= frame_duration {
            state.anim_elapsed -= frame_duration;
            state.anim_current_frame += 1;
        }
        ui.ctx().request_repaint();
    }
}
