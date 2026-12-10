//! An agent's pictures and their captions sit centred in the box a row gives
//! them, while a person's picture stays against that row's right edge.

use super::*;
use base64::Engine as _;
use gpui::px;
use spaceport_chat_protocol::{Author, Image};
use std::io::Cursor;

/// How far a picture may sit from the reading column's centre. The layouts
/// inset their content asymmetrically (a timeline's gutter and mark, a card's
/// speaker icon), so a picture centred in its row sits up to 16 points right of
/// the column's centre; one left at its row's edge would be some 230 off.
const CENTRE_SLACK: f32 = 20.;

fn png(width: u32, height: u32) -> Image {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(width, height, image::Rgba([30, 120, 200, 255]))
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();
    let data = base64::engine::general_purpose::STANDARD.encode(bytes);
    Image::new("image/png", data).unwrap()
}

/// A picture entry by `author`, after the message that names it.
fn picture(author: Author) -> ServerMessage {
    let mut transcript = Transcript::new("Claude");
    transcript.status = Status::Idle;
    transcript.entries = vec![
        agent(1, "A chart:\n![chart](out/chart.png)"),
        Entry {
            id: EntryId(2),
            kind: EntryKind::Image {
                author,
                image: png(40, 30),
            },
        },
    ];
    ServerMessage::Snapshot {
        cursor: cursor(2, 0),
        transcript: Box::new(transcript),
    }
}

#[gpui::test]
fn an_agents_picture_and_its_caption_are_centred(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, picture(Author::Agent), cx);
    for &mode in ChatLayoutMode::ALL {
        switch(&view, mode, cx);
        poll(&view, &program, cx);
        let row = cx.debug_bounds("chat-picture-row").unwrap();
        let picture = cx.debug_bounds("chat-visual").unwrap();
        assert!(
            (picture.center().x - row.center().x).abs() <= px(1.),
            "{mode:?}: the picture sits at the edge: {picture:?} in {row:?}"
        );
        // Not only against the box its row gives it: a picture centred in a row
        // that itself sat at a column's edge would pass the check above.
        let column = cx.debug_bounds("chat-reading-column").unwrap();
        assert!(
            (picture.center().x - column.center().x).abs() <= px(CENTRE_SLACK),
            "{mode:?}: the picture left the column: {picture:?} in {column:?}"
        );
        // A caption fills the box it is given, which inside a bubble is the
        // bubble's width, so it is held against that box and not the column.
        let row = cx.debug_bounds("chat-picture-caption-row").unwrap();
        let caption = cx.debug_bounds("chat-picture-caption").unwrap();
        assert!(
            (caption.center().x - row.center().x).abs() <= px(1.),
            "{mode:?}: the caption sits at the edge: {caption:?} in {row:?}"
        );
    }
}

#[gpui::test]
fn a_persons_picture_stays_against_the_right_edge_of_its_row(cx: &mut TestAppContext) {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let _stream = attach_with(&view, &program, picture(Author::User), cx);
    for &mode in ChatLayoutMode::ALL {
        switch(&view, mode, cx);
        poll(&view, &program, cx);
        let row = cx.debug_bounds("chat-picture-row").unwrap();
        let picture = cx.debug_bounds("chat-visual").unwrap();
        assert!(
            (picture.right() - row.right()).abs() <= px(1.),
            "{mode:?}: the picture left its edge: {picture:?} in {row:?}"
        );
    }
}
