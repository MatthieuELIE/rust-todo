# Listing

`todo list` shows the pending tasks, and its terms narrow them down.
A task is listed when its line contains every term, and a leading `-` excludes instead.

```sh
todo list +finance        # tasks with +finance
todo list -@phone         # tasks without @phone
todo list +finance -@phone
```

![Plain-shell output of todo list: eleven coloured tasks, the due date of task 1 in red, that of task 2 in yellow, and task 7 wrapped onto a second line](images/cli.png)

`+` and `@` are plain characters, so `-+work` hides the `+work` tasks.
Terms are compared as case-insensitive literal substrings.
`--due` keeps the pending tasks due today or past, `--sleeping` the sleeping ones, and `--done` lists `done.txt`, from a date on with `--since`; all of them are described below.

## Details

### Terms

A date is a term like any other: `todo list 2026-09` finds what was created in September, and `todo list --done 2026-09` what was created or completed then.
Flags go before terms.
In `todo list +work --due`, `--due` is one more term, excluding `-due`, and the tasks that are not due stay listed.

### Due tasks

`--due` keeps the pending tasks holding a `due:` date that is today or past.
It combines with the terms after it: `todo list --due +work`.
A done task is never due, and a `due:` that is not a `YYYY-MM-DD` date is ignored.
A sleeping task stays out of it even when it is due.

### Sleeping tasks

A pending task whose `t:` date is after today is sleeping: `list` leaves it out, with or without terms, until that day.
`--sleeping` lists the sleeping tasks only, and combines with the terms after it: `todo list --sleeping +work`.
With none, it says `nothing sleeping`.
`--sleeping` does not combine with `--due` nor with `--done`.

### Done tasks

`--done` lists `done.txt`, the file `todo do` and `todo archive` fill, instead of the task file.
Its lines are in the order of the file, numbered by their position in it, and filtered by the terms after it.
Blank lines are not counted.

A line of `done.txt` that is not a done task is listed as it is.
A done one is listed as `todo` would write it, without the priority a line such as `x (A) Pay rent` holds.
A done task is never sleeping, so its `t:` hides nothing here.
`--done` does not combine with `--due`.

### Done since a date

`--since` keeps the done tasks completed on a `YYYY-MM-DD` date or after: `todo list --done --since 2026-11-10`.
The day given is included, so today's date lists what was done today.
A line without a completion date is left out, and so is a line that is not a done task.
The tasks keep the order and the numbers of `done.txt`, and the terms after it narrow the period: `todo list --done --since 2026-11-10 +work @review`.
Like the flags, it goes before the terms; further on, it is one more term.
With none in the period, it says `nothing done`, or `no matching task` with terms.

`--since` needs `--done`, and does not combine with `--due` nor with `--sleeping`.
A value that is not an existing `YYYY-MM-DD` date, such as `tomorrow` or `2026-02-30`, is refused with a message that names it.

### Pending tasks only

`list` shows pending tasks only.
A done task still in the task file, one typed by hand, is not listed until `todo archive` moves it.
The former `--all`, or `-a`, is refused when it comes first, where the flag used to go; further on it is a term like any other.

### Order

Tasks with a priority come first, A to E, then the rest.
Ties keep the file order.

### Colours

stdout carries task lines only, coloured when it is a terminal, otherwise plain todo.txt lines.
`NO_COLOR` and the config's `name` decide the colours, see [Configuration](config.md#no_color).

Each element of a line has its own style:

- the priority is a badge, ` A ` in its colour on a dark background (A pink, B green, C blue, D lavender, E sky);
- the creation date is greyed;
- `+projects` are mauve and `@contexts` teal;
- `key:value` words such as `wait:figma` are greyed too: a key starting with a letter, then a value, so that URLs and times like `10:30` keep their plain style;
- a `due:` date is red and bold once past and yellow and underlined on the day, in every theme; later, or when it is not a `YYYY-MM-DD` date, it is greyed like any `key:value`;
- a done task is greyed and struck through as a whole, whatever its due date.

A control character found in a line of the file, such as a terminal escape sequence, is printed as `�`, so that a line cannot drive the terminal.
An empty listing says so on stderr and still exits 0.

### Differences from `todo.sh`

- Terms are literal substrings, not `grep` regular expressions: for an OR, pipe into `grep -i 'a\|b'`.
- Ties in the sort keep the file order instead of going alphabetical.
- `list` never shows done tasks: `list --done` shows `done.txt`.
- No `TODO: N of M tasks shown` footer.
