# Changelog

Notable changes to `todo`, most recent first.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Below 70 columns the filter panel that `Tab` shows in place of the list takes the full width instead of 22 columns: its counts stand at the right edge, and a name too long for it ends with `…`. See [Interactive list](docs/interactive-list.md#filter-panel).

### Fixed

- The `Due` entry of the filter panel is red only when a task it shows is overdue: an overdue Sleeping task no longer turns it red. See [Interactive list](docs/interactive-list.md#filter-panel).
- The help opened from the list of the history titles its first section `HISTORY` and lights it, as the status bar names that mode, instead of `LIST`. See [Interactive list](docs/interactive-list.md#help).

## [0.10.0] - 2026-12-19

### Added

- Each release carries a binary for macOS on Apple Silicon, which `brew install matthieuelie/tap/todo` installs.

### Changed

- In a terminal of fewer than 70 columns the interactive list is alone, over the full width, and `Tab` shows the filter panel in place of the list, `Tab` or `Enter` bringing the list back; from 70 columns the panel and the list stay side by side. See [Interactive list](docs/interactive-list.md#screen).
- In a list card narrower than 64 columns a pending row of the interactive list drops its creation date, then its priority badge under 53 columns, so the text keeps its room; `todo list` is unchanged. See [Interactive list](docs/interactive-list.md#screen).
- A row of the interactive list wider than its card, a history row included, ends with `…` where it is cut instead of stopping short; a row that fits has none, and `todo list` is unchanged. See [Interactive list](docs/interactive-list.md#screen).
- In a terminal of fewer than 40 columns or fewer than 10 rows the interactive list shows `terminal too small, 40x10 needed` in place of the whole screen, the status bar included, and `q` or `Ctrl-C` quits from it; at 40×10 the list is drawn. See [Interactive list](docs/interactive-list.md#screen).
- An empty interactive list says `nothing to do, o adds a task`, so the first key to press is on screen; `no matching task` and `nothing done` are unchanged, and `todo list` still says `nothing to do`. See [Messages](docs/messages.md#interactive-list).
- The status bar says `HISTORY` when the history has the keys and `PANEL` when the filter panel has them; the due date of the day is underlined in the list, the details and `todo list`, late staying bold; and the frame that gets the keys, a card or a floating window, is thick (`┏━┓`) while the others stay rounded, in every theme, so none of them rests on colour alone. See [Interactive list](docs/interactive-list.md#screen).

### Fixed

- `gx` refuses a value that starts with `-` and opens nothing, so a task file cannot hand an option to the program of `[open]`. See [`[open]`](docs/config.md#open).
- `yy` copies a task with each character that `todo list` shows as `�` replaced by it, and `gx` refuses a value that holds one, so bidi and zero-width characters do not travel unseen.
- A crash of the interactive list no longer leaves the shell with bracketed paste on and the cursor in the list's shape.
- A save refused while the file cannot be read either no longer drops the task `x` completed from the list: the list goes back to the last text the file held, and the next save keeps the task. See [Messages](docs/messages.md#interactive-list).
- A popup validation refused because the file cannot be read now leaves the popup open with its text, instead of closing it and losing what was typed.
- `yl` on an empty text in the editor no longer closes the list on a panic: it copies nothing and leaves the text and the cursor as they were.
- `p Space`, in the interactive list and in its popup, no longer removes the priority of `(A) x ray appointment`, which would have made it a done task, or of `(A) (B) foo`, which would have given it the priority B: it says `Cannot remove the priority: its text starts with x` or `… starts with (B)` and keeps the task as it was. See [Messages](docs/messages.md#interactive-list).
- `todo do` and `todo archive` say `(done.txt already holds the task)` instead of `(file left unchanged)` when `done.txt` took the tasks and the task file could not be saved. See [Messages](docs/messages.md).
- The documentation no longer says an existing task file keeps its permissions: each write removes its group and other permissions. See [Commands](docs/commands.md).

## [0.9.3] - 2026-12-10

### Changed

- In a terminal of fewer than 30 rows the interactive list hides its details card and takes the whole height, so eleven tasks in four priority groups fit at 80×24; from 30 rows the card grows with a long text only into the rows the list leaves empty, ending it with `…`, so the list no longer moves under the cursor, and it leaves out the `Priority` label of a task with no priority and the `Due` label of a task with no `due:`. See [Interactive list](docs/interactive-list.md#details-card).

## [0.9.2] - 2026-11-19

### Changed

- When the last task of the entry selected in the filter panel of the interactive list goes, by `x`, `dd`, an edit, `u`, `Ctrl-R`, a reopen or a reload of the changed file, the panel goes back to `All tasks` instead of showing an empty list until `Esc`; an edited task it shows again is said updated, not hidden by the filter. See [Interactive list](docs/interactive-list.md#filter-panel).

## [0.9.1] - 2026-11-18

### Changed

- The keys of the popup's editor and of the list are named in enums instead of characters; nothing in the commands or the list changes.

## [0.9.0] - 2026-11-17

### Added

- A `t:2026-11-18` in a pending task puts it to sleep until that day: `todo list`, with or without terms or `--due`, leaves it out, and `todo list --sleeping` lists only the sleeping tasks; `do`, `remove` and `edit` still act on them.
- The interactive list leaves the sleeping tasks out of `All tasks`, `Due`, `Waiting`, the projects and the contexts, and shows them under a new `Sleeping` entry of the filter panel; typing `t:` in the popup opens the date picker, as `due:` does. See [Line format](docs/line-format.md#recognised-keys).
- `gx` on a task of the interactive list runs the program that a new `[open]` table of `config.toml` sets for the key of one of its key:value, such as `ticket = "~/.config/todo/open-ticket"` for `ticket:audit-03/09`: the first key:value of the line with a program set is opened, its value is the program's only argument, and the task's projects and contexts arrive in `TODO_PROJECTS` and `TODO_CONTEXTS`; the program runs without a shell, detached from the list, which does not wait for it.
- `gx` says in the status bar `No key:value of the task has a program under [open]` when nothing on the task has a program, and `Could not open <program path>: <reason>` when the program cannot be started; it works in the history too, and the help lists it. See [Configuration](docs/config.md#open) for an example program.
- `todo list --done --since 2026-11-10` lists the tasks of `done.txt` completed on that day or after, in the order and with the numbers of the file, and combines with terms; a line without a completion date is left out, and `--since` is refused without `--done`, with `--due` or `--sleeping`, or with a value that is not a `YYYY-MM-DD` date. See [Listing](docs/listing.md#done-since-a-date).

## [0.8.4] - 2026-11-17

### Changed

- The list no longer reads the task file and redraws four times a second at rest: it reads the file when its modification date or size changes, and redraws on a key, a reload, a toast expiring or a new day.
- The code of `todo list` is split out of the code of the other commands; nothing in the commands or the list changes.

### Fixed

- The list puts bracketed paste and the cursor shape back when its loop ends on an error, instead of leaving them on in the shell.
- `do`, `archive` and `x` append to `done.txt` by reading only its last byte, so a `done.txt` holding a byte that is not UTF-8 or larger than 10 MiB no longer makes them fail.
- A rewrite of the file keeps the priority of a done line, so `x (A) 2026-01-01 foo` no longer turns into `x 2026-01-01 foo`, whose creation date read as a completion date.
- `Enter` then `Enter` on a task whose line holds a tab or another control character no longer rewrites the file and says `No changes to save`.
- The toast of `r` in the history says `Task reopened, press H then u to undo`, since `u` is refused in the history.
- The help no longer panics when it opens on a terminal one or two columns wide.
- A key that writes, pressed while the task file cannot be read, is refused and leaves the list as it was, instead of showing a change the file does not have.

## [0.8.3] - 2026-11-08

### Added

- `y` in the popup's normal mode copies to the clipboard what `d` would delete with the same motion or object (`yw`, `ye`, `y$`, `yt:`, `yiw`, `yaw`, `yy`…), and the toast says `Copied to the clipboard`; an empty range says `Nothing to copy` and leaves the clipboard alone.
- `v` in the popup's normal mode starts a selection shown in reverse video, which `h l 0 $ w W b B e E f F t T ; ,` extend and `y` copies, `Esc` or `v` dropping it; the status bar says `VISUAL` and the help gains a `VISUAL` section.

## [0.8.2] - 2026-11-05

### Added

- `todo edit` takes a term in place of the task number, `todo edit ticket:demo/02 "<line>"`: the one pending task the term matches, case-insensitive as in `list`, is replaced; no match or several write nothing and fail with their count, as `no pending task matches ticket:demo/02` or `3 pending tasks match ticket:demo/0`.

## [0.8.1] - 2026-11-03

### Changed

- `todo` needs Rust 1.89 or later to build; nothing in the commands or the list changes.

## [0.8.0] - 2026-10-31

### Changed

- The messages of the status bar are toasts: they take the place of the filters for three seconds whatever keys are pressed, a new one replacing the old, in green for what was done, grey for what was only said and red for a refusal, with a Nerd Font icon when `icons = true`; their words are rewritten as sentences, as `Task copied to the clipboard` and `Task reopened, press u to undo`.
- Each change to the tasks in the list is confirmed with a toast, as `Task added, press u to undo`, `Task done, press u to undo`, `Task deleted, press u to undo` and `Priority set to B, press u to undo`; the popup says `Changes discarded` when `Esc` drops a changed text and `No changes to save` when `Enter` finds the line as it was.
- `?` shows the keys from the filter panel, the popup's normal mode and its calendar as well as from the list, and closing them goes back to where they were opened; the key help gains a `SEARCH` section and the `Enter` save line of the popup's normal mode.
- The key help is laid out in two columns when the terminal is wide enough, with each mode's name in a block like the status bar's and the one it was opened from lit; it keeps one scrolling column on a narrow terminal.
- The status bar no longer lists the keys of each mode: the mode and filters stay on the left, the message sits in the middle (peach, red for a refusal), and the keys of a command under way then `? help` sit on the right, except in `INSERT`, `SEARCH` and in the help, which shows a `HELP` block.

### Fixed

- The line and paragraph separators (U+2028, U+2029) are treated like the bidi and zero-width characters: `todo add` and `todo edit` refuse them, `todo list` and the TUI show `�`, and a paste in the popup or the search turns them into a space.
- `todo.txt` and `done.txt` are refused above 10 MiB (`could not read <path>: larger than 10 MiB`) instead of being read whole, and the list's undo history keeps the last 100 changes.
- A reload of the file drops a command under way, in the list or the help: `d`, a change to the file on disk, then `d` no longer deletes the task under the cursor, which may not be the one the first `d` was pressed on.

## [0.7.3] - 2026-10-24

### Changed

- The code of the task line's editor is split into one file per area; nothing in the commands or the list changes.
- The code of a task line and of the filter of `todo list` is split into one file per area; nothing in the commands or the list changes.
- The code of the commands and of the full-screen loop is split out of `main`; nothing in the commands or the list changes.

## [0.7.2] - 2026-10-23

### Changed

- The code that handles the list's keys and state is split into one file per area; nothing in the commands or the list changes.

## [0.7.1] - 2026-10-20

### Changed

- The code of the list's screen is split into one file per area; nothing in the commands or the list changes.

## [0.7.0] - 2026-10-20

### Changed

- The default theme is `terminal`, which follows the terminal's own ANSI colours, so the list takes its theme and needs no 24-bit colour. `name = "catppuccin-mocha"` in `config.toml` gives the previous look. The pick in the completion list is bold in every theme, since `terminal` has no background for it.

### Added

- `icons = true` in `[theme]` shows Nerd Font icons in the panel and the details. See [Configuration](docs/config.md).
- The list and `todo list` on a terminal respect `NO_COLOR`: with no `name` in `config.toml`, no colour is shown, only bold and strike-through. A `name` in the config wins. See [Configuration](docs/config.md#no_color).
- A late `due:` date is bold in the list, its details and `todo list`, in every theme, besides its colour.
- `todo` reads `config.toml` in `$XDG_CONFIG_HOME/todo/`, or `~/.config/todo/`, with a `[theme]` section whose `name` is `terminal`, `catppuccin-latte`, `catppuccin-frappe`, `catppuccin-macchiato` or `catppuccin-mocha`. A file that is malformed or holds an unknown name, key or section is refused, with its path and line, by every command and by `todo` with no command on a full-screen message. See [Configuration](docs/config.md).

## [0.6.2] - 2026-10-19

### Changed

- The locked dependencies are updated to their latest versions that build with Rust 1.88; nothing in the commands or the list changes.

## [0.6.1] - 2026-10-17

### Fixed

- When `u` or `r` brings a task back and it cannot leave `done.txt` (`… but done.txt still holds the task`), the `u` and `Ctrl-R` history is cleared, so that `u` and `Ctrl-R` answer `nothing to undo` and `nothing to redo` instead of putting the task in `done.txt` a second time.
- When one save takes several tasks out of `done.txt`, the red `… but done.txt still holds the task` message of the first refusal stays in the status bar: a later refusal or a grey `… the task was no longer in done.txt` no longer replaces it.

## [0.6.0] - 2026-10-17

### Changed

- A task made only of `+projects`, `@contexts`, `key:` words (`wait:` and a bare URL included), a priority or a date is refused, with `a task needs more than +projects, @contexts and key: words`, by `todo add`, `todo edit` and the popup, an empty line too. `todo reopen` and `r` in the history refuse such a task with `task 2 cannot be reopened: it is only +projects, @contexts and key: words`. An unchanged line and a line ended by an `x` typed in the popup are not checked, and lines already in `todo.txt` stay readable and can be completed.

### Fixed

- `D` pressed while the search hides every task due no longer switches to an empty `Due`: it says `nothing due matches the search` and leaves the filter and the search as they are.
- `H` pressed under `Due` or `Waiting`, which the history panel does not have, switches to `All tasks` instead of showing an empty history or one filtered without a marked entry; the list stays on `All tasks` when `H` is pressed back. A `+project` or `@context` filter is kept as before.
- `todo reopen` and `r` in the history drop the priority of the task, also on a `done.txt` line written by hand like `x (A) Pay rent`, which comes back as `Pay rent`. `u` after `x` still gives the task back with its priority.
- A line the popup refuses, empty or starting with `x` on an add, no longer closes it: the popup stays open with the text as typed and the reason in the status bar, and `Esc` closes it without writing.
- In the history, the status bar shows `r reopen`, `H back` and `? help` instead of the list's `edit`, `add`, `done` and `priority`, which the history refuses.
- The help under `?` says that `Tab` in the popup completes a `wait:` value too, not only a `+` or `@` word.

## [0.5.0] - 2026-10-15

### Changed

- In the `DETAILS` card, a long `Text` wraps instead of being cut by `…`, the lines after the first aligned under the value, and the card grows with it by taking rows from the list, which keeps 5 rows; a text still too long ends with `…` on its last line. The other rows are still cut by `…`.
- In the `DETAILS` card, the `Text` row keeps the `+projects` and `@contexts` ending the description, coloured as in the list; only the `key:value` words at the very end are left out of it. A `key:value` followed by a tag stays in the text.
- The help under `?` is one column that scrolls, with a scroll bar, instead of two side by side: `j`/`k` and the arrows move a line, `gg` and `G` jump to the ends, and `Esc`, `Enter`, `?` and `q` close it. Any other key no longer closes it.
- Completing a task, with `todo do` or `x` in the list, drops its `wait:` key:values with the space before each; an empty `wait:` and a `wait://` link stay, other words are untouched, and reopening does not bring the `wait:` back. Lines already in `done.txt` are left as written.

### Added

- In the popup's normal mode, `f` `F` `t` `T` followed by a character move to its next or previous occurrence, or just before or after it, and `d` and `c` take them; `;` repeats the last search and `,` reverses it, a failed search being kept too. The help lists them.
- In the interactive list, `yy` copies the line of the task under the cursor, as `Todo::to_line()` writes it (not the original bytes), to the clipboard through `pbcopy`, in the history too; the bar says `copied`, `no task under the cursor` or `could not copy: <reason>`. It needs `pbcopy`, so macOS.
- In the interactive list, `D` shows the tasks due, as the panel's `Due` entry does, from any filter; with no task due it says `nothing due`, and in the history it is refused.

## [0.4.0] - 2026-10-09

### Changed

- In the popup, the completion of `+projects`, `@contexts` and `wait:` values also lists the names of `done.txt`: counts and order still come from the task file alone, and a name found in `done.txt` only comes last, with 0.
- In the interactive list, `H` shows the history: the tasks of `done.txt`, numbered as `todo list --done` numbers them, the last completed first, in light grey and without groups, the names of the filter panel turning grey with them. The panel lists its `+projects` and `@contexts`, `/` searches it, and the filter and search in use are kept. It is read-only: `x`, `dd`, `o`, `Enter`, `p`, `u` and `Ctrl-R` answer `history is read-only`. `H` used to add a `DONE` group of the done tasks left in the task file; those are no longer listed, and `todo archive` moves them.
- In the popup, a task whose `x` is typed in front moves to `done.txt` when saved, as with `x` in the list, instead of staying in the task file marked done; `u` brings it back.
- In the interactive list, `x` moves the completed task to the end of `done.txt` and takes it off the list, as `todo do` does; it no longer marks a task pending again. `u` brings the task back at its place, priority included, and takes its line out of `done.txt`; `Ctrl-R` sends it again.
- `do`, `remove` and `reopen` print the task they handled on stdout, `done: (A) Call the bank`, coloured as `list` on a terminal; they used to print nothing, as `add` and `edit` still do.
- `todo do <number>` moves the completed task to the end of `done.txt` instead of leaving it, marked done, in the task file: the tasks after it move up one number, and `todo list --done` shows it.
- `todo reopen <number>` now takes a number of `done.txt`, the one `todo list --done` shows: the task is added to the end of the task file, pending again, and its line is removed from `done.txt`, whose other lines are left as written. A done task still in the task file is no longer reopened there: `todo archive` moves it first.

### Added

- In the history of the interactive list, `r` reopens the task under the cursor as `todo reopen` does: it goes to the end of the task file, pending, and its line leaves `done.txt`. It is the one key that writes from the history; back on the list, `u` undoes it, the line going to the end of `done.txt`.
- `todo archive` moves the done tasks of the task file to the end of `done.txt`, in the same folder, in the order of the file, and says how many. `done.txt` is created when it is missing; with no done task, it says `nothing to archive` and writes nothing.
- `todo list --done` lists `done.txt` alone, in the order of the file and numbered by position in it, and takes terms. It does not combine with `--due`; a missing `done.txt` is an empty list, `nothing done`.
- `todo list --due` lists the pending tasks whose `due:` date is today or past, and combines with terms.
- The filter panel has a `Due` entry under `All tasks` for those same tasks, shown only when there are some: red when one is overdue, yellow when they are all for today. A task added under it is due today unless its line holds a `due:` with a value.

### Removed

- `todo list --all`: `list` shows pending tasks only and `todo list --done` shows the history. A done task still in the task file is not listed until `todo archive` moves it. `todo list --all` and `todo list -a` are refused with a message and exit code 2, rather than read as terms that would hide tasks.

### Fixed

- A line ending in more than one carriage return, or a last line ending in one with no line break after it, is read without them, in the task file and in `done.txt`; one used to stay at the end of the task's text until the next save.

## [0.3.0] - 2026-10-07

### Added

- `todo edit <number> "<line>"` replaces a pending task with the line given. The creation date is kept unless the line carries one, a priority left out is removed, and a line equal to the task writes nothing. It is stricter than the popup: a done task and a line starting with `x` are refused.
- `todo reopen <number>` makes a done task pending again and clears its completion date. The priority dropped when the task was completed does not come back: `edit` sets one. A pending task is refused.

### Fixed

- `add` and `edit` take a text starting with `-`, such as `todo add "-5 degrees"`; it used to be read as an option and refused.
- The popup's cursor no longer vanishes when the line fills the field or the cursor is on a space where the line wraps; the completions and the `due:` calendar, which hang from it, used not to be drawn there, the calendar still taking the keys.
- A word such as `wait://figma`, which is not a `key:value`, no longer puts its task under `Waiting` nor shows among the `wait:` completions.
- A task file you may not write is no longer saved over: the save is refused with `permission denied`.
- A task file that is a symbolic link to a file not created yet gets that file created; the link used to be replaced by a regular file.
- A task file created by `todo` is readable and writable by its owner only, and the temporary file of a save is never readable by others first; an existing file keeps its mode.
- A save writes its temporary file under a name of its own, `<file>.<pid>.tmp`, and never over an existing one: a symbolic link left at `<file>.tmp` used to be written through and to replace the task file, and two saves at once shared the same temporary file.
- `do` on a task that is already done is refused with `task 2 is already done`; it used to give today's date to a done task that had no completion date.
- `todo` run with no command and without a terminal says `could not set up the terminal` and exits 1; it used to panic.
- A letter pressed with `Ctrl` or `Alt` no longer acts as the letter in the list, the filter panel, the popup's normal mode and its calendar: `Ctrl-D Ctrl-D` used to delete the task and `Ctrl-U` to undo.
- `add` refuses a text holding a line break or any other control character; a line break used to write several tasks at once, a done one among them.
- `list` prints a control character found in the file as `�` instead of sending it to the terminal.
- A paste in the popup or the search turns every control character into a space, not line breaks only, and so does opening a task of the file in the popup.
- A dated task whose `x` marker is typed in the popup is completed on the day and keeps its creation date; the creation date used to be taken for the completion date.
- Reopening a done task with no creation date whose text starts with `x` is refused, by `reopen` and by `x` in the list; its line was written back still starting with `x`, so the task stayed done and lost its completion date.

## [0.2.0] - 2026-10-03

### Added

- In the popup, `d` and `c` take any motion (`db`, `ce`, `d$`), `dd` empties the line and `cc` empties it to type it again.
- In the popup, `d` and `c` take the word under the cursor: `iw`, `aw`, `iW`, `aW`.
- In the popup, `u` and `Ctrl-R` undo and redo the changes made to the line.
- The keys of a command waiting for its end show on the right of the status bar, in the list and the popup.
- A `due:` date is red once past and yellow on the day, and typing `due:` in the popup opens a calendar to pick it.
- Tasks holding a `wait:` word are gathered under a `Waiting` entry of the filter panel, and the popup completes `wait:` values as it does projects and contexts.
- A details card under the list shows the task under the cursor.
- The popup's line is coloured as it is typed, and the terminal's cursor is a bar in insert mode and a block in normal mode.
- A documentation in `docs/`, published at <https://matthieuelie.github.io/rust-todo/>.

### Changed

- The whole screen is restyled in Catppuccin Mocha colours set as RGB, each zone in a rounded card: a terminal showing 24-bit colour is now needed.
- `key:value` words are greyed, URLs and times left plain.
- In the popup, a key that completes no command after `d` or `c` now only cancels it; it used to cancel it and then act. `Esc` and `Enter` follow the rule.
- A pending task whose `x` marker is typed in the popup is completed on the day.
- A task file that cannot be read back is no longer saved over by the interactive list.

### Removed

- The `--priority` flag of `add`: write the priority in the text, as in `todo add "(A) Call the bank"`.

### Fixed

- A paste whose lines end with a bare carriage return no longer writes that character into the task.
- A lone `-` as a search term no longer hides every task.
- The temporary file written on save takes the task file's mode before its content, and is removed when the save fails.
- A trailing space is dropped from a task's description on add and edit.
- An unset `HOME` no longer makes the program panic.

## [0.1.0] - 2026-09-26

First tagged version: the command line (`add`, `list`, `do`, `remove`) and the interactive list with its filter panel, search, priority groups, undo and popup.

[0.10.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.9.3...v0.10.0
[0.9.3]: https://github.com/MatthieuELIE/rust-todo/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/MatthieuELIE/rust-todo/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/MatthieuELIE/rust-todo/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.8.4...v0.9.0
[0.8.4]: https://github.com/MatthieuELIE/rust-todo/compare/v0.8.3...v0.8.4
[0.8.3]: https://github.com/MatthieuELIE/rust-todo/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/MatthieuELIE/rust-todo/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/MatthieuELIE/rust-todo/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.7.3...v0.8.0
[0.7.3]: https://github.com/MatthieuELIE/rust-todo/compare/v0.7.2...v0.7.3
[0.7.2]: https://github.com/MatthieuELIE/rust-todo/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/MatthieuELIE/rust-todo/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/MatthieuELIE/rust-todo/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/MatthieuELIE/rust-todo/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/MatthieuELIE/rust-todo/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/MatthieuELIE/rust-todo/releases/tag/v0.1.0
