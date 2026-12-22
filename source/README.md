# Source excerpts

Copyright © 2026 Reoptima. All rights reserved. These excerpts are published for reading; no licence is granted.

They are taken from the Vidinovi and Vidinovi Live source as of 2026-12-22 and show how the programs talk to the game, its files and its window, and how they read the keyboard. The class name of the overlay’s windows is replaced with a neutral one.

- [01-telemetry](01-telemetry/) — the requests to the game's local web interface (`http://localhost:8111` by default) and how often each is made.
- [02-local-logs](02-local-logs/) — finding the game's log files and opening them for reading; saving the overlay's diagnostic journal to the desktop when you ask for it.
- [03-window](03-window/) — finding the game’s window by its program’s path, and the overlay’s own windows: they are drawn over the game and let the mouse through. No picture of the game’s window is captured.
- [04-input](04-input/) — reading key states; the hot key of “Edit over the game” and the focus of its sheet, the one place where the overlay takes the mouse, on a window of its own; and the diagnostic journal of keys, which is off by default.
