use std::collections::VecDeque;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Span,
    widgets::Widget,
};

use crate::tui::{graph_style::GraphStyle, theme::GraphGradient};

const HISTORY_SIZE: usize = 200;
const MIN_HISTORY_COLUMNS: usize = 20;
const BRAILLE_UP: [&str; 9] = [" ", "⡀", "⣀", "⣄", "⣤", "⣦", "⣶", "⣷", "⣿"];
const BRAILLE_DOWN: [&str; 9] = [" ", "⠁", "⠉", "⠋", "⠛", "⠟", "⠿", "⡿", "⣿"];
const DOTS_UP: [&str; 4] = ["⣀", "⠤", "⠒", "⠉"];
const DOTS_DOWN: [&str; 4] = ["⠉", "⠒", "⠤", "⣀"];
const BLOCKS_UP: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
const STEPS_PER_CELL: u32 = 8;
const LOW_SAMPLES_TO_SHRINK: u8 = 5;

pub struct HistoryGraph {
    samples: VecDeque<Option<u32>>,
    scale_floor: u32,
    scale_step: u32,
    upper_bound: u32,
    low_samples: u8,
    low_peak: u32,
}

impl HistoryGraph {
    pub fn new(scale_floor: u32, scale_step: u32) -> Self {
        Self {
            samples: VecDeque::with_capacity(HISTORY_SIZE),
            scale_floor,
            scale_step,
            upper_bound: scale_floor,
            low_samples: 0,
            low_peak: 0,
        }
    }

    pub fn push(&mut self, sample: Option<u32>) {
        if self.samples.len() == HISTORY_SIZE {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
        self.update_scale(sample);
    }

    fn update_scale(&mut self, sample: Option<u32>) {
        // Expand immediately, but wait for sustained low readings before shrinking.
        match sample {
            Some(value) if value > self.upper_bound => self.rescale(value),
            Some(value) if u64::from(value) * 2 < u64::from(self.upper_bound) => {
                self.low_samples += 1;
                self.low_peak = self.low_peak.max(value);
                if self.low_samples == LOW_SAMPLES_TO_SHRINK {
                    self.rescale(self.low_peak);
                }
            }
            _ => self.reset_low_samples(),
        }
    }

    fn rescale(&mut self, peak: u32) {
        let step = u64::from(self.scale_step);
        // Add 20% headroom and round up to a multiple of the configured step.
        let peak_with_headroom = (u64::from(peak) * 6).div_ceil(5);
        let rounded = peak_with_headroom.div_ceil(step) * step;
        self.upper_bound = (rounded.min(u64::from(u32::MAX)) as u32).max(self.scale_floor);
        self.reset_low_samples();
    }

    fn reset_low_samples(&mut self) {
        self.low_samples = 0;
        self.low_peak = 0;
    }

    pub fn upper_bound(&self) -> u32 {
        self.upper_bound
    }

    // The widget borrows the samples so styling a draw does not copy or alter history.
    pub fn bars(&self, gradient: GraphGradient) -> Bars<'_> {
        Bars {
            graph: self,
            gradient,
            mirrored: false,
            style: GraphStyle::default(),
            scale_label: None,
            custom_label: None,
        }
    }
}

pub struct Bars<'a> {
    graph: &'a HistoryGraph,
    gradient: GraphGradient,
    mirrored: bool,
    style: GraphStyle,
    scale_label: Option<Span<'static>>,
    custom_label: Option<Span<'static>>,
}

