# Changelog

All notable changes to NB Books are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-11

First release of NB Books.

### Added

- Reader for EPUB, PDF and comic archives (CBZ) with paginated and continuous modes, split view, immersive reading
  and per-book typography.
- Referenced library with content-based identity, duplicate detection, shelves, collections, authors, series and
  subjects, and import of Calibre libraries. Adding books never copies, renames or moves the files.
- Book details with manual correction of metadata and removal from the library, which never deletes the referenced
  file. Metadata and covers are also read from PDF and from `ComicInfo.xml` in CBZ.
- Author photos, alphabetical anchors in large libraries and an audiobook view that remembers its mode.
- Annotations anchored by locator, linked notes, note boards, vocabulary and spaced repetition.
- Full-text search across the library and inside a document, and optional semantic search with a local model.
- Online encyclopedia and translation with explicit consent.
- Read aloud with system voices, a local neural voice and audio prepared in advance.
- Optional local AI for study features, and external providers only if you configure them.
- Optional server for NB Books Mobile on the local network, off by default: pairing by QR code or code with the
  certificate pinned by its fingerprint, choice of which books reach the phone, sync of positions, annotations, notes
  and reviews without overwriting each other, live search and "Read on the PC", which turns the phone into the
  reader's remote.
- Suite shell shared with NB Sound, NB SelfCare and NB Hub: collapsible sidebar, 100 themes, Tonal, Soft and
  Crisp design languages, interface scale from 75 % to 150 %, local fonts and Spanish, English and Portuguese.
- Integration with NB Hub, which can install, update and remove a copy of NB Books from its signed catalog and
  share the automatic backup frequency.
- NB Hub stays running in the background while NB Books is open and is restarted if it stops, unless it was
  closed from its own menu. Without NB Hub installed, NB Books works on its own.
- A single network gate with offline mode and consent per server and purpose; no telemetry.
- Linux packages (`.deb`, `.rpm`, `.tar.gz` and AppImage) signed with Ed25519. Each carries two builds of the
  program: the universal one, for any x86-64 processor, and the fast one, **only for AVX2-capable processors**
  (Intel since 2013, AMD since 2015), which makes local AI about ten times faster. The fast build is used at start
  when the processor supports it.
- **Untested on real hardware** builds for Windows (universal, fast with AVX2 and CUDA), macOS on Apple Silicon
  (standard and Metal) and Linux with CUDA (`.deb` and `.rpm`; the CUDA builds need the NVIDIA driver and CUDA 12),
  in the same signed checksum list. They carry no Apple or Microsoft signature: macOS asks you to authorize the app
  when you open it and Windows shows the SmartScreen warning. Reports from those platforms are welcome.
