// ABOUTME: Leaves the oldest pictures out of a pi request that is too big in bytes.
/**
 * pi sends every picture its session stores with each request and compacts by
 * tokens, so a long conversation of screenshots can sit inside the token
 * budget while the request itself is tens of megabytes and the provider
 * refuses it with `413 request_too_large`. This extension hands pi a copy of
 * the conversation whose oldest pictures are left out once their bytes pass
 * the bound. What the session stores, and what a person sees, is untouched.
 */

/** Base64 bytes of pictures one request may carry. */
export const MAX_PICTURE_BYTES = 16 * 1024 * 1024;

/** The base64 length of an image part, and 0 for anything else. */
function pictureBytes(part) {
  return part?.type === "image" && typeof part.data === "string" ? part.data.length : 0;
}

/**
 * `messages` with its oldest pictures left out until the rest fit `limit`, in
 * the order they came. A message left with no content at all goes too, as pi
 * would send it as nothing.
 */
export function trimPictures(messages, limit = MAX_PICTURE_BYTES) {
  const pictures = [];
  for (const message of messages) {
    if (!Array.isArray(message.content)) continue;
    for (const part of message.content) {
      const bytes = pictureBytes(part);
      if (bytes > 0) pictures.push({ part, bytes });
    }
  }
  let total = pictures.reduce((sum, picture) => sum + picture.bytes, 0);
  if (total <= limit) return messages;
  const dropped = new Set();
  for (const picture of pictures) {
    if (total <= limit) break;
    total -= picture.bytes;
    dropped.add(picture.part);
  }
  const trimmed = [];
  for (const message of messages) {
    if (!Array.isArray(message.content)) {
      trimmed.push(message);
      continue;
    }
    const content = message.content.filter((part) => !dropped.has(part));
    if (content.length === message.content.length) {
      trimmed.push(message);
    } else if (content.length > 0) {
      trimmed.push({ ...message, content });
    }
  }
  return trimmed;
}

export default function trimPictureRequests(pi) {
  pi.on("context", (event) => ({
    messages: trimPictures(event.messages ?? []),
  }));
}
