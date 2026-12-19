# keys

Callback 8020 keypad, measured on the phone (Android 15 AppSupport, journal `k` codes, v0.1e). Screens use `PhoneKey`, never raw key codes for these keys.

| Key | Android code | Reaches apps |
|---|---|---|
| Left soft (top left) | 4 `BACK` | yes |
| Right soft (top right) | 82 `MENU` | yes |
| D-pad up / down / left / right | 19 / 20 / 21 / 22 | yes |
| D-pad centre | 23 `DPAD_CENTER` | yes |
| 1-9, 0 | 8-16, 7 | yes; the arrows printed on 5/7/9/0 send plain digits |
| `*` / `#` | 17 / 18 | yes, unless the phone's T9 input is open (green bar): it takes them (`*` case Abc/ABC/abc, `#` abc/123/T9) Android keeps it open after focus leaves a text field, so `CallbackActivity` closes it whenever focus moves to a non-text view |
| Call, End, F1, Commodore | none | no, the system handles them |
| F3 | none | no event seen |

There is no Delete or Clear key; deleting needs another key or an options menu.

Soft-key bar (`SoftKeyBar`, drawn by `CallbackActivity` like the built-in apps' bottom bar):
- Left label "Back" except on home screens (`isHomeScreen`), where Back is swallowed so the app never closes by accident.
- Right label "Options" whenever the screen's `options()` is non-empty; Menu (or tapping the label) opens `OptionsPanel`: drawn inside the screen (no dialog) right above the bar, over a `Palette.SCRIM` that fades the content but never the bar, flush right with a `SpacingDp.LARGE` gap on the left, `Palette.MENU` background, centred entries. While open the bar reads Back / Close: Back goes up one `MenuOption.Submenu` level (closing at the top), Menu closes fully, tapping outside closes. Content cannot take focus while open; focus returns afterwards. A `MenuOption.Action` closes the panel, then runs through `mutate`. `options(target)` gets the focused view (or the view passed to `openOptions(view)`, e.g. from a long-press in touch mode, where taps never focus), so entries can depend on its `tag`. Screen-wide entries go last after a `MenuOption.Separator`. Without options Menu passes through.
- Centre label names what OK does, only when not obvious from the focused view; `softKeys()` re-runs on every redraw and focus change.
- Labels are tappable and do what their key does.
