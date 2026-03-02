
use color_eyre::Result;
use ratatui::{
    buffer::Buffer,
    crossterm::{
        event::{
            read, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
            EnableFocusChange, EnableMouseCapture, Event, KeyEventKind, KeyCode
        },
        execute,
    },
    layout::{
        Alignment,
        Constraint::{self, Fill, Length, Max, Min, Percentage, Ratio},
        Flex, Layout, Rect,
    },
    style::{palette::tailwind, Color, Modifier, Style, Stylize},
    symbols::{self, line},
    text::{Line, Text},
    widgets::{
        Block, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Tabs,
        Widget,
    },
    DefaultTerminal,
};
use log::{ trace, debug, info, warn, error };
use super::state::SappsState;
use crate::placeholders;


// ? These keychars assume keyboard layout is EN_US and should be labeled as such, prolly.
// ? Do we want to maybe use a more sophisticated key/label system with layouts for other langs?
// TODO: Read doc lines above and make a decision.
const KEYCHAR_QUIT: char = 'q';
const KEYCHAR_HELP: char = 'h';
const KEYCHAR_LIKEVIM_LEFT: char = 'h';
const KEYCHAR_LIKEVIM_DOWN: char = 'j';
const KEYCHAR_LIKEVIM_UP: char = 'k';
const KEYCHAR_LIKEVIM_RIGHT: char = 'l';


pub fn tui() -> Result<()> {

    debug!("Starting tui application");
    color_eyre::install();
    let mut terminal = ratatui::init();
    let app_result = TuiApp::default().run(terminal);
    debug!("Exiting tui application");
    debug!("Calling ratatui::restore()");
    ratatui::restore();
    app_result

}

#[derive(Default)]
struct TuiApp {

    state_sapps: SappsState,
    state_tui: StateTui,

    // UI state (previously missing)
    selected_tab: SelectedTab,
    spacing: u16,
    scroll_offset: u16,

}

impl TuiApp {

    fn run(&mut self, mut terminal: DefaultTerminal) -> Result<()> {

        execute!(
            std::io::stdout(),
            EnableBracketedPaste,
            EnableFocusChange,
            EnableMouseCapture
        )?;
        while self.state_tui.is_running() {
            terminal.draw(
                |frame| frame.render_widget(&mut *self, frame.area())
            )?;
            self.handle_events()?;
        }
        execute!(
            std::io::stdout(),
            DisableBracketedPaste,
            DisableFocusChange,
            DisableMouseCapture
        )?;

        Ok(())

    }

    fn handle_events(&mut self) -> Result<()> {

        match read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Char(KEYCHAR_QUIT) | KeyCode::Esc => self.state_quit(),
                _ => (),
            },
            _ => {}
        }

        Ok(())

    }

    fn state_quit(&mut self) {
        self.state_tui = StateTui::Quit;
    }

    fn tabs(&self) -> impl Widget {
        let tab_titles = SelectedTab::iter().map(|t| t.to_tab_title()).collect::<Vec<&'static str>>();
        Tabs::new(tab_titles)
            .highlight_style(Modifier::REVERSED)
            .select(self.selected_tab.index())
            .divider(" ")
            .padding("", "")
    }

    /// a bar like `<----- 80 px (gap: 2 px)? ----->`
    fn axis(width: u16, spacing: u16) -> impl Widget {
        let width = width as usize;
        // only show gap when spacing is not zero
        let label = if spacing != 0 {
            format!("{width} px (gap: {spacing} px)")
        } else {
            format!("{width} px")
        };
        let bar_width = width.saturating_sub(2); // we want to `<` and `>` at the ends
        let width_bar = format!("<{label:-^bar_width$}>");
        Paragraph::new(width_bar.dark_gray()).centered()
    }

    #[allow(clippy::cast_possible_truncation)]
    fn render_demo(&mut self, area: Rect, buf: &mut Buffer) -> bool {
        // render demo content into a separate buffer so all examples fit we add an extra
        // area.height to make sure the last example is fully visible even when the scroll offset is
        // at the max
        let height = example_height();
        let demo_area = Rect::new(0, 0, area.width, height);
        let mut demo_buf = Buffer::empty(demo_area);

        let scrollbar_needed = self.scroll_offset != 0 || height > area.height;
        let content_area = if scrollbar_needed {
            Rect {
                width: demo_area.width - 1,
                ..demo_area
            }
        } else {
            demo_area
        };

        let mut spacing = self.spacing;
        self.selected_tab.render(content_area, &mut demo_buf, &mut spacing, &self.state_sapps);

        let visible_content = demo_buf
            .content
            .into_iter()
            .skip((area.width * self.scroll_offset) as usize)
            .take(area.area() as usize);
        for (i, cell) in visible_content.enumerate() {
            let x = i as u16 % area.width;
            let y = i as u16 / area.width;
            buf[(area.x + x, area.y + y)] = cell;
        }

        if scrollbar_needed {
            let area = area.intersection(buf.area);
            let mut state = ScrollbarState::new(max_scroll_offset() as usize)
                .position(self.scroll_offset as usize);
            Scrollbar::new(ScrollbarOrientation::VerticalRight).render(area, buf, &mut state);
        }
        scrollbar_needed
    }

}

