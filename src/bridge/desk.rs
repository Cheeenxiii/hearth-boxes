//! The `Desk` QObject, whose state is a [`Table`].

use std::pin::Pin;

use cxx::UniquePtr;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QStringList};
use hearth_controller::buttons::{Button, Device};
use hearth_controller::labels::Labels;
use hearth_controller::{Change, Heard};
use hearth_design::bridge::ffi::{ButtonLabels, Direction as DesignDirection};
use hearth_design::navigation::Direction;
use hearth_design::text_entry::{HardwareKey, Input, TextEntryView, TouchPhase, char_index};
use tracing::error;

use crate::bridge::view::{self, View};
use crate::desk::{Boundary, Lasting, Over, Page, Side, Waiting};
use crate::keeper::Failure;
use crate::shelf;
use crate::table::{News, Outcome, Table, Tell};

#[cxx_qt::bridge(namespace = "hearth::boxes")]
pub mod ffi {
    // SAFETY: types from cxx-qt-lib, declared with the headers that define
    // them.
    #[namespace = ""]
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
    }

    // SAFETY: a QObject of `Hearth.Design`, declared with its header.
    #[namespace = "hearth"]
    unsafe extern "C++" {
        include!("hearth-design/src/text_entry_bridge.cxxqt.h");
        type TextEntryView = hearth_design::text_entry::TextEntryView;
    }

    // SAFETY: the factory is defined in cpp/window.cpp with this signature; it
    // only constructs the object.
    unsafe extern "C++" {
        include!("hearth-boxes/window.h");
        #[rust_name = "new_desk"]
        fn newDesk(setup: DeskSetup) -> UniquePtr<Desk>;
    }

    /// The state a new `Desk` takes over.
    struct DeskSetup {
        state: Box<DeskRust>,
    }

    // The enums of the view, reached in QML as `Boxes.<value>`; the names of
    // the values are unique across them.
    #[qml_element]
    qnamespace!("hearth::Boxes");

    #[qenum]
    #[namespace = "hearth::Boxes"]
    enum Page {
        Nowhere,
        Folders,
        Games,
        BoxesPage,
        Review,
        Done,
        Asking,
        Absent,
        All,
        Search,
        Sheet,
        Check,
        Sort,
        Settings,
        Edit,
        Moves,
        Naming,
    }

    /// What stands over the page.
    #[qenum]
    #[namespace = "hearth::Boxes"]
    enum Over {
        NothingOver,
        Options,
        Leaving,
        Evolving,
        Releasing,
        Failed,
    }

    /// What the player waits for.
    #[qenum]
    #[namespace = "hearth::Boxes"]
    enum Waiting {
        NotWaiting,
        Looking,
        Opening,
        Changing,
        Saving,
    }

    /// Those that a key can stand for.
    #[qenum]
    #[namespace = "hearth::Boxes"]
    enum Button {
        Up,
        Down,
        Left,
        Right,
        Confirm,
        Back,
        Action,
        Menu,
        Previous,
        Next,
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_uncreatable]
        #[qproperty(i32, button_labels, cxx_name = "buttonLabels", READ = button_labels, NOTIFY = hand_changed)]
        #[qproperty(bool, confirms_right, cxx_name = "confirmsRight", READ = confirms_right, NOTIFY = hand_changed)]
        #[qproperty(Page, page, READ = page, NOTIFY = changed)]
        #[qproperty(Over, over, READ = over, NOTIFY = changed)]
        #[qproperty(Waiting, waiting, READ = waiting, NOTIFY = changed)]
        /// The entry of the options, or the button of the dialog, that has the
        /// focus.
        #[qproperty(i32, over_focus, cxx_name = "overFocus", READ = over_focus, NOTIFY = changed)]
        /// The names of the options.
        #[qproperty(QStringList, choices, READ = choices, NOTIFY = changed)]
        /// What failed, by name.
        #[qproperty(QString, failure, READ = failure, NOTIFY = changed)]
        /// What each page draws, as `src/bridge/view.rs` describes it.
        #[qproperty(QMap_QString_QVariant, folders, READ = folders, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, games, READ = games, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, home, READ = home, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, game, READ = game, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, boxes, READ = boxes, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, review, READ = review, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, done, READ = done, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, asking, READ = asking, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, absent, READ = absent, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, all, READ = all, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, search, READ = search, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, sheet, READ = sheet, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, editor, READ = editor, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, sorter, READ = sorter, NOTIFY = changed)]
        #[qproperty(QMap_QString_QVariant, moves, READ = moves, NOTIFY = changed)]
        /// What the player names, and the on-screen keyboard for it.
        #[qproperty(QMap_QString_QVariant, naming, READ = naming, NOTIFY = changed)]
        #[qproperty(*mut TextEntryView, text_entry, cxx_name = "textEntry", READ = text_entry, CONSTANT)]
        /// What the player presses goes to the on-screen keyboard.
        #[qproperty(bool, typing, READ = typing, NOTIFY = changed)]
        /// Whether the player can change on creatures what no game lets them change.
        #[qproperty(bool, cheating, READ = cheating, NOTIFY = changed)]
        /// What the creature that has the focus would become.
        #[qproperty(QMap_QString_QVariant, evolution, READ = evolution, NOTIFY = changed)]
        /// The creature that has the focus, before the player lets it go.
        #[qproperty(QMap_QString_QVariant, leaver, READ = leaver, NOTIFY = changed)]
        /// The names of the saves that a former change did not reach.
        #[qproperty(QStringList, given_up, cxx_name = "givenUp", READ = given_up, NOTIFY = changed)]
        /// What is held repeats: the view calls `tick()` at each
        /// frame.
        #[qproperty(bool, ticking, READ = ticking, NOTIFY = ticking_changed)]
        type Desk = super::DeskRust;

        #[cxx_name = "buttonLabels"]
        fn button_labels(self: &Desk) -> i32;
        #[cxx_name = "confirmsRight"]
        fn confirms_right(self: &Desk) -> bool;
        fn page(self: &Desk) -> Page;
        fn over(self: &Desk) -> Over;
        fn waiting(self: &Desk) -> Waiting;
        #[cxx_name = "overFocus"]
        fn over_focus(self: &Desk) -> i32;
        fn choices(self: &Desk) -> QStringList;
        fn failure(self: &Desk) -> QString;
        fn folders(self: &Desk) -> QMap_QString_QVariant;
        fn games(self: &Desk) -> QMap_QString_QVariant;
        fn home(self: &Desk) -> QMap_QString_QVariant;
        fn game(self: &Desk) -> QMap_QString_QVariant;
        fn boxes(self: &Desk) -> QMap_QString_QVariant;
        fn review(self: &Desk) -> QMap_QString_QVariant;
        fn done(self: &Desk) -> QMap_QString_QVariant;
        fn asking(self: &Desk) -> QMap_QString_QVariant;
        fn absent(self: &Desk) -> QMap_QString_QVariant;
        fn all(self: &Desk) -> QMap_QString_QVariant;
        fn search(self: &Desk) -> QMap_QString_QVariant;
        fn sheet(self: &Desk) -> QMap_QString_QVariant;
        fn editor(self: &Desk) -> QMap_QString_QVariant;
        fn sorter(self: &Desk) -> QMap_QString_QVariant;
        fn moves(self: &Desk) -> QMap_QString_QVariant;
        fn naming(self: &Desk) -> QMap_QString_QVariant;
        #[cxx_name = "textEntry"]
        fn text_entry(self: &Desk) -> *mut TextEntryView;
        fn typing(self: &Desk) -> bool;
        fn cheating(self: &Desk) -> bool;
        fn evolution(self: &Desk) -> QMap_QString_QVariant;
        fn leaver(self: &Desk) -> QMap_QString_QVariant;
        #[cxx_name = "givenUp"]
        fn given_up(self: &Desk) -> QStringList;
        fn ticking(self: &Desk) -> bool;

        /// The key of a keyboard that stands for a button.
        #[qinvokable]
        fn press(self: Pin<&mut Desk>, button: Button);
        #[qinvokable]
        fn release(self: Pin<&mut Desk>, button: Button);
        /// A key of a keyboard, as `Qt::Key` numbers it, and what it types.
        #[qinvokable]
        #[cxx_name = "typeKey"]
        fn type_key(self: Pin<&mut Desk>, key: i32, text: &QString, pressed: bool);
        /// A finger on the on-screen keyboard, whose sides are 0 and 1.
        #[qinvokable]
        #[cxx_name = "touchKeyboard"]
        fn touch_keyboard(self: Pin<&mut Desk>, finger: i32, phase: i32, x: f64, y: f64);
        /// A finger on the text, at this position.
        #[qinvokable]
        #[cxx_name = "placeCaret"]
        fn place_caret(self: Pin<&mut Desk>, position: i32);
        #[qinvokable]
        #[cxx_name = "cancelTyping"]
        fn cancel_typing(self: Pin<&mut Desk>);
        /// The window lost the focus: no key tells any more that it is up.
        #[qinvokable]
        #[cxx_name = "letKeysGo"]
        fn let_keys_go(self: Pin<&mut Desk>);
        #[qinvokable]
        fn tick(self: Pin<&mut Desk>);

        #[qsignal]
        fn changed(self: Pin<&mut Desk>);
        #[qsignal]
        #[cxx_name = "handChanged"]
        fn hand_changed(self: Pin<&mut Desk>);
        #[qsignal]
        #[cxx_name = "tickingChanged"]
        fn ticking_changed(self: Pin<&mut Desk>);
        /// The player pressed the button that accepts.
        #[qsignal]
        fn confirmed(self: Pin<&mut Desk>);
        /// The on-screen keyboard has nothing to do with a press, in this
        /// `Controller.Direction`.
        #[qsignal]
        #[cxx_name = "boundaryReached"]
        fn boundary_reached(self: Pin<&mut Desk>, direction: i32);
        /// The player leaves the application.
        #[qsignal]
        fn left(self: Pin<&mut Desk>);
    }

    impl cxx_qt::Threading for Desk {}
    impl cxx_qt::Constructor<(DeskSetup,), NewArguments = (DeskSetup,)> for Desk {}
}

