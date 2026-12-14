//! A cached readable projection of prepared bodies, in transcript order.

use super::{Caret, Cell, Key, Position, Region};
use crate::{
    prepared::{
        Body, Part, folded_thought, notice_label, payload_text, shown_text, tool_header,
        tool_record, tool_text,
    },
    rich::{Block, CodeText, Inline, Kind, MAX_CODE_LINES, remote_content},
};
use spaceport_chat_protocol::{Entry, EntryId, EntryKind, Tool, Transcript};
use spaceport_release_notes::Line;
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
    sync::Arc,
};

enum Text {
    Shared(Arc<str>),
    Lines(Rc<[Line]>, usize),
    /// A code line as drawn, and the block's source it starts at `start` of,
    /// which copy takes with its original tabs.
    Code {
        line: CodeText,
        source: Arc<str>,
        start: usize,
    },
}

/// One stretch of an entry's readable text, as drawn and as copied.
pub struct Segment {
    position: Position,
    text: Text,
    atoms: Vec<Range<usize>>,
    pub(super) separator: &'static str,
}

impl Segment {
    pub fn text(&self) -> &str {
        match &self.text {
            Text::Shared(text) => text,
            Text::Lines(lines, index) => &lines[*index].text,
            Text::Code { line, .. } => &line.text,
        }
    }

    /// The text for the view to draw. Plain entry text and prose are shared
    /// with the document rather than copied each frame.
    pub fn shared(&self) -> Arc<str> {
        match &self.text {
            Text::Shared(text) => text.clone(),
            Text::Lines(..) | Text::Code { .. } => self.text().into(),
        }
    }

    /// The drawn code line this segment selects, when it is one.
    pub fn code(&self) -> Option<&CodeText> {
        match &self.text {
            Text::Code { line, .. } => Some(line),
            _ => None,
        }
    }

    pub fn atomic(&self) -> &[Range<usize>] {
        &self.atoms
    }

    /// Original byte offset relative to this code line; ordinary prose is an
    /// identity map. A caret inside expanded tab spaces maps to the tab start.
    pub fn source_offset(&self, offset: usize) -> usize {
        let offset = self
            .text()
            .floor_char_boundary(offset.min(self.text().len()));
        self.code().map_or(offset, |line| line.source(offset))
    }

    pub(super) fn caret(&self, offset: usize) -> usize {
        let offset = self
            .text()
            .floor_char_boundary(offset.min(self.text().len()));
        self.atoms
            .iter()
            .find(|atom| atom.start < offset && offset < atom.end)
            .map_or(offset, |atom| {
                if offset - atom.start < atom.end - offset {
                    atom.start
                } else {
                    atom.end
                }
            })
    }

    pub(super) fn copy(&self, offsets: Range<usize>) -> &str {
        if offsets.is_empty() {
            return "";
        }
        let Text::Code {
            line,
            source,
            start: line_start,
        } = &self.text
        else {
            return &self.text()[offsets];
        };
        let start = self.source_offset(offsets.start);
        let end = line.source_end(offsets.end);
        &source[line_start + start..line_start + end.max(start)]
    }
}

pub(super) struct EntryText {
    pub(super) id: EntryId,
    pub(super) revision: u64,
    pub(super) version: u64,
    expanded: bool,
    pub(super) segments: Vec<Segment>,
    positions: HashMap<Position, usize>,
}

/// A segment's place in transcript order: its entry's index, then its own
/// index within the entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Order {
    pub(super) entry: usize,
    pub(super) segment: usize,
}

/// The selectable text of a transcript, in reading order: the projection of
/// its prepared bodies that the view draws its segments from too.
#[derive(Default)]
pub struct Document {
    pub(super) entries: Vec<Rc<EntryText>>,
    positions: HashMap<EntryId, usize>,
    epoch: u64,
    /// The app's test for a link naming a file on this machine, while the
    /// conversation is on another host: its links then show their destination
    /// instead of reading as links. `None` for a conversation on this machine.
    remote: Option<fn(&str) -> bool>,
    expanded: HashSet<EntryId>,
    version: u64,
}

