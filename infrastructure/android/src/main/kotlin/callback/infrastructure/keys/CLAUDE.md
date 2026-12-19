# keys

Callback 8020 keypad, measured on the phone (Android 15 AppSupport, journal `k` codes, v0.1e). Screens use `PhoneKey`, never raw key codes for these keys.

| Key | Android code | Reaches apps |
|---|---|---|
| Left soft (top left) | 4 `BACK` | yes |
| Right soft (top right) | 82 `MENU` | yes |
| D-pad up / down / left / right | 19 / 20 / 21 / 22 | yes |
| D-pad centre | 23 `DPAD_CENTER` | yes |
| 1-9, 0 | 8-16, 7 | yes; the arrows printed on 5/7/9/0 send plain digits |
| `*` / `#` | 17 / 18 | yes; inside text fields the phone's T9 input uses them to switch mode |
| Call, End, F1, Commodore | none | no, the system handles them |
| F3 | none | no event seen |

There is no Delete or Clear key; deleting needs another key or an options menu.

Soft-key bar (`SoftKeyBar`, drawn by `CallbackActivity` like the built-in apps' bottom bar):
- Left label "Back" except on home screens (`isHomeScreen`), where Back is swallowed so the app never closes by accident.
- Right label set by a screen's `softKeys()` when it handles Menu in `onMenuKey()` (usually "Options"); without a label Menu passes through.
- Centre label names what OK does, only when not obvious from the focused view; `softKeys()` re-runs on every redraw and focus change.
- Labels are tappable: left finishes the screen, right calls `onMenuKey()`.