use ffi::{Desk, DeskSetup};

type Object = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;

/// A type of this module, which cxx-qt asks for.
pub struct DeskRust {
    table: Table,
    ticking: bool,
    text_entry: UniquePtr<TextEntryView>,
}

impl DeskRust {
    fn view(&self) -> View<'_> {
        View {
            desk: &self.table.desk,
            gallery: &self.table.gallery,
        }
    }
}

impl Desk {
    pub fn button_labels(&self) -> i32 {
        match self.table.hand.labels {
            Labels::Position => ButtonLabels::Position,
            Labels::Remote => ButtonLabels::Remote,
            Labels::Xbox => ButtonLabels::Xbox,
            Labels::PlayStation => ButtonLabels::PlayStation,
            Labels::Nintendo => ButtonLabels::Nintendo,
        }
        .repr
    }

    pub fn confirms_right(&self) -> bool {
        self.table.hand.confirms_right
    }

    pub fn page(&self) -> ffi::Page {
        match self.table.desk.page() {
            Page::Nowhere => ffi::Page::Nowhere,
            Page::Folders => ffi::Page::Folders,
            Page::Games => ffi::Page::Games,
            Page::Boxes => ffi::Page::BoxesPage,
            Page::Review => ffi::Page::Review,
            Page::Done => ffi::Page::Done,
            Page::Asking => ffi::Page::Asking,
            Page::Absent => ffi::Page::Absent,
            Page::All => ffi::Page::All,
            Page::Search => ffi::Page::Search,
            Page::Sheet => ffi::Page::Sheet,
            Page::Check => ffi::Page::Check,
            Page::Sort => ffi::Page::Sort,
            Page::Settings => ffi::Page::Settings,
            Page::Edit => ffi::Page::Edit,
            Page::Moves => ffi::Page::Moves,
            Page::Naming => ffi::Page::Naming,
        }
    }

