//! Files attached to a prompt, turned into the content blocks the agent
//! accepts: a picture as an image, a text file as embedded text, anything
//! else (or anything too large) as a link to the file. Reads are bounded,
//! and a file that cannot be read when the prompt goes out becomes a link.
//!
//! Every attachment that does not go the way it was attached comes back with
//! the reason, so the transcript can say what the request did not carry
//! rather than showing the file as sent.

use std::{
    fs::File,
    io::Read,
    path::{Component, Path, PathBuf, Prefix},
};

use acp::v1 as wire;
use base64::Engine as _;
use spaceport_chat_protocol::{Attachment, Image, ImageType, MAX_IMAGE_DATA, MAX_PROMPT_SIZE};

/// Bytes of a text file embedded in a prompt; a larger one is linked. The
/// file is sent as prompt text, so it takes the same bound as a prompt typed
/// into the composer.
const MAX_TEXT: u64 = MAX_PROMPT_SIZE as u64;
/// Bytes of an image read, so its base64 fits [`MAX_IMAGE_DATA`].
pub(crate) const MAX_IMAGE: u64 = (MAX_IMAGE_DATA / 4 * 3) as u64;

/// What the agent said it takes in a prompt besides text and links.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Accepts {
    pub(crate) embedded: bool,
    pub(crate) image: bool,
}

/// What a request does not carry of an attachment, as the transcript says
/// it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Loss {
    /// A picture the agent's handshake says it cannot take.
    PictureUnsupported,
    /// A file the agent's handshake says it does not read embedded.
    EmbeddedUnsupported,
    /// Past the bytes a prompt reads of a file.
    TooLarge,
    /// Gone or unreadable when the prompt went out.
    Unreadable,
    /// A picture the agent left out to keep its request inside the bytes
    /// its provider takes.
    Omitted,
}

impl Loss {
    /// Why the attachment did not go the way it was attached, in the words
    /// the transcript shows.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::PictureUnsupported => "this agent takes no images",
            Self::EmbeddedUnsupported => "this agent reads no embedded files",
            Self::TooLarge => "larger than a prompt carries",
            Self::Unreadable => "unreadable when the prompt went out",
            Self::Omitted => "past the pictures one request carries",
        }
    }
}

/// What the transcript says of the files a prompt did not carry the way
/// they were attached, each with its reason.
pub(crate) fn unsent(losses: &[(String, Loss)]) -> String {
    let listed: Vec<String> = losses
        .iter()
        .map(|(name, loss)| format!("{name} ({})", loss.reason()))
        .collect();
    format!("Not sent as attached: {}.", listed.join(", "))
}

/// An attachment as it goes to the agent, with the picture the transcript
/// shows when it went as one, and what it lost when it went as something
/// else.
pub(crate) struct Prepared {
    pub(crate) block: wire::ContentBlock,
    pub(crate) image: Option<Image>,
    pub(crate) loss: Option<Loss>,
}

/// Symlinks followed while resolving one path, Linux's `MAXSYMLINKS`.
const MAX_SYMLINKS: usize = 40;

/// Whether `path` may name a network share or device rather than a local file.
/// On Windows only a drive letter is known to be local; elsewhere `/net` is
/// the automounter host map and `//` / `\\` are share prefixes.
pub(crate) fn is_network(path: &Path) -> bool {
    let raw = path.as_os_str().to_string_lossy();
    if raw.starts_with("//") || raw.starts_with("\\\\") {
        return true;
    }
    match path.components().next() {
        Some(Component::Prefix(prefix)) => {
            !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        }
        _ => cfg!(unix) && path.starts_with("/net"),
    }
}

/// Resolves `path` one symlink step at a time, refusing network paths before
/// anything follows them and bounding symlink depth.
pub(crate) fn real_local_path(path: &Path) -> Option<PathBuf> {
    if is_network(path) {
        return None;
    }
    let start = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };
    if is_network(&start) {
        return None;
    }
    let mut resolved = PathBuf::new();
    let mut pending: Vec<_> = start
        .components()
        .map(|component| component.as_os_str().to_owned())
        .collect();
    pending.reverse();
    let mut followed = 0;
    while let Some(part) = pending.pop() {
        let component = Path::new(&part).components().next()?;
        match component {
            Component::CurDir => continue,
            Component::ParentDir => {
                resolved.pop();
                continue;
            }
            Component::RootDir | Component::Prefix(_) => resolved.push(&part),
            Component::Normal(name) => resolved.push(name),
        }
        if is_network(&resolved) {
            return None;
        }
        if matches!(component, Component::Prefix(_)) && !pending.is_empty() {
            continue;
        }
        if !std::fs::symlink_metadata(&resolved).ok()?.is_symlink() {
            continue;
        }
        followed += 1;
        if followed > MAX_SYMLINKS {
            return None;
        }
        let target = std::fs::read_link(&resolved).ok()?;
        if is_network(&target) {
            return None;
        }
        resolved.pop();
        pending.extend(
            target
                .components()
                .rev()
                .map(|component| component.as_os_str().to_owned()),
        );
    }
    Some(resolved)
}

