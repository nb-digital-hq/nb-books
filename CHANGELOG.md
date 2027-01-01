# Changelog

All notable changes to NB Books are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.1.3] - 2027-01-01

### Security

- Updated `zbus`, used to talk to the Linux desktop (RUSTSEC-2026-0752).

## [1.1.2] - 2026-12-31

### Fixed

- Resuming an audiobook, changing chapter or jumping back plays from the right place again. With WebKitGTK 2.54.6, the
  current web engine of many Linux distributions, it landed up to ten minutes later and went silent.
- Skipping to the next sentence while it is still being generated no longer stops the live narration.
- Pausing while a sentence is still being generated now keeps it paused. It played anyway, and the narration stayed silent
  afterwards.

## [1.1.1] - 2026-12-30

### Fixed

- Your place is saved when the text at the top of the page is very short, such as a chapter titled "2" or a one-word line of
  dialogue. It stayed on the previous page, on the phone too.
- Turning the page at the end of a section now goes to what comes next in the book. It followed the table of contents,
  so parts the contents do not name were skipped without notice, in most books.
- Chapters that share a file, as in Project Gutenberg books, open where they start instead of at the beginning of the
  file, and “Section 3 of 61”, the outline, the page title and audiobook chapters are the right ones. Audiobooks you
  already made are corrected when you open them. Page lists are no longer counted as chapters.
- Going back from the first page of a chapter opens the previous one at its end, not at its beginning.
- The position bar in “Read on the PC” takes you to that point of the book, instead of treating every chapter as
  equally long.
- “Read on the PC” turns pages even when the reader’s window is covered by another one.
- In split view, the panels of the right-hand book open, and they belong to that book: contents, who’s who, notes,
  look-ups, voice, search and study.
- A bookmark in a PDF or a comic shows as a ribbon on its page.
- The reading bar no longer cuts off where you are, and counts sections instead of chapters: a book’s “Chapter XII” can be
  section 15, after its cover and prologue.
- No light strip next to a comic fitted to the width.
- The first time it opens, NB Books uses the language of your system, or English if it is not one of its three. It always
  started in Spanish.
- In the Linux AppImage, changing the speed of an audiobook no longer changes the pitch of the voice.
- On Linux, NB Books opens on Ubuntu 22.04 and 24.04, Debian 12 and 13, Linux Mint and other distributions of those
  years. The 1.1.0 packages needed a system library that only the newest ones have.
- NB Hub can always install and update NB Books: its catalogue is now renewed every week instead of expiring.

## [1.1.0] - 2026-12-30

### Added

- Study opens on Today: how many cards are due and how long they take, a one-card-at-a-time review session you can
  run entirely from the keyboard, how many cards you already know, your reviews of the last four weeks and what is
  coming this week. No streaks, points or reminders.
- Challenges: quick questions built from your own highlights and looked-up words —which word is missing, which book
  a passage is from, what a word means there— without AI and without keeping score.
- Write your own cards, with an answer or with options, from Today or from any highlighted passage.
- Who’s who, a new reader panel (`N`): the names that repeat in a book, where each one appears, who shares passages
  with whom, and every passage one click away. It only covers what you have read unless you ask for the whole book,
  works without AI, and lets you join two names, remove one, and undo it. It replaces “Names in the book”.
- Your year in books, from your reading profile: every day you read on a calendar, the books you finished, your best
  day and hour, who you read the most and something you highlighted, for any year. You can save it as a tall or
  square picture, made on your computer, choosing whether it carries covers and the passage.
- Bookcase view for the library: your books as spines on a drawn wooden bookcase, coloured from their covers and
  thicker the longer the book is, with six woods and four kinds of decoration.
- Announcers, a new way to read aloud: seventeen natural voices in Spanish, English and Portuguese that run on your
  computer several times faster than you listen. Hear each one before downloading it, choose who reads each language,
  and set their expression, pauses and pitch. They also prepare audiobooks, and voices already downloaded by NB Sound
  are used without downloading them again.
- Every voice in Settings can be heard before choosing it —the system's, the announcers, Kokoro and your own service—
  and choosing one, or changing how the announcers read, plays it right away. Announcers and Kokoro include a recording
  of each voice, so they can be heard before downloading anything. System and Kokoro voices can now be chosen
  there too.
- Read aloud highlights the exact sentence being spoken, keeps it in view and goes on to the next chapter.
- Speed test for every voice and AI model: it runs once when the model is installed, the result is always shown in
  Settings with its date, and “Run speed test again” repeats it whenever you want.
- On-screen narrator: a pixel-art character who reads to you while the voice plays, with a speech bubble that writes
  what is being said. Beside the book on either side, full screen, or in any of the four corners with the text and
  pictures flowing around it, in three sizes and draggable; eight characters you can restyle, six rooms and five seats. Works with every voice and in audiobooks.
- Opening a book on the computer or on the phone tells you when the other one is further ahead, and offers to go there.
- Audiobooks have their own section: a shelf with everything you have prepared, “Keep listening”, and a listening
  view with a large cover, chapters and the text lighting up sentence by sentence as it is spoken. Clicking a
  sentence plays from it, and “Read from here” opens the book at the same place.