    pub fn over(&self) -> ffi::Over {
        match self.table.desk.over() {
            None => ffi::Over::NothingOver,
            Some(Over::Options { .. }) => ffi::Over::Options,
            Some(Over::Leaving { .. }) => ffi::Over::Leaving,
            Some(Over::Confirming { change, .. }) => match change {
                Lasting::Evolve => ffi::Over::Evolving,
                Lasting::Release => ffi::Over::Releasing,
            },
            Some(Over::GivenUp | Over::Unfinished | Over::Failed(_)) => ffi::Over::Failed,
        }
    }

    pub fn waiting(&self) -> ffi::Waiting {
        match self.table.desk.waiting() {
            None => ffi::Waiting::NotWaiting,
            Some(Waiting::Looking) => ffi::Waiting::Looking,
            Some(Waiting::Opening) => ffi::Waiting::Opening,
            Some(Waiting::Changing) => ffi::Waiting::Changing,
            Some(Waiting::Saving) => ffi::Waiting::Saving,
        }
    }

    pub fn over_focus(&self) -> i32 {
        match self.table.desk.over() {
            Some(
                Over::Options { focus } | Over::Leaving { focus } | Over::Confirming { focus, .. },
            ) => i32::try_from(focus).unwrap_or_default(),
            Some(Over::GivenUp | Over::Unfinished | Over::Failed(_)) | None => 0,
        }
    }