/// Whether `attachment` names a file this program can send: an absolute
/// path to a local regular file.
pub(crate) fn readable(attachment: &Attachment) -> bool {
    let path = Path::new(&attachment.path);
    path.is_absolute()
        && real_local_path(path)
            .and_then(|real| std::fs::metadata(real).ok())
            .is_some_and(|metadata| metadata.is_file())
}

pub(crate) fn prepare(attachment: &Attachment, accepts: Accepts) -> Prepared {
    let path = PathBuf::from(&attachment.path);
    let loss = match image_type(&path) {
        // A picture the agent takes goes as itself.
        Some(kind) => match picture(&path, kind, accepts.image) {
            Ok(image) => {
                let block = wire::ContentBlock::Image(wire::ImageContent::new(
                    image.data.clone(),
                    kind.mime(),
                ));
                return Prepared {
                    block,
                    image: Some(image),
                    loss: None,
                };
            }
            Err(loss) => loss,
        },
        None => match text(&path) {
            // A file the agent reads embedded goes as its own text.
            Ok(Some(text)) if accepts.embedded => {
                let contents = wire::TextResourceContents::new(text, uri(&path));
                return Prepared {
                    block: wire::ContentBlock::Resource(wire::EmbeddedResource::new(
                        wire::EmbeddedResourceResource::TextResourceContents(contents),
                    )),
                    image: None,
                    loss: None,
                };
            }
            Ok(Some(_)) => Loss::EmbeddedUnsupported,
            // A link is the only way a file that is not text can go.
            Ok(None) => return linked(attachment, &path, None),
            Err(loss) => loss,
        },
    };
    linked(attachment, &path, Some(loss))
}

/// The picture at `path`, when the agent takes pictures and the file fills
/// a prompt's bytes.
fn picture(path: &Path, kind: ImageType, wanted: bool) -> Result<Image, Loss> {
    if !wanted {
        return Err(Loss::PictureUnsupported);
    }
    let bytes = read(path, MAX_IMAGE)?;
    // A file of no bytes is no picture, whatever its name says.
    if bytes.is_empty() {
        return Err(Loss::Unreadable);
    }
    Image::new(
        kind.mime(),
        base64::engine::general_purpose::STANDARD.encode(bytes),
    )
    .ok_or(Loss::Unreadable)
}

/// `attachment` as a link the agent opens itself, saying what it lost when
/// `loss` names it.
fn linked(attachment: &Attachment, path: &Path, loss: Option<Loss>) -> Prepared {
    Prepared {
        block: wire::ContentBlock::ResourceLink(wire::ResourceLink::new(
            attachment.name(),
            uri(path),
        )),
        image: None,
        loss,
    }
}

pub(crate) fn image_type(path: &Path) -> Option<ImageType> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    ImageType::from_mime(&format!("image/{extension}"))
}

/// The whole file, when it is a local regular file of at most `limit` bytes;
/// otherwise the reason a prompt cannot carry it.
pub(crate) fn read(path: &Path, limit: u64) -> Result<Vec<u8>, Loss> {
    let real = real_local_path(path).ok_or(Loss::Unreadable)?;
    let file = open_without_blocking(&real).map_err(|_| Loss::Unreadable)?;
    if !file.metadata().map_err(|_| Loss::Unreadable)?.is_file() {
        return Err(Loss::Unreadable);
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Loss::Unreadable)?;
    if bytes.len() as u64 > limit {
        return Err(Loss::TooLarge);
    }
    Ok(bytes)
}

#[cfg(unix)]
fn open_without_blocking(path: &Path) -> std::io::Result<File> {
    use rustix::fs::{Mode, OFlags};
    let flags =
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NOFOLLOW;
    Ok(rustix::fs::open(path, flags, Mode::empty())?.into())
}

#[cfg(not(unix))]
fn open_without_blocking(path: &Path) -> std::io::Result<File> {
    File::open(path)
}

/// The file's own text, `None` when its bytes are not text.
fn text(path: &Path) -> Result<Option<String>, Loss> {
    let bytes = read(path, MAX_TEXT)?;
    Ok(String::from_utf8(bytes)
        .ok()
        .filter(|text| !text.contains('\0')))
}

fn uri(path: &Path) -> String {
    url::Url::from_file_path(path)
        .map_or_else(|()| format!("file://{}", path.display()), String::from)
}

#[cfg(test)]
mod tests;
