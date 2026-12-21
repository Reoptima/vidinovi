# Source excerpts

Copyright © 2026 Reoptima. All rights reserved. These excerpts are published for reading; no licence is granted.

They are taken from the Vidinovi and Vidinovi Live source as of 2026-12-21 and show how the programs talk to the game, its files and its window, and how they read the keyboard and mouse. Two window class names are replaced with neutral ones.

- [01-telemetry](01-telemetry/) — the requests to the game's local web interface (`http://localhost:8111` by default) and how often each is made.
- [02-local-logs](02-local-logs/) — finding the game's log files and opening them for reading; saving the overlay's diagnostic journal to the desktop when you ask for it.
- [03-window](03-window/) — finding the game's window by its program's path, capturing a square of the window's picture for the map marks and a small corner of it, four times a second while the vehicle selection screen shows the marks, to notice a game window over the map; and the overlay's own windows. The marks stand in arcade and realistic air battles, “Nuclear Escalation” among them; there are none in simulator battles, and without marks no picture is captured.
- [04-input](04-input/) — reading key states and, only while there are map marks, mouse events; the hot key of “Edit over the game”, and the diagnostic journal of input, which is off by default.
- [05-browser-extension](05-browser-extension/) — the permissions of the browser extension for player statistics.

[SHA256SUMS](SHA256SUMS) lists the checksums of these files.
