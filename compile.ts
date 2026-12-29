/** Independent reference for the single plain-text heading. */
export function compile(next: string): string {
  if (new TextEncoder().encode(next).length > 64) {
    throw new RangeError("heading exceeds 64 UTF-8 bytes");
  }
  const text = next.replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
  return `<h1>${text}</h1>`;
}
