# NB Books

<p align="center">
  <img src="docs/assets/branding/NB_Books.svg" alt="NB Books" width="112" height="112">
</p>

<p align="center">
  <strong>Read, organise and study your whole library. On your machine, and nowhere else.</strong>
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue.svg"></a>
  <img alt="Version 1.1" src="https://img.shields.io/badge/version-1.1-informational.svg">
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
  <img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-runtime-orange.svg">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-interface-ff3e00.svg">
  <img alt="Zero telemetry" src="https://img.shields.io/badge/telemetry-none-success.svg">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a>
</p>

---

## TL;DR

NB Books is a free, open-source desktop application that brings together what is usually spread across a library
manager, an EPUB reader, a PDF reader, a dictionary, a translator and a notes app. It handles libraries of
**hundreds of thousands of documents** without freezing, keeps every file where you put it, works **fully
offline**, requires **no account**, and sends **nothing** anywhere unless you explicitly allow a specific host for
a specific purpose. It is part of the NB Digital community suite, under the Apache 2.0 licence.

## Why NB Books

Reading and studying digitally usually means juggling five tools that do not talk to each other, a cloud account
that holds your notes hostage, and a library manager that copies your files into its own folders. NB Books
replaces the friction between those tools rather than competing with each one feature by feature:

* **Your files stay where they are.** Folders are referenced, not copied. Nothing is duplicated, renamed or moved.
* **Your notes are yours.** Highlights and annotations are anchored to the text, survive re-imports and new
  editions, and export to open formats.
* **Built for large libraries.** Sorting, filtering and search run in SQLite, results are always bounded, and
  derived data (index, covers) is capped at a fraction of the library's size.

## Features

| Area | What you get |
|---|---|
| **Reading** | EPUB, PDF and comic archives (CBZ) in one reader; paginated and scroll modes; split view; immersive mode; per-book typography; table of contents and "where am I" for screen readers |
| **Library** | Referenced folders, content-based identity (a file moved or renamed is still the same work), duplicate detection, shelves, collections, series, subjects and tags; every author has a page with their series, collections and books; a bookcase view with your books as spines on wooden shelves |
| **Metadata** | Internal EPUB metadata, Calibre library import, optional online lookup of covers and metadata (with consent) |
| **Annotations** | Highlights, underlines, strokes, bookmarks and notes, anchored by position-independent locators; export of annotations |
| **Study** | Today, with the cards due and a review session you can run from the keyboard; challenges made from your own highlights, without AI; your own cards, linked notes with backlinks, note boards, vocabulary from looked-up words and spaced repetition |
| **Who’s who** | The names that repeat in a book, where each one appears and who shares passages with whom, only as far as you have read, without AI |
| **Your reading** | Your month of history, the hours you read, the books and authors you spent most time with, and your year in books, which you can save as a picture |
| **Search** | Full-text search across the library and inside a document; optional semantic search with a local model |
| **Look up** | Online encyclopedia and translation with explicit network consent; saved vocabulary remains local |
| **Read aloud** | Seventeen natural announcers in Spanish, English and Portuguese that run on your computer, the system’s voices, Kokoro or your own service; the sentence being spoken lights up; hear any voice before downloading it |
| **On-screen narrator** | A pixel-art character who reads to you, beside the book, full screen or in a corner with the text flowing around it; eight characters, six rooms and five seats |
| **Audiobooks** | Prepare a chapter or a whole book and listen with the text following the voice, chapters, speed and a sleep timer, while you browse or study |
| **Local AI (optional)** | Local embedding and generative models running on your CPU, downloaded only on request; external providers only if you configure them |
| **Interface** | Material 3 in three design languages (Tonal, Soft and Crisp) and the 100 themes of the suite, light, dark and paper; Spanish, English and Portuguese; full keyboard navigation |
| **Phone** | Optional companion app, NB Books Mobile: choose which books and audiobooks reach your phone, read, listen and annotate there, and everything syncs back over your local network; the phone can also be the remote of the reader |
| **Portability** | Export and import of the entire library state; configurable automatic backups (including shared frequency management via NB Hub); diagnostics bundle redacted by design |

## Privacy guarantees

NB Books follows a **local-first** model, and these guarantees are enforced by code and by automated checks,
not by promises. The full statement is in [PRIVACY.md](PRIVACY.md).

* **Zero telemetry.** No analytics, no crash reporting, no usage tracking. Logs stay on your disk and are redacted:
  they never contain paths, titles, authors or text from your documents.
* **One network gate.** Every outgoing connection passes through a single module that checks offline mode and a
  per-host, per-purpose consent; with no consent, nothing leaves. Any network client outside that module fails the
  build checks.
* **No account, no paywall.** Every feature works without signing in.
* **Your secrets in your keyring.** API keys for optional services are stored in the operating system's keyring.

## Architecture at a glance