impl Document {
    /// The caret at `cell` of `region` in `entry`, in this document's revision.
    pub fn key(&self, entry: EntryId, region: Region, cell: Cell) -> Option<Key> {
        let projection = self.entries.get(*self.positions.get(&entry)?)?;
        let position = Position { region, cell };
        projection.positions.get(&position)?;
        Some(Key {
            entry,
            revision: projection.version,
            epoch: self.epoch,
            position,
        })
    }

    /// The cells of `region` that hold text, in order. An expanded tool
    /// call lists its locations and output by them.
    pub fn cells(&self, entry: EntryId, region: Region) -> impl Iterator<Item = Cell> + '_ {
        self.positions
            .get(&entry)
            .and_then(|index| self.entries.get(*index))
            .into_iter()
            .flat_map(|projection| &projection.segments)
            .filter(move |segment| segment.position.region == region)
            .map(|segment| segment.position.cell)
    }

    pub fn segment(&self, key: Key) -> Option<&Segment> {
        let order = self.order(key)?;
        self.entries.get(order.entry)?.segments.get(order.segment)
    }

    pub(super) fn order(&self, key: Key) -> Option<Order> {
        if key.epoch != self.epoch {
            return None;
        }
        let entry = *self.positions.get(&key.entry)?;
        let projection = self.entries.get(entry)?;
        (projection.version == key.revision).then_some(())?;
        Some(Order {
            entry,
            segment: *projection.positions.get(&key.position)?,
        })
    }

    pub(super) fn ends(&self) -> Option<(Caret, Caret)> {
        let first = self
            .entries
            .iter()
            .find(|entry| !entry.segments.is_empty())?;
        let last = self
            .entries
            .iter()
            .rev()
            .find(|entry| !entry.segments.is_empty())?;
        let caret = |entry: &EntryText, segment: &Segment, offset| Caret {
            key: Key {
                entry: entry.id,
                revision: entry.version,
                epoch: self.epoch,
                position: segment.position,
            },
            offset,
        };
        Some((
            caret(first, first.segments.first()?, 0),
            caret(
                last,
                last.segments.last()?,
                last.segments.last()?.text().len(),
            ),
        ))
    }

    /// Remote links display their destination beside the label, so the
    /// projection is kept in the same coordinate system as the view.
    /// `is_local_path` is the app's test for a destination naming a file on
    /// the machine it runs on.
    pub fn set_remote_links(&mut self, remote: bool, is_local_path: fn(&str) -> bool) {
        let remote = remote.then_some(is_local_path);
        if self.remote.is_some() != remote.is_some() {
            self.clear();
            self.remote = remote;
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.positions.clear();
        self.epoch = self.epoch.wrapping_add(1);
    }

    pub fn set_expanded(&mut self, expanded: &HashSet<EntryId>) {
        self.expanded.clone_from(expanded);
    }

    /// Projects the entries whose revision moved, keeping the projection of
    /// every entry that did not.
    pub fn update(
        &mut self,
        transcript: &Transcript,
        keys: &[(EntryId, u64)],
        bodies: &HashMap<EntryId, (u64, Rc<Body>)>,
    ) {
        let mut cached: HashMap<_, _> = self
            .entries
            .drain(..)
            .map(|entry| (entry.id, entry))
            .collect();
        self.positions.clear();
        for (entry, &(id, revision)) in transcript.entries.iter().zip(keys) {
            if entry.id != id {
                continue;
            }
            let expanded = self.expanded.contains(&id);
            let projected = match cached.remove(&id) {
                Some(projected)
                    if projected.revision == revision && projected.expanded == expanded =>
                {
                    projected
                }
                _ => {
                    self.version = self.version.wrapping_add(1);
                    Rc::new(project(
                        entry,
                        revision,
                        self.version,
                        bodies.get(&id).map(|(_, body)| body.as_ref()),
                        self.remote,
                        expanded,
                    ))
                }
            };
            self.positions.insert(id, self.entries.len());
            self.entries.push(projected);
        }
    }
}

