# Interactive list

`todo` with no command opens the list full screen, meant for a terminal popup kept open a few seconds.
Every change is written at once, and `q` quits without asking.
Adding and editing a task happen in [the popup](popup.md).

![The list: the filter panel on the left, tasks grouped by priority, and the details of the task under the cursor](images/list.png)

The screenshots use the `catppuccin-mocha` theme; the default theme follows the terminal, see [config](config.md).

## Keys

| Key | Action |
| --- | --- |
| `j` `k`, `↓` `↑` | move |
| `gg`, `G` | top, bottom |
| `Enter` | edit the task in the popup |
| `o` | add a task in the popup, typed as for `todo add` |
| `x` | complete: the task moves to `done.txt` |
| `dd` | delete |
| `yy` | copy the task's line to the clipboard, through `pbcopy`; in the history too |
| `gx` | open a key:value of the task with the program set for its key in [config](config.md#open); in the history too |
| `p` then `a` to `e` | set the priority; `p` then `Space` clears it |
| `u`, `Ctrl-R` | undo, redo |
| `zM`, `zR` | fold, unfold every priority group |
| `za` | fold or unfold the group under the cursor |
| `/` | search, filtering at each letter |
| `D` | show the tasks due, as the panel's `Due` entry does |
| `H` | show the history, the tasks of `done.txt`, or go back to the list |
| `r` | in the history, reopen the task: it moves back to the task file |
| `Tab` | move to the filter panel |
| `Esc` | drop the filter and the search |
| `?` | show the keys, also from the filter panel, the popup's normal and visual modes and its calendar |
| `q`, `Ctrl-C` | quit |

## Use it in a herdr popup

In [herdr](https://herdr.dev), a key opens the list in a popup from `~/.config/herdr/config.toml`:

```toml
[[keys.command]]
key = "prefix+t"
type = "popup"
command = "todo"
description = "todo list"
width = "80%"
height = "75%"
```

## Details

### Reload

When the file changes on disk while the list is open, the list is reloaded.
The key pressed at that moment is ignored.
A command under way, such as a first `d`, is dropped.

### Two-key commands

`gg`, `gx`, `dd`, `yy`, `p`, `zM`, `zR` and `za` wait for their second key without a timer, and any other key drops them and acts.
After `p`, in the list and the popup alike, any key but `a` to `e` and `Space` is ignored.
The status bar then says `Priority is a to e, or space`.

A key pressed with `Ctrl` or `Alt` does nothing in the list, the filter panel, the popup's normal and visual modes and its calendar unless it is listed.
`Ctrl-D` is not `d`, and it drops a command waiting for its second key.

### Completing a task

`x` stamps the task with today's date, adds it to the end of `done.txt` and takes it off the list, as `todo do` does.
`u` is the way back.
A done task still in the task file, one typed by hand, is not listed: `todo archive` moves it to `done.txt`.

### Opening a key:value

`gx` runs the program that the `[open]` table of [`config.toml`](config.md#open) sets for the key of a key:value of the task under the cursor, with the value as its only argument.
The first key:value of the line whose key is in the table is the one opened, without a menu: with `ticket = …` set, `gx` on `Review ticket:audit-03/09 pr:42` opens `audit-03/09`.
The program runs detached and the list does not wait for it, so the list stays as it was; what the program gets is described under [`[open]`](config.md#open).

When no key:value of the task has a program, the status bar says `No key:value of the task has a program under [open]`, as it does when the table is empty or missing.
When the program cannot be started, because it does not exist or is not executable, it says `Could not open <program path>: <reason>`, the reason as the system gives it.
A program that starts and then fails says nothing.

`gx` writes nothing, so it works in the history, on the task of `done.txt` under the cursor, and while the task file cannot be read.

### Help

![The key help over the list, LIST in peach: the keys of the list, the filter panel, the search, the popup's insert and normal modes and the first keys of its visual mode, with a scrollbar and a j/k scroll hint for the rest](images/help.png)

`?` shows every key, grouped by mode, each mode's name in a block like the status bar's.
The mode you opened it from is in peach, the others greyed.
Opened from the list of the history, the `LIST` section is titled `HISTORY`, its keys unchanged.
The list, the filter panel and the search are in the left column, the popup's insert and normal modes and the calendar in the right one; a terminal too narrow for two columns gets one.

When the box does not fit the height, it scrolls.
`j` and `k` (or the arrows) move a line, and `gg` and `G` jump to the top and the bottom.
A scroll bar on the right shows where you stand, and the bottom border says `j/k scroll`.

`Esc`, `Enter`, `?` and `q` close it, back to where it was opened, with the popup, its text, its mode and its calendar's date as they were.
Any other key does nothing, and `Ctrl-C` quits.
Opened again, it starts from the top.

`?` is a character typed in the popup's insert mode and in the search, so it opens nothing there.

### Screen

The rows are those of `todo list`: same numbers, order and colours, except that a pending row drops its creation date in a list card narrower than 64 columns, then its priority badge under 53, so the text keeps its room, and a row wider than the card, the history's included, ends with `…` where it is cut, Details holding the rest of the text; a late `due:` date is red and bold, one due today yellow and underlined, a later one neither.
An empty list says `nothing to do, o adds a task`, or `no matching task` under a filter or a search.
The screen takes the colours of the [theme](config.md): by default the terminal's own, with its background and text colour.

With the `catppuccin-mocha` theme, it takes Mocha's mantle (`#181825`), the background herdr gives its popups with its `catppuccin` theme, and Mocha's `text` colour.

Text is greyer the less it needs reading: labels, section names and the history, then dates, counts and `key:value` words.
The panel, the list and the details sit each in its own card, a column or a row apart.
The card that gets the keys has a thick frame (`┏━┓`) bordered in peach, the others a rounded one (`╭─╮`); the thick frame stays in every theme, so the active zone shows without colour.
The popups float over them on a lighter background.
In a terminal of fewer than 70 columns the list is alone, over the full width, and `Tab` shows the filter panel in place of the list; see [Filter panel](#filter-panel).
At 70 columns and more the panel and the list stand side by side.
In a terminal of fewer than 40 columns or fewer than 10 rows, a message says `terminal too small, 40x10 needed` in place of the whole screen, the status bar included; the keys keep their effect, so `q` in the list and `Ctrl-C` quit, and from 40×10 the list is drawn.
In a terminal of fewer than 30 rows, the details card is hidden and the list takes the whole height: at 80×24, eleven tasks in four priority groups fit on screen.

The row under the cursor is marked `→`.
It is peach on a lighter background where the keys go, the list or the panel after `Tab`, and grey without background in the other.

The status bar shows the mode in a peach block and the active filters coloured as in the list on the left, `? help` on the right.
In `INSERT` and `SEARCH` and while the help is open, which shows a `HELP` block, there is nothing on the right.
A message shows as a toast in place of the filters, for three seconds whatever keys are pressed, in green when something was done, grey when it only says what happened, red when something was refused; see [Messages](messages.md#interactive-list).

While a command waits for its end, in the list or the popup, the keys typed so far, such as `d` or `ci`, show in peach on the right, just left of `? help`.

### Undo

`u` steps back through the changes made since the list was opened, and `Ctrl-R` steps forward again.
Each step restores the whole list, so undoing `x` brings the task back at its place with the priority dropped when it was done. The list remembers the last 100 changes; an older one is forgotten without a message.

Undoing `x` also reads `done.txt` again and takes out its last line equal to the task.
When the line is no longer there the task comes back all the same and the status bar says so.
`Ctrl-R` sends it to `done.txt` again.

`done.txt` is not watched: a change made to it elsewhere shows at the next read.
These steps are not saved: they are lost when the list closes or the file is reloaded, and when a task brought back by `u` or `r` could not leave `done.txt`.

### History

![The history view: the five lines of done.txt in light grey, numbered from 5 down to 1, the last line first, and the filter panel counting their projects and contexts](images/history.png)

`H` swaps the content of the list for `done.txt`, the file next to the task file that `x` and `todo do` fill, and `H` again brings the task file back.
The tasks are numbered by their position in `done.txt`, as `todo list --done` numbers them, and listed from the last line up, so the task completed last comes first.
There are no groups.

Their lines are in light grey, not struck through, and the names of the filter panel turn the same grey: the status bar shows `HISTORY` in place of `LIST`, or `PANEL` when the filter panel has the keys.
The details keep their colours.

The panel lists the `+projects` and `@contexts` of the history, without `Due`, `Waiting` and `Sleeping`.
`/` searches it, and the search in use is kept when `H` is pressed, either way, with a `+project` or `@context` filter.
`H` pressed under `Due`, `Waiting` or `Sleeping`, which the history panel does not have, switches to `All tasks`, and the list stays on it when `H` is pressed back.

The history is read-only but for one key.
These keys are refused there with `history is read-only`:

- `x`, `dd`, `o`, `Enter`
- `p`, `u`, `Ctrl-R`, `D`

`r` reopens the task under the cursor, as `todo reopen` does with its number.
The task goes to the end of the task file, pending and without its completion date or its priority, its line leaves `done.txt`, whose other lines are left as written, and the status bar says `Task reopened, press H then u to undo`.
A line that is not a done task, or that `todo reopen` would refuse, is refused in the same words, a task with no text word included.

Outside the history `r` does nothing.

A reopen is undone from the list, not from the history.
After `H`, `u` takes the task off the task file and adds its line to the end of `done.txt`, not where it was, and `Ctrl-R` reopens it again.

`done.txt` is read when the list opens, at each `H`, when the task file is reloaded and after the list itself moves a task to or from it.
A line of `done.txt` without its `x` is shown as written.
With no `done.txt`, or an empty one, the list says `nothing done`.

### Priority groups

![PRIORITY B folded into its header, the cursor on it, so the details card is empty](images/groups.png)

When a task on screen has a priority, the list is grouped under `PRIORITY A` to `PRIORITY E`, `NO PRIORITY`.
Each header shows how many tasks it holds, with a blank row before each group but the first.

`zM` folds every group into its header, `zR` unfolds them all, and `za` folds or unfolds one.
The cursor can stand on a folded header, where `x`, `dd`, `p` and `Enter` do nothing and `yy` and `gx` say `no task under the cursor`.
Folds are not remembered: the list opens unfolded, and a group that leaves the screen comes back unfolded.

### Details card

Under the list, a `DETAILS` card shows the task under the cursor.
It holds its priority, its text without the `key:value` words ending it, its creation date and `due:` value, coloured and, once late, bold as in the list, underlined on the day, its projects and contexts, and its other `key:value` words.
A task of the history shows its completion date in place of the priority, and its `due:` date is not coloured.
A task with no priority leaves the first row empty, without its `Priority` label, and a task with no `due:` shows no `Due` label beside its creation date.

A long text wraps, the lines after the first aligned under the value, and the card grows with it only into the rows the list leaves empty below its last row, so the list does not move when the cursor passes over a long task.
A text still too long ends with `…` on its last line, and any other value too long for its place ends with `…`.
The zone stays empty when the cursor is on a folded group, and it is hidden in a terminal of fewer than 30 rows.

### Filter panel

![The filter panel on its Due entry, in red: the list holds an overdue task, its date in red, and one due today, in yellow](images/due.png)

The panel on the left lists these entries:

- `All tasks`
- `Due` when a task is due
- `Waiting` when a task shown waits
- `Sleeping` when a task sleeps
- every `+project` and `@context` of the tasks shown, under `PROJECTS` and `CONTEXTS` headers, with how many tasks each shows

Moving through it with `j` and `k`, or the arrows, filters the list, `Esc` goes back to `All tasks`, and `Tab` or `Enter` returns to the list.
When the last task of the selected entry goes, the panel goes back to `All tasks`.
`?` shows the keys and `q` quits, as in the list.

Below 70 columns the panel is not beside the list: `Tab` shows it in place of the list, over the full width, and `Tab` or `Enter` brings the list back.
There a name too long for the panel ends with `…`, its count still shown.
The keys of the panel are the same; only what is on screen follows the focus.

A panel entry shows the tasks with that exact word, case included: `+rust` leaves out `+rust-todo`, and `+Books` and `+books` are two entries.

`Due` shows the pending tasks whose `due:` date is today or past, as `todo list --due` does.
Its name is red when one of them is overdue and yellow when they are all for today, and it keeps that colour while selected.
A task added under `Due` gets `due:` with today's date, unless its line holds a `due:` with a value already.

From the list, `D` goes straight to `Due` whatever the filter in use, the search kept, and `Esc` goes back to `All tasks`.
With no task due it says `No task due`, and when the search hides every task due it says `No due task matches the search`, and changes nothing.

`Waiting` shows the tasks holding a `wait:` key:value, such as `Update the drawing wait:designer`.
`/wait:figma` narrows it to one.

`Sleeping` shows the pending tasks whose `t:` date is after today, as `todo list --sleeping` does, and only there are they shown: `All tasks`, `Due`, `Waiting` and every project and context leave them out, and do not count them.
A task wakes up on the day of its `t:`, and comes back under the other entries.
The keys act on a sleeping task as on any other, and a task added under `Sleeping` gets nothing and the panel goes back to `All tasks`.

### Search

![The search line in the status bar, SEARCH /of, and the list filtered to the two offsite tasks](images/search.png)

`/` opens the search line in the status bar, empty even when a search was kept, and the list filters at each letter; `Backspace` erases the last one.
The search is terms as for `todo list`, and it applies on top of a panel filter.
`Enter` keeps it and goes back to the list, and `Esc` clears it.