impl Widget for &mut TuiApp {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([Length(3), Length(1), Fill(0)]);
        let [tabs, axis, demo] = layout.areas(area);
        self.tabs().render(tabs, buf);
        let scroll_needed = self.render_demo(demo, buf);
        let axis_width = if scroll_needed {
            axis.width.saturating_sub(1)
        } else {
            axis.width
        };
        TuiApp::axis(axis_width, self.spacing).render(axis, buf);
    }
}

// -- Minimal supporting types and helpers to satisfy compile-time usages

#[repr(usize)]
#[derive(Copy, Clone, Debug, Default)]
enum SelectedTab {
    #[default]
    Overview = 0,
    Apps = 1,
    Machines = 2,
}

impl SelectedTab {

    fn iter() -> impl Iterator<Item = SelectedTab> {
        [SelectedTab::Overview, SelectedTab::Apps, SelectedTab::Machines]
            .into_iter()
    }

    fn to_tab_title(&self) -> &'static str {
        match self {
            SelectedTab::Overview => "Overview",
            SelectedTab::Apps => "Apps",
            SelectedTab::Machines => "Machines",
        }
    }

    fn index(&self) -> usize {
        *self as usize
    }

    fn render(&self, area: Rect, buf: &mut Buffer, _spacing: &mut u16, state: &SappsState) {
        match self {
            SelectedTab::Overview => {
                let mut lines = Vec::new();
                lines.push(format!("Overview"));
                lines.push(format!("Apps: {}", state.apps().count_apps()));
                lines.push(format!("Machines: {}", state.machines().count_machines()));
                lines.push(String::new());

                for (id, name) in state.apps().store.app_names().into_iter().take(10) {
                    lines.push(format!("• {} {}", id, name));
                }

                lines.push(String::new());

                // for (host, alias) in state.machine_summaries().into_iter().take(10) {
                //     if let Some(a) = alias {
                //         lines.push(format!("• {} ({})", host, a));
                //     } else {
                //         lines.push(format!("• {}", host));
                //     }
                // }

                Paragraph::new(Text::from(lines.join("\n"))).render(area, buf);
            }

            SelectedTab::Apps => {
                let names = state.apps().store.app_names();
                let content = if names.is_empty() {
                    "No applications available".to_string()
                } else {
                    names.into_iter().map(|n| format!("• {}", n.1)).collect::<Vec<_>>().join("\n")
                };
                Paragraph::new(Text::from(content)).render(area, buf);
            }

            SelectedTab::Machines => {
                let rows = state.machines().network();
                let content = if rows.is_empty() {
                    "No machines found".to_string()
                } else {
                    rows.into_iter()
                        .map(|managed_machine| managed_machine.description().clone().unwrap_or("...".to_string())) // TODO: Consider writing a type guard that protects mutation from managade_machine, yet without need for borrow-clone-unwrap
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                Paragraph::new(Text::from(content)).render(area, buf);
            }
        }
    }
}

fn example_height() -> u16 {
    24
}

fn max_scroll_offset() -> u16 {
    0
}

#[derive(Default)]
enum StateTui {

    /// Initial sapps setup view.
    Setup,

    /// Main view with list of applications and machines.
    MainView,

    /// View showing details of a selected application.
    AppDetails { app_id: String },

    /// View showing details of a selected machine.
    MachineDetails { machine_id: String },

    /// View for overseeing and managing the p2p network.
    MyNetwork {},

    /// Waiting for an operation to complete.
    #[default]
    Disposition,

    Quit,

}

impl StateTui {
    
    fn is_running(&self) -> bool {
        !matches!(self, StateTui::Quit)
    }

}