/// A call's card: its header always, and when it is opened, its full title
/// with what the agent said about the call, its files, its output, and what
/// it was given and returned.
fn tool_entry(builder: &mut Builder, tool: &Tool, expanded: bool) {
    builder.plain(Region::Label, Cell::default(), tool_header(&tool.title));
    if !expanded {
        return;
    }
    builder.plain(Region::ToolTitle, Cell::default(), tool_record(tool));
    for (row, location) in tool.locations.iter().enumerate() {
        builder.plain(Region::ToolLocations, Cell::row(row), location.clone());
    }
    for (block, content) in tool.content.iter().enumerate() {
        if let Some(text) = tool_text(content) {
            builder.plain(Region::ToolContent, Cell::block(block), text);
        }
    }
    let detail = tool.detail.as_deref();
    for (region, payload) in [
        (
            Region::ToolInput,
            detail.and_then(|detail| detail.input.as_ref()),
        ),
        (
            Region::ToolOutput,
            detail.and_then(|detail| detail.output.as_ref()),
        ),
    ] {
        if let Some(payload) = payload {
            builder.plain(region, Cell::default(), payload_text(payload));
        }
    }
}

fn project(
    entry: &Entry,
    revision: u64,
    version: u64,
    body: Option<&Body>,
    remote: Option<fn(&str) -> bool>,
    expanded: bool,
) -> EntryText {
    let mut builder = Builder {
        segments: Vec::new(),
        remote,
    };
    match body {
        Some(Body::Message(parts)) => builder.parts(parts),
        Some(Body::Answers { parts, .. }) => {
            if let EntryKind::Notice { text, .. } = &entry.kind {
                builder.plain(Region::Label, Cell::default(), notice_label(text));
            }
            builder.parts(parts);
        }
        Some(Body::Summary(summary)) => {
            if expanded {
                for (index, line) in summary.lines.iter().enumerate() {
                    builder.plain(Region::Body(0), Cell::row(index), line.text.clone());
                }
            } else {
                builder.plain(Region::Body(0), Cell::default(), summary.gist.clone());
            }
        }
        Some(Body::Tool(_)) => {
            if let EntryKind::Tool(tool) = &entry.kind {
                tool_entry(&mut builder, tool, expanded);
            }
        }
        Some(Body::Image(_)) => {}
        None => match &entry.kind {
            EntryKind::Thought { text } if !expanded => {
                builder.plain(Region::Body(0), Cell::default(), folded_thought(text));
            }
            EntryKind::Notice {
                text,
                details: Some(_),
                ..
            } => builder.plain(Region::Body(0), Cell::default(), notice_label(text)),
            EntryKind::User { text, .. }
            | EntryKind::Agent { text }
            | EntryKind::Thought { text }
            | EntryKind::Notice { text, .. } => {
                builder.plain(
                    Region::Body(0),
                    Cell::default(),
                    shown_text(text).to_owned(),
                );
            }
            EntryKind::Turn(turn) => {
                builder.plain(Region::Body(0), Cell::default(), crate::text::turn(turn));
            }
            EntryKind::Tool(_) | EntryKind::Image { .. } => {}
        },
    }
    if expanded
        && let EntryKind::Notice {
            details: Some(details),
            ..
        } = &entry.kind
    {
        builder.plain(
            Region::Details,
            Cell::default(),
            shown_text(details).to_owned(),
        );
    }
    let positions = builder
        .segments
        .iter()
        .enumerate()
        .map(|(index, segment)| (segment.position, index))
        .collect();
    EntryText {
        id: entry.id,
        revision,
        version,
        expanded,
        segments: builder.segments,
        positions,
    }
}

struct Builder {
    segments: Vec<Segment>,
    remote: Option<fn(&str) -> bool>,
}