- The audiobook keeps playing while you browse, study or change section, with its own bar: 15 seconds back,
  30 forward, previous and next chapter, speed from 0.75x to 2x and media keys.
- Prepare audiobook, on the card of any book in the Library, without opening it first and with its chapters to choose from.
- The phone, as the reader's remote, can close the voice and the narrator, not only pause them, and it also controls
  prepared audio.
- Sleep timer for audiobooks, by minutes or at the end of the chapter, lowering the voice before stopping.
- Each audiobook remembers where you left off, even after preparing it again with another voice.
- Reading position sync over NB Mesh through NB Hub: every 30 seconds it applies the most recent position, answers
  requests and sends local changes, and it asks for the app's backup key by itself.
- `.nbbackup` backups with the per-app key derived by NB Hub, without typing the phrase. The manual phrase is still
  there as a fallback.
- NB Hub libraries vendored with the `full` profile (1.1.0), so the repository builds on its own.
- Spotlight results open with `nb-books://libro/<id>` (`nb-books://archivo/<id>` also works).
- Every purchase in `compras-v1.json` carries `decimales` (ISO 4217; COP = 2) so NB Capital converts the amount
  without ambiguity.
- Suite presence: on start-up NB Books publishes `nb-digital/apps/nb.books.json`, and it recognises the other apps by
  their own file too.
- Health reading from NB SelfCare (optional): NB Books reads its topics and suggests books from your library for each
  one, in Spanish, English and Portuguese.
- Devices warns when the system firewall blocks the phone server (Windows Firewall, `ufw`, firewalld or the macOS
  application firewall) and offers to allow it through the system's own administrator prompt, covering the whole
  8831–8899 port range and mDNS. It is checked when the server is turned on and asked once; it can be retried.
- macOS local network explanation and the `_nbbooks._tcp` Bonjour service declared in the app bundle, in Spanish,
  English and Portuguese.
- Integration with the NB Hub 1.1 ecosystem as removable modules: NB Books publishes the current book, progress,
  pages today, streak, pending reviews and backup status to the NB Hub dashboard, accepts its open and search
  orders, answers suite-wide search and adds its reviews to the Life Agenda. It can be turned off in Settings →
  NB Hub.
- Automatic backups encrypted as `.nbbackup` with the Sovereign Key, optional keychain custody, and restoring an
  encrypted backup onto an empty library.
- AI models are kept in the suite's shared models folder, with existing models moved once, and Settings shows the
  hardware-based recommendation for each model.
- Opt-in features with other suite apps, disabled while the other app is missing: reading goal for NB SelfCare,
  book purchases as expenses for NB Capital and reading music with NB Sound.
- Every author has their own page, like an artist in NB Sound: portrait, books, books in progress and finished,
  and their series, collections and books shown separately. Series and collections open the filtered list and
  “Back to Authors” returns to the page, which is remembered between sessions. Search results open it too.
- “Your reading” adds a history: the last 30 days day by day, the hours and weekdays you read, total time,
  finished books, longest streak, and the books and authors you spent most time with (each author opens their
  page). Everything comes from the reading sessions already stored, with no network and no AI.
- Home greets you by time of day with today's date, and its reading summary leads to your history.

### Changed

- Settings has one entry per topic, like NB Sound: Library, Storage, Search, Voice and audiobooks, Artificial
  intelligence, Appearance, Accessibility, NB Hub, Devices, Shortcuts, Privacy and About. Each one opens its own
  page instead of one long page per category.
- The reading bar keeps play centred in the window: speed moved next to the actions, and the progress row has
  equal columns on both sides of the track.
- In narrow windows the reading bar gives up labels before it squeezes the title or piles up its buttons.
- Prepared audio says who reads it by name, instead of showing the identifiers of the voice and the model.
- Settings: columns reach the bottom of the window, the chosen option stands out, and authors' photos have a single
  control instead of two.

### Fixed

- With two books side by side, reading aloud belongs to one of them: the other no longer interrupts it, and neither
  jumps back to the start of its chapter.
- Books whose chapters share a file no longer close the audiobook panel when choosing chapters: those chapters appear
  together, as they are prepared. In a PDF, preparing one chapter no longer replaces another, and subchapters can be
  chosen too. A book with two copies at the same path in different folders opens its card.
- In PDFs and comics, going to the next page never got past page two, with the keys, the buttons or the phone. Reading a
  PDF aloud now goes on from one page to the next, and reaching the bottom of any page no longer counts as finishing it.
- The text of a PDF can be selected with the mouse, and its highlights and underlines are painted on the page. They were
  saved but never shown, and opening one from Annotations could lead to an earlier page with the same word.
- Reading speeds are written with the decimal mark of the chosen language.
- Minutes today, minutes this week, the streak in Home, and the pages, streak and review agenda published to NB Hub follow
  your local calendar. They used UTC, so west of Greenwich «today» went back to zero in the afternoon and the streak did
  not match Your reading. A streak can also go past a month now.
