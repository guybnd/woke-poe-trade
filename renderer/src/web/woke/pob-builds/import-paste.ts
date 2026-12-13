// The Builds Import box is a one-line <input>, and the browser drops every
// line break from a value pasted into one. A build's .xml pasted there (a
// site's "Copy file contents") needs them: PoB's item text and Notes are
// split by lines. So a paste that is a build file's text skips the input and
// becomes the box's value as it is.
export function pastedBuildFile (e: Pick<ClipboardEvent, 'clipboardData' | 'preventDefault'>): string | null {
  const text = e.clipboardData?.getData('text') ?? ''
  if (!text.trim().startsWith('<')) return null
  e.preventDefault()
  return text
}