impl Builder {
    fn push(
        &mut self,
        position: Position,
        text: Text,
        atoms: Vec<Range<usize>>,
        separator: &'static str,
    ) {
        self.segments.push(Segment {
            position,
            text,
            atoms,
            separator,
        });
    }

    fn plain(&mut self, region: Region, cell: Cell, text: String) {
        self.push(
            Position { region, cell },
            Text::Shared(text.into()),
            Vec::new(),
            "\n",
        );
    }

    fn lines(&mut self, region: Region, lines: &Rc<[Line]>) {
        for (row, _) in lines.iter().enumerate() {
            self.push(
                Position {
                    region,
                    cell: Cell::row(row),
                },
                Text::Lines(lines.clone(), row),
                Vec::new(),
                "\n",
            );
        }
    }

    fn parts(&mut self, parts: &[Part]) {
        for (index, content) in parts.iter().enumerate() {
            let region = Region::Body(index);
            let first = self.segments.len();
            match content {
                Part::Rich(blocks) => self.blocks(region, blocks),
                Part::Text(lines) => self.lines(region, lines),
                // Source owned by a preview/card is not visible transcript
                // text. A range across it must never reveal the hidden payload.
                Part::Diagram(_, _) | Part::Html { .. } | Part::Widget(_) => {}
                Part::Picture { alt } | Part::Remote { alt, .. } => {
                    self.plain(region, Cell::default(), alt.clone())
                }
            }
            if let Some(segment) = self.segments.get_mut(first) {
                segment.separator = "\n\n";
            }
        }
    }

    fn blocks(&mut self, region: Region, blocks: &[Block]) {
        for (block, content) in blocks.iter().enumerate() {
            let position = Position {
                region,
                cell: Cell::block(block),
            };
            match content {
                Block::Paragraph { kind, content, .. } => {
                    if *kind != Kind::Rule {
                        self.inline(position, content, "\n\n");
                    }
                }
                Block::Math { source, .. } => self.push(
                    position,
                    Text::Shared(source.clone()),
                    std::iter::once(0..source.len()).collect(),
                    "\n\n",
                ),
                Block::Code { source, .. } => {
                    let mut offset = 0;
                    for (row, raw) in source
                        .split_inclusive('\n')
                        .take(MAX_CODE_LINES)
                        .enumerate()
                    {
                        let line = raw
                            .strip_suffix('\n')
                            .map(|line| line.strip_suffix('\r').unwrap_or(line))
                            .unwrap_or(raw);
                        self.push(
                            Position {
                                cell: Cell {
                                    block,
                                    row,
                                    column: 0,
                                },
                                ..position
                            },
                            Text::Code {
                                line: CodeText::expand(line),
                                source: source.clone(),
                                start: offset,
                            },
                            Vec::new(),
                            if row == 0 { "\n\n" } else { "\n" },
                        );
                        offset += raw.len();
                    }
                }
                Block::Table { rows, .. } => {
                    for (row, cells) in rows.iter().enumerate() {
                        for (column, content) in cells.iter().enumerate() {
                            self.inline(
                                Position {
                                    cell: Cell { block, row, column },
                                    ..position
                                },
                                content,
                                if column > 0 {
                                    "\t"
                                } else if row > 0 {
                                    "\n"
                                } else {
                                    "\n\n"
                                },
                            );
                        }
                    }
                }
            }
        }
    }

    fn inline(&mut self, position: Position, content: &[Inline], separator: &'static str) {
        let content = match self.remote {
            Some(is_local_path) => remote_content(content, is_local_path),
            None => Cow::Borrowed(content),
        };
        let mut text = String::new();
        let mut atoms = Vec::new();
        for inline in content.iter() {
            match inline {
                Inline::Text(value, _) => text.push_str(value),
                Inline::Math { source, .. } => {
                    let start = text.len();
                    text.push_str(source);
                    atoms.push(start..text.len());
                }
                Inline::Break => text.push('\n'),
            }
        }
        self.push(position, Text::Shared(text.into()), atoms, separator);
    }
}
