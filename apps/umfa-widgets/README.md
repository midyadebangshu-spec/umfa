# Umfa Widgets

The desktop widgets there are, shown as they look, each with its sizes and an
"Add" button that puts it in the first free place on the home screen.

A widget is listed once its `metadata.json` has an `X-Umfa-Widget` entry (see
`core/src/lib.rs`), so a new one needs no change here. Its view must be plain
QtQuick with a `dark` property, and `now` if it shows the time. Clock, Calendar
and Search bar are marked today.

`preview.sh` shows the screen with the widgets of this checkout.

Not yet tried in Plasma: adding goes through Plasma's desktop scripting over
D-Bus. Dragging a widget onto the home screen is not built.