impl Bars<'_> {
    pub fn with_style(mut self, style: GraphStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_scale_label(mut self, label: String, style: Style) -> Self {
        self.scale_label = Some(Span::styled(label, style.add_modifier(Modifier::DIM)));
        self
    }

    pub fn with_custom_label(mut self, label: String, style: Style) -> Self {
        self.custom_label = Some(Span::styled(label, style.add_modifier(Modifier::DIM)));
        self
    }

    fn row(&self, area: Rect, offset: u16) -> u16 {
        if self.mirrored {
            area.top() + offset
        } else {
            area.bottom() - 1 - offset
        }
    }

    fn draw_dot(&self, area: Rect, buf: &mut Buffer, x: u16, steps: u32, color: Color) {
        // Draw only the tip, with zero represented by a dot at the baseline.
        let tip = steps.saturating_sub(1);
        let row = (tip / STEPS_PER_CELL) as u16;
        let dot = (tip % STEPS_PER_CELL / 2) as usize;
        let glyphs = if self.mirrored { DOTS_DOWN } else { DOTS_UP };

        if let Some(cell) = buf.cell_mut((x, self.row(area, row))) {
            cell.set_symbol(glyphs[dot]).set_fg(color);
        }
    }

    pub fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }

    fn sample_steps(&self, sample: u32, height: u16) -> u32 {
        let upper_bound = u64::from(self.graph.upper_bound);
        let max_steps = u64::from(height) * u64::from(STEPS_PER_CELL);
        let scaled = u64::from(sample).min(upper_bound) * max_steps;
        ((scaled + upper_bound / 2) / upper_bound) as u32
    }

    fn sample_color(&self, sample: u32) -> Color {
        let upper_bound = self.graph.upper_bound;
        let percent = u64::from(sample.min(upper_bound)) * 100 / u64::from(upper_bound);
        self.color_at(percent as u8)
    }

    fn color_at(&self, percent: u8) -> Color {
        self.gradient.color_at(if self.style.uses_gradient() {
            percent
        } else {
            50
        })
    }

    fn draw_filled_column(
        &self,
        area: Rect,
        buf: &mut Buffer,
        x: u16,
        sample: u32,
        mut steps: u32,
    ) {
        let blocks = self.style.is_blocks();
        let glyphs = if blocks {
            BLOCKS_UP
        } else if self.mirrored {
            BRAILLE_DOWN
        } else {
            BRAILLE_UP
        };

        for offset in 0..area.height {
            if steps == 0 {
                break;
            }

            let fill = steps.min(STEPS_PER_CELL);
            let color = if area.height == 1 {
                self.sample_color(sample)
            } else {
                let percent = u32::from(offset) * 100 / u32::from(area.height - 1);
                self.color_at(percent as u8)
            };
            if let Some(cell) = buf.cell_mut((x, self.row(area, offset))) {
                if blocks && self.mirrored && fill < STEPS_PER_CELL {
                    // A lower block in the background color leaves the filled top visible.
                    let background = cell.bg;
                    cell.set_symbol(glyphs[(STEPS_PER_CELL - fill) as usize])
                        .set_fg(background)
                        .set_bg(color);
                } else {
                    cell.set_symbol(glyphs[fill as usize]).set_fg(color);
                }
            }
            steps -= fill;
        }
    }
}