    pub fn choices(&self) -> QStringList {
        let mut names = QStringList::default();
        for choice in self.view().choices() {
            names.append(choice.into());
        }
        names
    }

    pub fn failure(&self) -> QString {
        view::failure(self.table.desk.over()).into()
    }

    pub fn folders(&self) -> Object {
        self.view().folders().0
    }

    pub fn games(&self) -> Object {
        self.view().games().0
    }

    pub fn home(&self) -> Object {
        self.view().side(Side::Home).0
    }

    pub fn game(&self) -> Object {
        self.view().side(Side::Game).0
    }

    pub fn boxes(&self) -> Object {
        self.view().boxes().0
    }

    pub fn review(&self) -> Object {
        self.view().review().0
    }

    pub fn done(&self) -> Object {
        self.view().done().0
    }

    pub fn asking(&self) -> Object {
        self.view().asking().0
    }

    pub fn absent(&self) -> Object {
        self.view().absent().0
    }

    pub fn all(&self) -> Object {
        self.view().all().0
    }

    pub fn search(&self) -> Object {
        self.view().search().0
    }

    pub fn sheet(&self) -> Object {
        self.view().sheet().0
    }

    pub fn editor(&self) -> Object {
        self.view().editor().0
    }

    pub fn sorter(&self) -> Object {
        self.view().sorter().0
    }

    pub fn moves(&self) -> Object {
        self.view().moves().0
    }

    pub fn naming(&self) -> Object {
        self.view().naming().0
    }

    pub fn text_entry(&self) -> *mut TextEntryView {
        self.text_entry.as_mut_ptr()
    }

    pub fn typing(&self) -> bool {
        self.table.desk.is_typing()
    }

    pub fn cheating(&self) -> bool {
        self.table.desk.kept().cheating
    }

    pub fn evolution(&self) -> Object {
        self.view().evolution().0
    }

    pub fn leaver(&self) -> Object {
        self.view().leaver().0
    }

    pub fn given_up(&self) -> QStringList {
        let mut names = QStringList::default();
        for save in self.table.desk.given_up() {
            names.append(QString::from(&shelf::name_of(save)));
        }
        names
    }

    pub fn ticking(&self) -> bool {
        self.ticking
    }

    /// Starts the threads that work for the desk.
    pub fn start(mut self: Pin<&mut Self>) {
        let (tell, tell_drawn) = (self.teller(), self.teller());
        if let Err(error) = self.as_mut().rust_mut().table.start(tell, tell_drawn) {
            error!(%error, "nothing can be read");
            self.as_mut().rust_mut().table.desk = crate::desk::Desk::stopped(Failure::Other);
            self.show();
        }
    }

    fn teller(&self) -> Tell {
        let desk = self.qt_thread();
        Box::new(move |news: News| {
            let taken = desk.queue(move |mut desk| {
                desk.as_mut().rust_mut().table.learn(news);
                desk.show();
            });
            taken.is_ok()
        })
    }

    pub fn press(self: Pin<&mut Self>, button: ffi::Button) {
        if let Some(button) = button.meaning() {
            self.hear(Heard::Button(Device::Keyboard, Change::Pressed(button)));
        }
    }

    pub fn release(self: Pin<&mut Self>, button: ffi::Button) {
        if let Some(button) = button.meaning() {
            self.hear(Heard::Button(Device::Keyboard, Change::Released(button)));
        }
    }

    pub fn hear(mut self: Pin<&mut Self>, heard: Heard) {
        let outcome = self.as_mut().rust_mut().table.hear(heard);
        if matches!(heard, Heard::Hand(_)) {
            self.as_mut().hand_changed();
        }
        self.after(outcome);
    }

