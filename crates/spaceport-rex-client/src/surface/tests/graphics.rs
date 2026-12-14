// ABOUTME: Exercise a tiled alternate screen and the independent graphics budget.
// ABOUTME: Generate pixels from scratch and never store captured terminal output.
use super::*;

fn tiles() -> Vec<u8> {
    let mut header = vec![0; 912];
    header[0] = 5;
    header[2] = 2;
    header[4] = 10;
    header[8] = 4;
    header[14] = 1;
    header[18] = 4;
    header[21] = 1;
    header[23] = 2;
    let mut screen = vec![0; 54];
    screen[2] = 1;
    let mut page = vec![0; 20];
    page[0] = 5;
    page[2] = 2;
    let mut data = [
        b"GHOSTSNP\x01\x00".to_vec(),
        record(1, &header),
        record(2, &screen),
        record(3, &page),
    ]
    .concat();
    screen[0] = 1;
    data.extend(record(2, &screen));
    data.extend(record(3, &page));
    let mut storage = vec![0; 19];
    storage[0] = 1;
    storage[10] = 2;
    storage[14] = 2;
    for (id, w, h) in [(1, 10, 4), (2, 2, 1)] {
        let mut image = vec![0; 27];
        image[0] = id;
        image[8] = w;
        image[12] = h;
        image[16] = 1;
        image[18] = w * h * 4;
        storage.extend(image);
    }
    for id in [1, 2] {
        let mut p = vec![0; 52];
        p[0] = id;
        p[4] = 1;
        if id == 2 {
            p[14] = 1;
            p[16] = 1;
            p[48] = 1;
        }
        storage.extend(p);
    }
    data.extend(record(8, &storage));
    data.extend(record(7, &[]));
    data.extend(record(5, &[]));
    for (id, len) in [(1, 160), (2, 8)] {
        let mut payload = vec![0; 18];
        payload[0] = 1;
        payload[2] = id;
        payload[6] = 1;
        payload[10] = len;
        payload.extend([id, 0, 0, 255].repeat(usize::from(len) / 4));
        data.extend(record(9, &payload));
    }
    data.extend(record(4, &[0; 6]));
    data.extend(record(4, &[1, 0, 0, 0, 0, 0]));
    data.extend(record(6, &[]));
    data.extend(RESIZE);
    data
}

#[test]
fn layered_alternate_screen_restores_without_shell_contents() -> Result<()> {
    let mut stream = Stream::new(42)?;
    for part in tiles().chunks(17) {
        stream.feed(part)?;
    }
    assert!(stream.emulator().is_some());
    let Some(spaceport_backend::SurfaceUpdate::Graphics {
        width,
        height,
        rgba,
    }) = stream.take_graphics()
    else {
        return Err(Error::Invalid);
    };
    assert_eq!((width, height), (10, 4));
    assert_eq!(&rgba[..4], &[1, 0, 0, 255]);
    assert_eq!(&rgba[12..20], &[2, 0, 0, 255, 2, 0, 0, 255]);
    assert!(stream.take_graphics().is_none());
    Ok(())
}

#[test]
fn independent_limits_reject_before_payload_allocation() -> Result<()> {
    for (tag, len) in [(3u16, 4u32 << 20), (9, 32 << 20)] {
        let mut data = b"GHOSTSNP\x01\x00".to_vec();
        data.extend(tag.to_le_bytes());
        data.extend(len.to_le_bytes());
        data.extend([0; 4]);
        assert_eq!(Stream::new(42)?.feed(&data), Err(Error::Limit));
    }
    Ok(())
}

#[test]
fn direct_tile_updates_are_atomic_and_follow_the_hidden_cursor() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&tiles())?;
    stream.take_graphics();
    let query = b"\x1b_Gi=31,a=q,t=d,f=24,s=1,v=1;AAAA\x1b\\";
    stream.feed(query)?;
    assert!(stream.take_graphics().is_none());
    stream
        .feed(b"\x1b[2;2H\x1b_Ga=T,f=32,t=d,i=7,s=1,v=1,X=1,Y=1,o=z,z=1,C=1,m=1;eJxjZWP/\x1b\\")?;
    stream.feed(query)?;
    assert!(stream.take_graphics().is_none());
    stream.feed(b"\x1b_Gm=0;DwABNwES\x1b\\")?;
    let Some(spaceport_backend::SurfaceUpdate::Graphics { rgba, .. }) = stream.take_graphics()
    else {
        return Err(Error::Invalid);
    };
    assert_eq!(&rgba[132..136], &[5, 6, 7, 255]);
    stream.feed(b"\x1b[?1049l")?;
    assert!(
        matches!(stream.take_graphics(),Some(spaceport_backend::SurfaceUpdate::Graphics {rgba,..}) if rgba.is_empty())
    );
    Ok(())
}

#[test]
fn unsupported_sources_or_bad_sizes_never_reach_the_canvas() -> Result<()> {
    for command in [
        "a=T,t=f,f=32,s=1,v=1;AAAA",
        "a=T,a=q,t=f,f=32,s=1,v=1;AAAA",
        "a=T,t=s,f=32,s=1,v=1;AAAA",
        "a=T,t=d,f=32,s=1,v=1;AAAA",
        "a=T,t=d,f=32,s=4096,v=4096;AAAA",
        "a=T,f=32,s=1,v=1,o=z;eJxjZWP/",
    ] {
        let mut stream = Stream::new(42)?;
        stream.feed(&tiles())?;
        stream.take_graphics();
        assert!(
            stream
                .feed(format!("\x1b_G{command}\x1b\\").as_bytes())
                .is_err()
        );
        assert!(stream.take_graphics().is_none());
    }
    Ok(())
}

#[test]
fn leaving_and_reentering_the_alternate_grid_clears_the_previous_canvas() -> Result<()> {
    let seq = b"\x1b[?1049l\x1b[?1049h";
    for split in 0..=seq.len() {
        let mut stream = Stream::new(42)?;
        stream.feed(&tiles())?;
        stream.take_graphics();
        stream.feed(&seq[..split])?;
        stream.feed(&seq[split..])?;
        assert!(
            matches!(stream.take_graphics(),Some(spaceport_backend::SurfaceUpdate::Graphics {rgba,..}) if rgba.is_empty()),
            "split {split}"
        );
    }
    Ok(())
}

#[test]
fn unfinished_tile_is_truncated_at_eof() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&tiles())?;
    stream.feed(b"\x1b_Ga=T,f=32,t=d,i=7,s=1,v=1,o=z,m=1;eJxjZWP/\x1b\\")?;
    assert_eq!(stream.finish(), Err(Error::Truncated));
    Ok(())
}
