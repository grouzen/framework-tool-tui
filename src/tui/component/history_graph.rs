use std::collections::VecDeque;

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

const HISTORY_SIZE: usize = 200;
const BRAILLE_UP: [&str; 9] = [" ", "⡀", "⣀", "⣄", "⣤", "⣦", "⣶", "⣷", "⣿"];
const BRAILLE_DOWN: [&str; 9] = [" ", "⠁", "⠉", "⠋", "⠛", "⠟", "⠿", "⡿", "⣿"];
const STEPS_PER_CELL: u32 = 8;
const LOW_SAMPLES_TO_SHRINK: u8 = 5;

pub(super) struct HistoryGraph {
    samples: VecDeque<Option<u32>>,
    scale_floor: u32,
    scale_step: u32,
    upper_bound: u32,
    low_samples: u8,
    low_peak: u32,
}

impl HistoryGraph {
    pub(super) fn new(scale_floor: u32, scale_step: u32) -> Self {
        Self {
            samples: VecDeque::with_capacity(HISTORY_SIZE),
            scale_floor,
            scale_step,
            upper_bound: scale_floor,
            low_samples: 0,
            low_peak: 0,
        }
    }

    pub(super) fn push(&mut self, sample: Option<u32>) {
        if self.samples.len() == HISTORY_SIZE {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);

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
        let rounded = (u64::from(peak) * 6).div_ceil(5 * step) * step;
        self.upper_bound = (rounded.min(u64::from(u32::MAX)) as u32).max(self.scale_floor);
        self.reset_low_samples();
    }

    fn reset_low_samples(&mut self) {
        self.low_samples = 0;
        self.low_peak = 0;
    }

    pub(super) fn bars(&self, color: Color) -> Bars<'_> {
        Bars {
            graph: self,
            color,
            mirrored: false,
        }
    }
}

pub(super) struct Bars<'a> {
    graph: &'a HistoryGraph,
    color: Color,
    mirrored: bool,
}

impl Bars<'_> {
    pub(super) fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }
}

impl Widget for Bars<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let glyphs = if self.mirrored {
            BRAILLE_DOWN
        } else {
            BRAILLE_UP
        };
        let max = u64::from(self.graph.upper_bound);
        let max_steps = u32::from(area.height) * STEPS_PER_CELL;

        for (x, sample) in (area.left()..area.right())
            .rev()
            .zip(self.graph.samples.iter().rev())
        {
            let Some(sample) = sample else { continue };
            let scaled = u64::from((*sample).min(self.graph.upper_bound)) * u64::from(max_steps);
            let mut steps = ((scaled + max / 2) / max) as u32;

            for offset in 0..area.height {
                if steps == 0 {
                    break;
                }

                let y = if self.mirrored {
                    area.top() + offset
                } else {
                    area.bottom() - 1 - offset
                };
                let fill = steps.min(STEPS_PER_CELL);
                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.set_symbol(glyphs[fill as usize]).set_fg(self.color);
                }
                steps -= fill;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        graph.bars(Color::Red).render(area, &mut buf);

        let symbols: Vec<_> = (0..area.width).map(|x| buf[(x, 0)].symbol()).collect();
        assert_eq!(symbols, ["⣿", "⣶", "⣷", "⣶", "⣶", "⣶"]);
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

        graph.bars(Color::Red).mirrored().render(area, &mut buf);

        assert_eq!(buf[(1, 0)].symbol(), "⠋");
        assert_eq!(buf[(1, 0)].fg, Color::Red);
        assert_eq!(buf[(1, 0)].bg, Color::Black);
        assert_eq!(buf[(1, 1)].symbol(), " ");
        assert_eq!(buf[(0, 0)].symbol(), " ");
    }
}