impl Widget for Bars<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }

        for (x, sample) in (area.left()..area.right())
            .rev()
            .zip(self.graph.samples.iter().rev())
        {
            if let Some(sample) = sample {
                let steps = self.sample_steps(*sample, area.height);
                if self.style.is_dots() {
                    self.draw_dot(area, buf, x, steps, self.sample_color(*sample));
                } else {
                    self.draw_filled_column(area, buf, x, *sample, steps);
                }
            }
        }

        let y = if self.mirrored {
            area.bottom() - 1
        } else {
            area.top()
        };

        if let Some(label) = self.scale_label {
            if label.width() <= usize::from(area.width) {
                buf.set_span(area.left(), y, &label, area.width);
            }
        }
        if let Some(label) = self.custom_label {
            let width = label.width().saturating_add(1);
            if usize::from(area.width).saturating_sub(width) >= MIN_HISTORY_COLUMNS {
                let label_width = (width - 1) as u16;
                buf.set_span(area.right() - label_width, y, &label, label_width);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::theme::Theme;

    #[test]
    fn expands_immediately_and_shrinks_after_five_low_samples() {
        let mut graph = HistoryGraph::new(100, 50);
        graph.push(Some(3_000));
        assert_eq!(graph.upper_bound, 3_600);

        for sample in [400, 450, 400, 400] {
            graph.push(Some(sample));
        }
        assert_eq!(graph.upper_bound, 3_600);

        graph.push(Some(400));
        assert_eq!(graph.upper_bound, 550);

        let area = Rect::new(0, 0, 6, 1);
        let mut buf = Buffer::empty(area);
        graph
            .bars(Theme::framework().temperature_graph)
            .render(area, &mut buf);

        let symbols: Vec<_> = (0..area.width).map(|x| buf[(x, 0)].symbol()).collect();
        assert_eq!(symbols, ["⣿", "⣶", "⣷", "⣶", "⣶", "⣶"]);
        assert_eq!(buf[(0, 0)].fg, Color::Rgb(140, 62, 37));
        assert_eq!(buf[(5, 0)].fg, Color::Rgb(204, 90, 54));
    }

    #[test]
    fn missing_and_midrange_readings_break_the_low_streak() {
        let mut graph = HistoryGraph::new(100, 50);
        graph.push(Some(500));

        for interruption in [None, Some(300)] {
            for _ in 0..4 {
                graph.push(Some(10));
            }
            graph.push(interruption);
            assert_eq!(graph.upper_bound, 600);
        }

        for _ in 0..5 {
            graph.push(Some(10));
        }
        assert_eq!(graph.upper_bound, 100);
    }

    #[test]
    fn mirrors_partial_bars_and_leaves_unused_columns_blank() {
        let mut graph = HistoryGraph::new(16, 1);
        graph.push(Some(3));
        let area = Rect::new(0, 0, 2, 2);
        let mut buf = Buffer::empty(area);
        buf[(1, 0)].set_bg(Color::Black);

        graph
            .bars(Theme::framework().temperature_graph)
            .mirrored()
            .render(area, &mut buf);

        assert_eq!(buf[(1, 0)].symbol(), "⠋");
        assert_eq!(buf[(1, 0)].fg, Color::Rgb(255, 191, 170));
        assert_eq!(buf[(1, 0)].bg, Color::Black);
        assert_eq!(buf[(1, 1)].symbol(), " ");
        assert_eq!(buf[(0, 0)].symbol(), " ");
    }

    #[test]
    fn dots_draw_only_the_tips_and_keep_missing_columns_blank() {
        let mut graph = HistoryGraph::new(16, 1);
        for sample in [Some(0), None, Some(12)] {
            graph.push(sample);
        }
        let area = Rect::new(0, 0, 3, 2);
        let mut buf = Buffer::empty(area);

        graph
            .bars(Theme::framework().temperature_graph)
            .with_style(GraphStyle::Dots)
            .render(area, &mut buf);

        assert_eq!(buf[(0, 1)].symbol(), "⣀");
        assert_eq!(buf[(0, 1)].fg, Color::Rgb(255, 191, 170));
        assert_eq!(buf[(1, 1)].symbol(), " ");
        assert_eq!(buf[(2, 0)].symbol(), "⠤");
        assert_eq!(buf[(2, 0)].fg, Color::Rgb(198, 87, 52));
        assert_eq!(buf[(2, 1)].symbol(), " ");
    }

    #[test]
    fn filled_bars_shade_each_row_by_distance_from_the_baseline() {
        let mut graph = HistoryGraph::new(24, 1);
        graph.push(Some(13));
        graph.push(Some(24));
        let area = Rect::new(0, 0, 2, 3);

        for style in [GraphStyle::Braille, GraphStyle::Blocks] {
            let mut buf = Buffer::empty(area);
            graph
                .bars(Theme::framework().temperature_graph)
                .with_style(style)
                .render(area, &mut buf);

            assert_eq!(buf[(0, 0)].symbol(), " ");
            assert_ne!(buf[(0, 1)].symbol(), buf[(1, 1)].symbol());
            assert_eq!(buf[(0, 1)].fg, Color::Rgb(255, 112, 67));
            assert_eq!(buf[(1, 1)].fg, Color::Rgb(255, 112, 67));
            assert_eq!(buf[(1, 0)].fg, Color::Rgb(140, 62, 37));
            assert_eq!(buf[(1, 2)].fg, Color::Rgb(255, 191, 170));
        }
    }

    #[test]
    fn flat_styles_keep_their_glyphs_and_use_the_theme_midpoint() {
        let mut graph = HistoryGraph::new(24, 1);
        graph.push(Some(13));
        graph.push(Some(24));
        let area = Rect::new(0, 0, 2, 3);
        let palette = Theme::framework().temperature_graph;

        for (gradient, flat) in [
            (GraphStyle::Braille, GraphStyle::BrailleFlat),
            (GraphStyle::Dots, GraphStyle::DotsFlat),
            (GraphStyle::Blocks, GraphStyle::BlocksFlat),
        ] {
            let mut gradient_buf = Buffer::empty(area);
            let mut flat_buf = Buffer::empty(area);
            graph
                .bars(palette)
                .with_style(gradient)
                .render(area, &mut gradient_buf);
            graph
                .bars(palette)
                .with_style(flat)
                .render(area, &mut flat_buf);

            for (gradient_cell, flat_cell) in gradient_buf.content().iter().zip(flat_buf.content())
            {
                assert_eq!(flat_cell.symbol(), gradient_cell.symbol());
                if flat_cell.symbol() != " " {
                    assert_eq!(flat_cell.fg, Color::Rgb(255, 112, 67));
                }
            }
        }
    }

    #[test]
    fn solid_blocks_fill_downward_when_mirrored() {
        let mut graph = HistoryGraph::new(16, 1);
        graph.push(Some(10));
        let area = Rect::new(0, 0, 1, 2);
        let mut buf = Buffer::empty(area);
        buf[(0, 1)].set_bg(Color::Black);

        graph
            .bars(Theme::framework().temperature_graph)
            .with_style(GraphStyle::Blocks)
            .mirrored()
            .render(area, &mut buf);

        assert_eq!(buf[(0, 0)].symbol(), "█");
        assert_eq!(buf[(0, 0)].fg, Color::Rgb(255, 191, 170));
        assert_eq!(buf[(0, 1)].symbol(), "▆");
        assert_eq!(buf[(0, 1)].fg, Color::Black);
        assert_eq!(buf[(0, 1)].bg, Color::Rgb(140, 62, 37));

        let mut flat_buf = Buffer::empty(area);
        flat_buf[(0, 1)].set_bg(Color::Black);
        graph
            .bars(Theme::framework().temperature_graph)
            .with_style(GraphStyle::BlocksFlat)
            .mirrored()
            .render(area, &mut flat_buf);
        assert_eq!(flat_buf[(0, 1)].symbol(), "▆");
        assert_eq!(flat_buf[(0, 1)].fg, Color::Black);
        assert_eq!(flat_buf[(0, 1)].bg, Color::Rgb(255, 112, 67));
    }

    #[test]
    fn scale_label_overwrites_mirrored_blocks_only_when_it_fits() {
        let mut graph = HistoryGraph::new(16, 1);
        for _ in 0..4 {
            graph.push(Some(10));
        }
        let label_style = Style::new().fg(Color::White).bg(Color::Black);

        for width in [3, 4] {
            let area = Rect::new(2, 1, width, 2);
            let mut buf = Buffer::empty(area);
            graph
                .bars(Theme::framework().temperature_graph)
                .with_style(GraphStyle::Blocks)
                .mirrored()
                .with_scale_label("16 A".into(), label_style)
                .render(area, &mut buf);

            assert_eq!(buf[(2, 1)].symbol(), "█");
            if width == 4 {
                assert_eq!(buf[(2, 2)].symbol(), "1");
                assert_eq!(buf[(2, 2)].fg, Color::White);
                assert_eq!(buf[(2, 2)].bg, Color::Black);
                assert!(buf[(2, 2)].modifier.contains(Modifier::DIM));
                assert_eq!(buf[(5, 2)].symbol(), "A");
            } else {
                assert_eq!(buf[(2, 2)].symbol(), "▆");
                assert_eq!(buf[(2, 2)].bg, Color::Rgb(140, 62, 37));
            }
        }
    }
}