- Adding a bookmark twice in the same place no longer leaves two, and says you already had one.
- Leaving full screen with its button brings the toolbars back, as Escape already did.
- When covers have to be made again, for example after clearing the cache, the open Library shows them as soon as they
  are ready instead of staying on the plain color.
- Subjects written together in one label of the book (“Novel, Fantasy, Children”) are now separate subjects, so the
  book appears under each one. Books already in the library are updated when the app opens.
- Resizing the window or changing the text while reading by pages kept the page number, not the paragraph, and could
  skip several of them. It now stays on what you were reading.
- Reloading the window with a book open went back to where it was when it was opened; it now stays where you were,
  and the bar keeps the right title and cover.
- Opening a book went back to an earlier paragraph when others began with the same words, and to the start of the chapter
  after listening from the middle of one. It now opens exactly where you were.
- In PDFs, selecting text with the mouse, marks and the sentence being read did not match the words on the page.
- Reading a PDF aloud ran headings into the paragraph below them.
- Pressing play after scrolling away brings back the sentence being read.
- Illustrations inside a figure use the full width of the page, with their caption centered below.
- “Hours left at your pace” no longer counts time with the book open and untouched, which could turn a short story into
  thousands of hours.
- “Prepare audio” has a Listen button, and leads to Audiobooks instead of to the reader's panel.
- Resizing the window no longer cuts the bottom of the cover on the Continue reading card.
- The audiobook bar no longer cuts the title while there is room for it, and fits in the smallest window.
- Notices no longer cover the buttons of the reading and audiobook bars.
- Small files are shown in KB; they used to say “0 MB”.
- On Linux, resuming a paused system voice stayed silent. It now repeats the sentence where it stopped.
- Reading a PDF aloud no longer pauses at the end of every printed line or splits words cut by a hyphen.
- In paged mode, a picture taller than the page was split between two; it now fits on one.
- In books that repeat a passage in two chapters, moving to the second one no longer takes the reading position back
  to the first.
- Highlighting, underlining or noting a short word that repeats on the page now marks the one you selected. It used to
  land on the closest match to the top of the page, even inside another word.
- Removing a book now deletes its prepared audio from disk too. The file used to stay behind, taking up space; what was
  left by books already removed is cleaned up on start.
- Prepared audio no longer opens each chapter by reading the hidden title of its file, which in many books is the title
  of the whole book.
- In a small library the search index never started and the sidebar said there was no room, with plenty of free disk:
  the limit was only a percentage of what the books take. There is now always room for 2 GB, for the index as well as
  for prepared audio.
- The table of contents of some digitised books carried an illustration caption stuck to the chapter («Piling up the
  fire. CHAPTER XI.»). The reader now shows just the chapter, as the audiobooks already did.
- The play button in the reader’s bottom bar now shows and controls prepared audio and the book’s own narration, not
  only the live voice.
- Text over the tinted panels of Profile and the author page is readable in all 100 themes; in most of them the
  contrast was too low.
- Closing a book with Escape saves the exact sentence on screen, the same as the close button, instead of the
  last position at rest, which could be a few paragraphs behind after scrolling.
- Cancelling an audiobook no longer leaves it as if it had been created: nothing is saved, whatever was there before stays,
  and it asks first when part of it is done. One cut short for lack of space now offers to prepare all of it.
- The audiobooks panel opens where it was left (open book, series or collection, and the chosen series or
  collection), across openings and sessions; it no longer falls back to Collection when no book is open.
- In PDFs with adjusted letter spacing, the first letters of some lines were repeated («Vi Vista del puerto») when
  selecting, copying or reading aloud. Each line now comes out whole.
- Reading a PDF aloud, a picture caption is no longer said in one breath with the paragraph below it.
- Zooming in on a page keeps what you were looking at in place, or the sentence being read. The page used to grow from
  its corner.
- Your year colors every day with reading, also those of less than a minute, so the calendar matches the number of days.
- Your reading shows the same percentage of a book as the rest of the app; it could say one more.
- The details of a book kept by NB Books say so, instead of showing a file name of 64 letters and numbers.
- In a narrow window, Home, Settings, Your reading, Your year and the author page rearrange to fit. Their layout for
  that size existed but was never applied.
- Reaching the end of the last chapter always counts as finishing the book: short stories, PDFs and comics with fewer than
  a hundred pages, and books that end with a lone "THE END" fell short.
- The contents, the book map and "Who's who" follow you while they are open. They kept showing where you were when you
  opened them.
- In a narrow window, each voice keeps its buttons on its own line.
- Resuming the voice right after scrolling no longer leaves the sentence cut off at the top of the page.
- `NB_BOOKS_TEST_DIR` now also isolates the suite's shared folders (NB Hub dashboard, bridges, app presence and
  shared AI models). An isolated copy used to publish into the real ones, so its presence pointed at the test
  binary and its dashboard snapshot replaced the installed app's.

### Security

- Updated the libraries used to talk to the system keyring on Linux (`zbus`, `zvariant`) and to check signatures
  (`curve25519-dalek`) to the versions that fix their published advisories.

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
