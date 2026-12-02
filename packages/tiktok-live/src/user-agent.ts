/// The user agent every probe presents, and the one the signing environment reports.
///
/// It is a single constant because it is a *matched pair* with the `browser_*` query fields: a
/// probe that sends one and describes another is testing a browser that does not exist.
export const USER_AGENT = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) '
  + 'Chrome/131.0.0.0 Safari/537.36';

/// The Windows agent, for probes that vary the platform deliberately.
export const WINDOWS_USER_AGENT = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) '
  + 'AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36';
