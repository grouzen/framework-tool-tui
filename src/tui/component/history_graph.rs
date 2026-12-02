use std::collections::VecDeque;

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

const HISTORY_SIZE: usize = 200;
const BRAILLE_UP: [&str; 9] = [" ", "⡀", "⣀", "⣄", "⣤", "⣦", "⣶", "⣷", "⣿"];
const BRAILLE_DOWN: [&str; 9] = [" ", "⠁", "⠉", "⠋", "⠛", "⠟", "⠿", "⡿", "⣿"];
const STEPS_PER_CELL: u32 = 8;

pub(super) struct HistoryGraph {
    samples: VecDeque<Option<u32>>,
    max: u32,
}

impl HistoryGraph {
    pub(super) fn new(max: u32) -> Self {
        Self {
            samples: VecDeque::with_capacity(HISTORY_SIZE),
            max,
        }
    }

    pub(super) fn push(&mut self, sample: Option<u32>) {
        if self.samples.len() == HISTORY_SIZE {
            self.samples.pop_front();
        }
        self.samples.push_back(sample);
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
        let max_steps = u32::from(area.height) * STEPS_PER_CELL;
        for (x, sample) in (area.left()..area.right())
            .rev()
            .zip(self.graph.samples.iter().rev())
        {
            let Some(sample) = sample else { continue };
            let max = u64::from(self.graph.max);
            let scaled = u64::from((*sample).min(self.graph.max)) * u64::from(max_steps);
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
    fn shows_raw_samples_and_gaps_in_the_newest_columns() {
        let mut graph = HistoryGraph::new(8);
        for sample in [Some(1), Some(2), Some(20), None, Some(2)] {
            graph.push(sample);
        }
        let area = Rect::new(0, 0, 4, 1);
        let mut buf = Buffer::empty(area);

        graph.bars(Color::Red).render(area, &mut buf);

        let symbols: Vec<_> = (0..area.width).map(|x| buf[(x, 0)].symbol()).collect();
        assert_eq!(symbols, ["⣀", "⣿", " ", "⣀"]);
    }

    #[test]
    fn mirrors_partial_bars_and_leaves_unused_columns_blank() {
        let mut graph = HistoryGraph::new(16);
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