    pub fn type_key(mut self: Pin<&mut Self>, key: i32, text: &QString, pressed: bool) {
        let key = HardwareKey { repr: key };
        for input in Input::of_key(key, &text.to_string(), pressed) {
            self.as_mut().type_in(input);
        }
    }

    pub fn touch_keyboard(self: Pin<&mut Self>, finger: i32, phase: i32, x: f64, y: f64) {
        self.type_in(Input::Touch {
            finger,
            phase: TouchPhase { repr: phase }.into(),
            x,
            y,
        });
    }

    pub fn place_caret(self: Pin<&mut Self>, position: i32) {
        if let Some(naming) = self.table.desk.naming() {
            let index = char_index(&naming.entry.text(), position);
            self.type_in(Input::PlaceCaret(index));
        }
    }

    pub fn cancel_typing(self: Pin<&mut Self>) {
        self.type_in(Input::Cancel);
    }

    pub fn let_keys_go(self: Pin<&mut Self>) {
        self.type_in(Input::ReleaseAll);
    }

    fn type_in(mut self: Pin<&mut Self>, input: Input) {
        let outcome = self.as_mut().rust_mut().table.type_in(input);
        self.after(outcome);
    }

    pub fn tick(mut self: Pin<&mut Self>) {
        let has_acted = self.as_mut().rust_mut().table.tick();
        self.show_after(has_acted);
    }

    fn after(mut self: Pin<&mut Self>, outcome: Outcome) {
        match outcome {
            Outcome::Acted(Button::Confirm) => self.as_mut().confirmed(),
            Outcome::Typed(Some(boundary)) => {
                self.as_mut().boundary_reached(design_direction(boundary));
            }
            Outcome::Acted(_) | Outcome::Typed(None) | Outcome::Nothing => {}
        }
        self.show_after(outcome != Outcome::Nothing);
    }

    fn show_after(mut self: Pin<&mut Self>, has_acted: bool) {
        let ticking = self.table.is_ticking();
        if self.ticking != ticking {
            self.as_mut().rust_mut().ticking = ticking;
            self.as_mut().ticking_changed();
        }
        if has_acted {
            let has_left = self.table.desk.has_left();
            self.as_mut().show();
            if has_left {
                self.left();
            }
        }
    }

    fn show(mut self: Pin<&mut Self>) {
        let mut state = self.as_mut().rust_mut();
        let DeskRust {
            table, text_entry, ..
        } = &mut *state;
        if let Some(view) = text_entry.as_mut() {
            view.publish(table.desk.naming().map(|naming| &naming.entry));
        }
        self.changed();
    }
}

/// The `Controller.Direction` of a boundary.
fn design_direction(Boundary(direction): Boundary) -> i32 {
    match direction {
        None => DesignDirection::InPlace,
        Some(Direction::Up) => DesignDirection::Up,
        Some(Direction::Down) => DesignDirection::Down,
        Some(Direction::Left) => DesignDirection::Left,
        Some(Direction::Right) => DesignDirection::Right,
    }
    .repr
}

impl ffi::Button {
    fn meaning(self) -> Option<Button> {
        match self {
            Self::Up => Some(Button::Up),
            Self::Down => Some(Button::Down),
            Self::Left => Some(Button::Left),
            Self::Right => Some(Button::Right),
            Self::Confirm => Some(Button::Confirm),
            Self::Back => Some(Button::Back),
            Self::Action => Some(Button::Action),
            Self::Menu => Some(Button::Menu),
            Self::Previous => Some(Button::Previous),
            Self::Next => Some(Button::Next),
            _ => None,
        }
    }
}

impl cxx_qt::Constructor<(DeskSetup,)> for Desk {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = (DeskSetup,);

    fn route_arguments(
        arguments: (DeskSetup,),
    ) -> (
        Self::NewArguments,
        Self::BaseArguments,
        Self::InitializeArguments,
    ) {
        (arguments, (), ())
    }

    fn new((setup,): (DeskSetup,)) -> DeskRust {
        *setup.state
    }

    fn initialize(self: Pin<&mut Self>, (): ()) {}
}

/// A desk with this state, on the thread of the Qt event loop.
pub fn new(table: Table) -> UniquePtr<Desk> {
    ffi::new_desk(DeskSetup {
        state: Box::new(DeskRust {
            table,
            ticking: false,
            text_entry: TextEntryView::create(),
        }),
    })
}
