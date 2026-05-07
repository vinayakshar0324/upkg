use std::collections::BTreeMap;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, List, ListItem, Paragraph, Row, Table, TableState, Wrap,
};
use ratatui::{DefaultTerminal, Frame};
use tokio::sync::mpsc;

use crate::managers::{Inventory, collect_packages, instantiate_managers};
use crate::models::{DetectedManager, ManagerKind, Package, SystemInfo};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum InputMode {
    Normal,
    Search,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum SortField {
    Name,
    Version,
    Manager,
}

impl SortField {
    const fn next(self) -> Self {
        match self {
            Self::Name => Self::Version,
            Self::Version => Self::Manager,
            Self::Manager => Self::Name,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Version => "version",
            Self::Manager => "manager",
        }
    }
}

enum LoadEvent {
    Loaded(Inventory),
}

pub async fn run(system: SystemInfo, detected_managers: Vec<DetectedManager>) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = ratatui::init();

    let result = run_app(&mut terminal, system, detected_managers).await;

    ratatui::restore();
    execute!(std::io::stdout(), LeaveAlternateScreen)?;
    disable_raw_mode()?;

    result
}

async fn run_app(
    terminal: &mut DefaultTerminal,
    system: SystemInfo,
    detected_managers: Vec<DetectedManager>,
) -> Result<()> {
    let adapters = instantiate_managers(&detected_managers);
    let (tx, mut rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let inventory = collect_packages(&adapters, None).await;
        let _ = tx.send(LoadEvent::Loaded(inventory));
    });

    let mut app = App::new(system, detected_managers);

    loop {
        while let Ok(message) = rx.try_recv() {
            app.apply_load_event(message);
        }

        terminal.draw(|frame| app.render(frame))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if app.handle_key(key) {
                    break;
                }
            }
        }
    }

    Ok(())
}

struct App {
    system: SystemInfo,
    detected_managers: Vec<DetectedManager>,
    packages: Vec<Package>,
    visible_indices: Vec<usize>,
    warnings: Vec<String>,
    input_mode: InputMode,
    sort_field: SortField,
    descending: bool,
    search_query: String,
    manager_filter: Option<ManagerKind>,
    table_state: TableState,
    loading: bool,
}

impl App {
    fn new(system: SystemInfo, detected_managers: Vec<DetectedManager>) -> Self {
        let mut table_state = TableState::default();
        table_state.select(Some(0));

        Self {
            system,
            detected_managers,
            packages: Vec::new(),
            visible_indices: Vec::new(),
            warnings: Vec::new(),
            input_mode: InputMode::Normal,
            sort_field: SortField::Name,
            descending: false,
            search_query: String::new(),
            manager_filter: None,
            table_state,
            loading: true,
        }
    }

    fn apply_load_event(&mut self, event: LoadEvent) {
        match event {
            LoadEvent::Loaded(inventory) => {
                self.loading = false;
                self.packages = inventory.packages;
                self.warnings = inventory.warnings;
                self.refresh_visible();
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if self.input_mode == InputMode::Search {
            return self.handle_search_input(key);
        }

        match key.code {
            KeyCode::Char('q') => true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => true,
            KeyCode::Down | KeyCode::Char('j') => {
                self.select_next();
                false
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.select_previous();
                false
            }
            KeyCode::Char('/') => {
                self.input_mode = InputMode::Search;
                false
            }
            KeyCode::Char('s') => {
                self.sort_field = self.sort_field.next();
                self.refresh_visible();
                false
            }
            KeyCode::Char('r') => {
                self.descending = !self.descending;
                self.refresh_visible();
                false
            }
            KeyCode::Char('m') => {
                self.cycle_manager_filter();
                false
            }
            KeyCode::Esc => {
                self.search_query.clear();
                self.refresh_visible();
                false
            }
            _ => false,
        }
    }

    fn handle_search_input(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Esc | KeyCode::Enter => {
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.refresh_visible();
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.refresh_visible();
            }
            _ => {}
        }

        false
    }

    fn refresh_visible(&mut self) {
        self.visible_indices = self
            .packages
            .iter()
            .enumerate()
            .filter(|(_, package)| self.matches_filter(package))
            .map(|(index, _)| index)
            .collect();

        self.visible_indices.sort_by(|left, right| {
            let left = &self.packages[*left];
            let right = &self.packages[*right];

            let ordering = match self.sort_field {
                SortField::Name => left.name.cmp(&right.name),
                SortField::Version => left.version.cmp(&right.version),
                SortField::Manager => left.manager.cmp(&right.manager),
            }
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.version.cmp(&right.version));

            if self.descending {
                ordering.reverse()
            } else {
                ordering
            }
        });

        let selected = self
            .table_state
            .selected()
            .unwrap_or(0)
            .min(self.visible_indices.len().saturating_sub(1));
        self.table_state.select(if self.visible_indices.is_empty() {
            None
        } else {
            Some(selected)
        });
    }

