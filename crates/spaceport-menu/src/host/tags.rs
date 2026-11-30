//! The tag page a device's menu opens: the rows it lists, where its keys are
//! among them, and the edit applying one makes to the device's tags. The app
//! keeps the tags themselves, the field a new group is typed into, and every
//! word the page says.

use crate::host::Mode;
use crate::picker::stepped;

/// What applying a row does to a device's tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Move to: the section the device lists under, or none at all.
    Move(Option<String>),
    /// Also tagged: the tag to add, or the one it already carries to take away.
    Toggle(String),
}

/// The row someone applied, before the page's mode says what that means.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Chosen {
    /// The No group row Move to lists last.
    NoGroup,
    Tag(String),
}

/// The tag page's rows: the tags on offer, the No group row Move to adds after
/// them, and the one row the keys are on.
pub struct Picker {
    mode: Mode,
    tags: Vec<String>,
    selected: Option<usize>,
}

impl Picker {
    /// The page `mode` opens over the `tags` the sidebar offered.
    pub fn new(mode: Mode, tags: Vec<String>) -> Self {
        Self {
            mode,
            tags,
            selected: None,
        }
    }

    /// What choosing a row does: moves the device to a group, or adds tags to
    /// the ones it carries.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The tags it lists, without the No group row.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// The row the keys are on, among the rows it lists.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// How many rows it lists: the offered tags, and No group last under Move
    /// to.
    pub fn count(&self) -> usize {
        self.tags.len() + usize::from(self.mode == Mode::MoveTo)
    }

    /// Where a key that moves the selection by one row leaves it, wrapping at
    /// either end. With nothing selected, down starts at the first row and up
    /// at the last.
    pub fn stepped(&mut self, up: bool) {
        self.selected = stepped(self.selected, self.count(), up);
    }

    /// Replaces the tags on offer, as saving one changes them. The keys stay
    /// where they are: ticking a tag does not move them, so pressing Enter
    /// again on the same row takes it away again.
    pub fn replace(&mut self, tags: Vec<String>) {
        self.tags = tags;
    }

    /// The edit choosing the row at `index` makes, as a click does.
    pub fn choosing(&self, index: usize) -> Option<Edit> {
        edit(self.mode, self.chosen_at(index)?)
    }

    /// The edit Enter asks for: the tag typed into the field, else the row the
    /// keys are on. `None` when there is neither.
    pub fn edited(&self, typed: Option<&str>) -> Option<Edit> {
        let chosen = match typed {
            Some(tag) => Chosen::Tag(tag.to_owned()),
            None => self.chosen_at(self.selected?)?,
        };
        edit(self.mode, chosen)
    }

    /// The row `index` names: a tag, or No group for the row Move to lists
    /// last. `None` for an index the page does not list.
    fn chosen_at(&self, index: usize) -> Option<Chosen> {
        match self.tags.get(index) {
            Some(tag) => Some(Chosen::Tag(tag.clone())),
            None if self.mode == Mode::MoveTo && index == self.tags.len() => Some(Chosen::NoGroup),
            None => None,
        }
    }
}

/// The edit `chosen` makes on a page in `mode`. Also tagged lists no No group
/// row, so that pair answers nothing.
fn edit(mode: Mode, chosen: Chosen) -> Option<Edit> {
    match (mode, chosen) {
        (Mode::MoveTo, Chosen::NoGroup) => Some(Edit::Move(None)),
        (Mode::MoveTo, Chosen::Tag(tag)) => Some(Edit::Move(Some(tag))),
        (Mode::AlsoTagged, Chosen::Tag(tag)) => Some(Edit::Toggle(tag)),
        (Mode::AlsoTagged, Chosen::NoGroup) => None,
    }
}
