# Offload columns viewer

A single-file viewer that shows any table of records as Miller columns:
each column is a table you can sort, filter, or split into groups, and
clicking a group opens the next column to the right with just that
group's rows.

## Open it

Double-click `columns.html`. It works from `file://`. It passed 31 of 31
checks in headless Chrome; Safari and Edge have not been tested. It uses no
network, no CDN, and no external fonts.

## Load data

- Embedded: a program replaces the text `/*OFFLOAD_DATA*/null` on the
  `const DATA = ...` line with JSON. Escape `</` as `<\/` if the JSON may
  contain `</script>`.
- Dropped: if the page has no embedded data it shows a drop zone. Drag a
  `.json` or `.jsonl` file onto the page (or use "Choose a file"). It is
  read in the browser and never uploaded. You can drop a new file at any
  time to replace the data.

Two shapes are accepted:

1. Sorted output: `{"tree": {...}, "items": [{"id", "label", "paths":
   [["A","B"]], "probabilities": {"A": 0.8, "none": 0.1}, ...}]}`.
   An item with no path, or whose `none` probability beats every named
   choice, is shown as **Unsorted**. Only the first path is used for
   "Category path level" splits; the others stay visible as fields.
2. A plain array of records, for example census rows with `path`,
   `name`, `ext`, `bytes`, `modified`, and `kind`.

`sample.json` is a 41-record example of the first shape.

## Splitting

- Column 1 shows every row as a table. Click a header to sort (click again
  to reverse, a third time to clear). **Columns** chooses which fields
  show. The filter box matches any field.
- **Split by** groups the column's rows by a field and lists the groups
  with counts and a share bar. Numbers, sizes, dates, and probabilities
  are grouped into ranges or months. When the data has a tree you can also
  split by **Category path level** 1, 2, and so on.
- Click a group (or press Enter) to open the next column with only that
  group's rows. Split that column again, as deep as you like.
- Rows with no value for the field fall into an **Unsorted** group that is
  always listed last, so nothing is hidden.
- In a column without a split, clicking a row opens a final column with
  every field of that record, including a probability bar for each choice
  and a "None of these fit" row.
- The breadcrumb shows the path of splits; click any step to go back.
  **Close** removes a column and everything to its right.
- Probabilities show as a thin bar plus a number.

## Export

Each column has **Copy CSV** (copies that column's rows, after filter and
sort) and **Download JSON** (the original records for those rows).

## Keyboard

Up and Down move between rows, Right opens the row and moves into the next
column, Left moves back, Home and End jump to the first and last row,
Enter opens the focused row, Escape closes the current column.
