// ABOUTME: Reads the saved catalog Home shows and says what one read may change.
// ABOUTME: A failed read keeps the catalog, its retained sessions and drafts, and the open screen.
import Foundation

/// One saved-catalog read for the home browser. `HostList.reload()` reads through it before it
/// applies anything, so a read that fails can never hand the browser an empty catalog: applying one
/// retires every retained connection with its draft and closes the session on screen.
///
/// Only a catalog the read really returned is `.applied`, including the empty catalog a first
/// launch returns, which retires nothing because nothing is retained yet. A failed read is
/// `.failed`: the browser keeps the catalog it shows and reconciles nothing, so no connection, draft
/// or presented session goes, and it shows the read's own error as it already does for the other
/// saved-catalog reads it fails.
enum CatalogReload {
    /// The read returned this catalog: show it, then reconcile its saved sessions, retiring every
    /// connection the catalog no longer holds exactly.
    case applied(HostCatalog)

    /// The read failed: keep the catalog, every retained connection with its draft, and the
    /// presented session, and show this error.
    case failed(Error)

    /// Reads the saved catalog once. The read is the caller's, so the failure a reload reports is
    /// the one that read raised rather than a second, differently-timed read of the same store.
    init(read: () throws -> HostCatalog) {
        do { self = .applied(try read()) } catch { self = .failed(error) }
    }
}

extension CatalogReload {
    /// Whether `latest` may replace `current` while a session is open without
    /// reconciling its retained connections and drafts: only the saved status,
    /// observation time or local review markers changed, while the hosts and
    /// every saved session profile stay the same.
    static func adoptsWhileInSession(_ latest: HostCatalog, over current: HostCatalog) -> Bool {
        current.hosts == latest.hosts && current.profiles == latest.profiles
    }
}