    fn matches_filter(&self, package: &Package) -> bool {
        let manager_matches = self
            .manager_filter
            .is_none_or(|filter| package.manager == filter.to_string());
        let needle = self.search_query.trim().to_ascii_lowercase();
        let search_matches = needle.is_empty()
            || package.name.to_ascii_lowercase().contains(&needle)
            || package.version.to_ascii_lowercase().contains(&needle)
            || package
                .description
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .contains(&needle);

        manager_matches && search_matches
    }

    fn select_next(&mut self) {
        if self.visible_indices.is_empty() {
            return;
        }

        let next = match self.table_state.selected() {
            Some(index) if index + 1 < self.visible_indices.len() => index + 1,
            _ => self.visible_indices.len() - 1,
        };
        self.table_state.select(Some(next));
    }

    fn select_previous(&mut self) {
        if self.visible_indices.is_empty() {
            return;
        }

        let previous = match self.table_state.selected() {
            Some(index) if index > 0 => index - 1,
            _ => 0,
        };
        self.table_state.select(Some(previous));
    }

    fn cycle_manager_filter(&mut self) {
        let mut options = self
            .detected_managers
            .iter()
            .map(|manager| manager.kind)
            .collect::<Vec<_>>();
        options.sort_by_key(|kind| kind.as_str());
        options.dedup();

        self.manager_filter = match self.manager_filter {
            None => options.first().copied(),
            Some(active) => {
                let position = options.iter().position(|kind| *kind == active);
                position
                    .and_then(|index| options.get(index + 1).copied())
                    .or(None)
            }
        };

        self.refresh_visible();
    }

    fn selected_package(&self) -> Option<&Package> {
        let index = self.table_state.selected()?;
        let package_index = *self.visible_indices.get(index)?;
        self.packages.get(package_index)
    }

