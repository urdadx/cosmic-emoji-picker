//! A small native emoji picker for COSMIC.
//!
//! Type to search, click an emoji (or press Enter for the first match) to copy
//! it to the clipboard. Esc closes the picker.

use cosmic_emoji_picker::emoji;

use cosmic::app::{Core, Settings, Task};
use cosmic::iced::keyboard::{key::Named, Key};
use cosmic::iced::{event, Event, Length, Size, Subscription};
use cosmic::widget;
use cosmic::{Application, ApplicationExt, Element};

use emoji::{Emoji, Recents};

const SEARCH_LIMIT: usize = 240;

/// Grid layout for the fixed-width window.
const COLUMNS: usize = 9;
const CELL: f32 = 38.0;

/// Always draw emoji with the colour font, never a monochrome fallback.
const EMOJI_FONT: cosmic::iced::Font = cosmic::iced::Font::with_name("Noto Color Emoji");

/// Category tabs: (label shown on the tab, group name in emoji-test.txt).
/// `None` is the Recent tab.
const CATEGORIES: &[(&str, Option<&str>)] = &[
    ("🕘\u{FE0F}", None),
    ("😀\u{FE0F}", Some("Smileys & Emotion")),
    ("👋\u{FE0F}", Some("People & Body")),
    ("🐻\u{FE0F}", Some("Animals & Nature")),
    ("🍔\u{FE0F}", Some("Food & Drink")),
    ("🚗\u{FE0F}", Some("Travel & Places")),
    ("⚽\u{FE0F}", Some("Activities")),
    ("💡\u{FE0F}", Some("Objects")),
    ("❤️", Some("Symbols")),
    ("🏁\u{FE0F}", Some("Flags")),
];

fn main() -> cosmic::iced::Result {
    let settings = Settings::default()
        .size(Size::new(440.0, 470.0))
        .resizable(None)
        .transparent(false);
    cosmic::app::run::<Picker>(settings, ())
}

struct Picker {
    core: Core,
    all: Vec<Emoji>,
    recents: Recents,
    query: String,
    category: usize,
    /// Indices into `all` for what is currently shown.
    shown: Vec<usize>,
    search_id: widget::Id,
}

#[derive(Debug, Clone)]
enum Message {
    Search(String),
    Category(usize),
    Pick(usize),
    Submit,
    Close,
    /// Put the cursor in the search box (sent once the window has focus).
    FocusSearch,
}

impl Picker {
    fn refresh(&mut self) {
        let query = self.query.trim().to_lowercase();
        self.shown = if !query.is_empty() {
            emoji::search(&self.all, &query, SEARCH_LIMIT)
        } else {
            match CATEGORIES[self.category].1 {
                None => self.recents.indices(&self.all),
                Some(group) => (0..self.all.len())
                    .filter(|&i| self.all[i].group == group)
                    .collect(),
            }
        };
    }

    fn pick(&mut self, index: usize) -> ! {
        let chosen = self.all[index].glyph.clone();
        self.recents.push(&chosen);
        emoji::copy_to_clipboard(&chosen);
        std::process::exit(0);
    }
}

impl Application for Picker {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.urdadx.CosmicEmojiPicker";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        let all = emoji::load();
        let recents = Recents::load();
        // Open on Recent if there is history, otherwise on Smileys.
        let category = if recents.is_empty() { 1 } else { 0 };
        let mut app = Picker {
            core,
            all,
            recents,
            query: String::new(),
            category,
            shown: Vec::new(),
            search_id: widget::Id::unique(),
        };
        // libcosmic would otherwise guess "frosted" from older theme files and
        // make the window see-through.
        app.core.set_auto_blur(Default::default());
        app.refresh();
        let focus = widget::text_input::focus(app.search_id.clone());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title("Emoji".into(), id),
            None => Task::none(),
        };
        (app, Task::batch([focus, title]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Search(text) => {
                self.query = text;
                self.refresh();
            }
            Message::Category(i) => {
                self.category = i;
                self.query.clear();
                self.refresh();
            }
            Message::Pick(i) => self.pick(i),
            Message::Submit => {
                if let Some(&first) = self.shown.first() {
                    self.pick(first);
                }
            }
            Message::Close => std::process::exit(0),
            Message::FocusSearch => {
                return widget::text_input::focus(self.search_id.clone());
            }
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        event::listen_with(|event, _status, _window| match event {
            Event::Keyboard(cosmic::iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Message::Close),
            // Focusing at startup is too early: the window does not exist yet.
            Event::Window(
                cosmic::iced::window::Event::Opened { .. } | cosmic::iced::window::Event::Focused,
            ) => Some(Message::FocusSearch),
            _ => None,
        })
    }

    fn view(&self) -> Element<Message> {
        let spacing = cosmic::theme::active().cosmic().spacing;

        let search = widget::search_input("Search emoji", &self.query)
            .id(self.search_id.clone())
            .on_input(Message::Search)
            .on_submit(|_| Message::Submit)
            .width(Length::Fill);

        let tabs = widget::row::with_children(
            CATEGORIES
                .iter()
                .enumerate()
                .map(|(i, (label, _))| {
                    let selected = self.query.is_empty() && i == self.category;
                    widget::button::custom(
                        widget::container(widget::text(*label).size(18).font(EMOJI_FONT))
                            .center_x(Length::Fill),
                    )
                    .width(Length::Fill)
                    .padding(6)
                    .class(if selected {
                        cosmic::theme::Button::Suggested
                    } else {
                        cosmic::theme::Button::Text
                    })
                    .on_press(Message::Category(i))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(2);

        let body: Element<Message> = if self.shown.is_empty() {
            let note = if self.query.trim().is_empty() {
                "No recent emoji yet"
            } else {
                "No emoji found"
            };
            widget::container(widget::text::body(note))
                .center(Length::Fill)
                .into()
        } else {
            // The window has a fixed width, so a plain grid of fixed-size
            // cells lays out reliably (flex_row gave each row a huge height).
            let cell = |i: usize| -> Element<Message> {
                widget::tooltip(
                    widget::button::custom(
                        widget::text(self.all[i].glyph.as_str())
                            .size(26)
                            .font(EMOJI_FONT)
                            .width(Length::Fixed(CELL))
                            .height(Length::Fixed(CELL))
                            .align_x(cosmic::iced::alignment::Horizontal::Center)
                            .align_y(cosmic::iced::alignment::Vertical::Center),
                    )
                    .padding(2)
                    .class(cosmic::theme::Button::Text)
                    .on_press(Message::Pick(i)),
                    widget::text::caption(self.all[i].name.as_str()),
                    widget::tooltip::Position::Bottom,
                )
                .into()
            };
            let rows = self
                .shown
                .chunks(COLUMNS)
                .map(|chunk| {
                    widget::row::with_children(chunk.iter().map(|&i| cell(i)).collect::<Vec<_>>())
                        .spacing(2)
                        .into()
                })
                .collect::<Vec<Element<Message>>>();
            widget::scrollable(widget::column::with_children(rows).spacing(2))
                .height(Length::Fill)
                .width(Length::Fill)
                .into()
        };

        let hint = widget::text::caption(match self.shown.len() {
            0 => String::from("Esc to close"),
            n => format!("{n} emoji · click or Enter to copy · Esc to close"),
        });

        widget::column::with_children(vec![search.into(), tabs.into(), body, hint.into()])
            .spacing(spacing.space_xs)
            .padding([0, spacing.space_s, spacing.space_s, spacing.space_s])
            .into()
    }
}