```mermaid
flowchart LR
  UI["Interface<br/>SvelteKit 3 + Svelte 5<br/>Material 3"] -- "typed IPC<br/>(generated bindings)" --> RT["Runtime<br/>Rust + Tauri 2"]
  RT --> DB[("SQLite (WAL)<br/>catalogue, annotations,<br/>full-text index")]
  RT --> FS["Your folders<br/>(referenced, read-only)"]
  RT --> AI["Local models<br/>embeddings, generation, voice"]
  RT --> NET{{"net.rs<br/>single network gate"}}
  NET -. "only with explicit consent" .-> WEB(("Internet"))
```

More detail in [docs/architecture](docs/architecture/README.md) (Spanish).

## Screenshots and video

[![A short tour of NB Books](docs/assets/screenshots/demo-poster.webp)](docs/assets/video/nb-books-demo.mp4)

*A short tour, recorded in the application itself at 60 fps ([MP4](docs/assets/video/nb-books-demo.mp4)).*

| Home | Library | Bookcase |
|---|---|---|
| ![Home: the book in progress, your reading and what to continue](docs/assets/screenshots/home.webp) | ![Library: covers in a grid, filters and the details of a book](docs/assets/screenshots/library.webp) | ![Bookcase: the books as spines on wooden shelves](docs/assets/screenshots/bookcase.webp) |

| Reader | On-screen narrator | Audiobooks |
|---|---|---|
| ![Reader: the contents and the book map beside the text](docs/assets/screenshots/reader.webp) | ![A character reads the book from a corner, with the text flowing around it](docs/assets/screenshots/narrator.webp) | ![An audiobook playing: the narrator and the text following the voice](docs/assets/screenshots/audiobooks.webp) |

| Who’s who | Study | Your year |
|---|---|---|
| ![Who’s who: the characters of the book and who shares passages with whom](docs/assets/screenshots/whos-who.webp) | ![Study: the cards due today, challenges and your progress](docs/assets/screenshots/study.webp) | ![Your year in books: every day you read, on a calendar](docs/assets/screenshots/your-year.webp) |

| Split view | Full-text search | Comics and PDF |
|---|---|---|
| ![Two books side by side](docs/assets/screenshots/split-view.webp) | ![Search inside every book, offline](docs/assets/screenshots/search.webp) | ![A comic open in the reader](docs/assets/screenshots/comics.webp) |

| Immersive reading | Themes | Voices |
|---|---|---|
| ![Only the text, without the interface](docs/assets/screenshots/immersive.webp) | ![Appearance: design languages and themes](docs/assets/screenshots/themes.webp) | ![Settings: announcers you can hear before choosing them](docs/assets/screenshots/settings.webp) |

| Your reading |
|---|
| ![Your reading: the local profile and reading activity](docs/assets/screenshots/your-reading.webp) |

The library in these images is made of public-domain works in the editions of Project Gutenberg, and *Starlight
Harbor*, a comic drawn for this demonstration. The profile is fictional.

## Quick install

Download the package for your distribution from the release page and verify it against `SHA256SUMS` and its
Ed25519 signature `SHA256SUMS.sig` (see [releases](docs/developer/deployment/releases.md)).

| Distribution | Package |
|---|---|
| Debian, Ubuntu and derivatives | `.deb` |
| Fedora, openSUSE and derivatives | `.rpm` |
| Arch and any other distribution | `.tar.gz` (uses the system WebKitGTK) |
| Portable, no installation | AppImage |

They need Ubuntu 22.04, Debian 12, Linux Mint 21 or a distribution just as recent (glibc 2.35).

Linux is the verified platform. Windows (`-setup.exe` or `.msi`; `-avx2` for AVX2 processors, `-cuda` for NVIDIA
GPUs) and macOS on Apple Silicon (`.dmg`; `-metal` for GPU acceleration) are published **untested on real
hardware**. They carry no Apple or Microsoft signature, so macOS asks you to allow the app the first time and
Windows shows a SmartScreen warning. Reports from those platforms are welcome.

To build from source:

```bash
just setup      # or: pnpm install && pnpm exec playwright install chromium && pnpm pdfium
just dev        # run in development mode
just package-linux
```

Requirements and details: [developer setup](docs/developer/setup.md) and
[Linux deployment](docs/developer/deployment/linux.md).

## Documentation

| If you want to... | Read |
|---|---|
| Use the application | [User guide](docs/user/README.md) |
| Evaluate it for an institution | [Institution](docs/institution/README.md) |
| Understand how it is built | [Architecture](docs/architecture/README.md) |
| Know why it is built this way | [ADR](docs/adr/README.md) |
| Contribute | [CONTRIBUTING.md](CONTRIBUTING.md) and [developer guide](docs/developer/README.md) |
| Work on it with an AI agent | [AGENTS.md](AGENTS.md) |

## Contributing, security and conduct

Contributions are welcome under the Developer Certificate of Origin (`git commit -s`); see
[CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
Participation is governed by the [Code of Conduct](CODE_OF_CONDUCT.md).

## Licence and trademarks

Apache License 2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE). The names "NB", "NB Digital" and "NB Books" and
their logos are not licensed under Apache 2.0; see [TRADEMARKS.md](TRADEMARKS.md). To cite the project, use
[CITATION.cff](CITATION.cff).