    fn render(&mut self, frame: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(2)])
            .split(frame.area());

        let (sidebar_area, table_area, details_area) = if chunks[0].width >= 120 {
            let sections = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(28),
                    Constraint::Min(60),
                    Constraint::Length(34),
                ])
                .split(chunks[0]);
            (sections[0], sections[1], sections[2])
        } else {
            let horizontal = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Length(28), Constraint::Min(50)])
                .split(chunks[0]);
            let stack = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(12), Constraint::Length(12)])
                .split(horizontal[1]);
            (horizontal[0], stack[0], stack[1])
        };

        self.render_sidebar(frame, sidebar_area);
        self.render_table(frame, table_area);
        self.render_details(frame, details_area);
        self.render_status(frame, chunks[1]);
    }

    fn render_sidebar(&self, frame: &mut Frame, area: Rect) {
        let mut counts = BTreeMap::new();
        for package in &self.packages {
            *counts.entry(package.manager.clone()).or_insert(0usize) += 1;
        }

        let mut items = vec![
            ListItem::new(Line::from(vec![
                Span::styled("OS: ", Style::default().fg(Color::Cyan)),
                Span::raw(self.system.os.to_string()),
            ])),
            ListItem::new(Line::from(vec![
                Span::styled("Distro: ", Style::default().fg(Color::Cyan)),
                Span::raw(self.system.distro.as_deref().unwrap_or("unknown")),
            ])),
            ListItem::new(Line::from(vec![
                Span::styled("Version: ", Style::default().fg(Color::Cyan)),
                Span::raw(self.system.version.as_deref().unwrap_or("unknown")),
            ])),
            ListItem::new(Line::from(vec![
                Span::styled("Arch: ", Style::default().fg(Color::Cyan)),
                Span::raw(self.system.arch.as_str()),
            ])),
            ListItem::new(Line::from("")),
            ListItem::new(Span::styled(
                "Managers",
                Style::default().add_modifier(Modifier::BOLD),
            )),
        ];

        if self.detected_managers.is_empty() {
            items.push(ListItem::new("  none detected"));
        } else {
            for manager in &self.detected_managers {
                let count = counts.get(manager.name()).copied().unwrap_or(0);
                items.push(ListItem::new(format!("  {} ({count})", manager.name())));
            }
        }

        let sidebar = List::new(items).block(
            Block::default()
                .title("System")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

        frame.render_widget(sidebar, area);
    }

    fn render_table(&mut self, frame: &mut Frame, area: Rect) {
        let header = Row::new(vec![
            Cell::from("Name"),
            Cell::from("Version"),
            Cell::from("Manager"),
            Cell::from("Arch"),
        ])
        .style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );

        let rows = self.visible_indices.iter().map(|index| {
            let package = &self.packages[*index];
            Row::new(vec![
                Cell::from(package.name.as_str()),
                Cell::from(package.version.as_str()),
                Cell::from(package.manager.as_str()),
                Cell::from(package.arch.as_deref().unwrap_or("-")),
            ])
        });

        let title = if self.loading {
            "Packages (loading)"
        } else {
            "Packages"
        };

        let table = Table::new(
            rows,
            [
                Constraint::Percentage(34),
                Constraint::Percentage(28),
                Constraint::Percentage(18),
                Constraint::Percentage(20),
            ],
        )
        .header(header)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .row_highlight_style(Style::default().bg(Color::DarkGray))
        .highlight_symbol(">> ");

        frame.render_stateful_widget(table, area, &mut self.table_state);

        if !self.loading && self.visible_indices.is_empty() {
            let empty = Paragraph::new("No packages match the current filters.")
                .style(Style::default().fg(Color::DarkGray))
                .block(Block::default());
            frame.render_widget(Clear, area);
            frame.render_widget(empty, centered_rect(area, 1, 1));
        }
    }

    fn render_details(&self, frame: &mut Frame, area: Rect) {
        let package = self.selected_package();
        let mut lines = Vec::new();

        if let Some(package) = package {
            lines.push(Line::from(vec![
                Span::styled("Name: ", Style::default().fg(Color::Cyan)),
                Span::raw(package.name.as_str()),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Version: ", Style::default().fg(Color::Cyan)),
                Span::raw(package.version.as_str()),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Manager: ", Style::default().fg(Color::Cyan)),
                Span::raw(package.manager.as_str()),
            ]));
            lines.push(Line::from(vec![
                Span::styled("Arch: ", Style::default().fg(Color::Cyan)),
                Span::raw(package.arch.as_deref().unwrap_or("-")),
            ]));
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Description",
                Style::default().add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(
                package
                    .description
                    .as_deref()
                    .unwrap_or("No description available."),
            ));
        } else if self.loading {
            lines.push(Line::from("Loading package inventory..."));
        } else {
            lines.push(Line::from("No package selected."));
        }

        let details = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
            Block::default()
                .title("Details")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

        frame.render_widget(details, area);
    }

    fn render_status(&self, frame: &mut Frame, area: Rect) {
        let manager = self
            .manager_filter
            .map(|value| value.to_string())
            .unwrap_or_else(|| "all".to_string());
        let selected_manager = self
            .selected_package()
            .map(|package| package.manager.as_str())
            .unwrap_or("-");
        let hint = match self.input_mode {
            InputMode::Normal => "q quit | / search | m manager | s sort | r reverse",
            InputMode::Search => "search mode | Enter accept | Esc exit",
        };
        let warning = self.warnings.first().map(String::as_str).unwrap_or("ready");

        let content = Paragraph::new(Line::from(vec![
            Span::styled(hint, Style::default().fg(Color::Cyan)),
            Span::raw("  "),
            Span::raw(format!(
                "filter={manager} total={} current={} sort={}{}",
                self.visible_indices.len(),
                selected_manager,
                self.sort_field.label(),
                if self.descending { " desc" } else { " asc" }
            )),
            Span::raw("  "),
            Span::styled(
                format!("status={warning}"),
                Style::default().fg(Color::Yellow),
            ),
            if self.input_mode == InputMode::Search {
                Span::raw(format!("  /{}", self.search_query))
            } else {
                Span::raw("")
            },
        ]))
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

        frame.render_widget(content, area);
    }
}

fn centered_rect(area: Rect, horizontal_margin: u16, vertical_margin: u16) -> Rect {
    Rect {
        x: area.x.saturating_add(horizontal_margin),
        y: area.y.saturating_add(vertical_margin),
        width: area
            .width
            .saturating_sub(horizontal_margin.saturating_mul(2)),
        height: area
            .height
            .saturating_sub(vertical_margin.saturating_mul(2)),
    }
}
