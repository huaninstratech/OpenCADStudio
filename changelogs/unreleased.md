# OpenCADStudio - Unreleased (2026-12-23 to Present)

> **Summary:** The portable program does not look for updates by itself; the web bundle and the Android app of a release build again.

## This fork

### 🧭 The portable program

`OpenCADStudio-*-windows-*-portable.exe` no longer looks for a newer release when it starts, whatever Options › General said before: the two update switches are not shown there. Help › Check for Updates still asks on demand, and the installer is as it was. An installed program is also recognised when it was started from a path typed in another case (`c:\program files\…`).

### 🧭 Release packaging

v2026.53.6 could not build its web bundle or its Android app; the Linux and Windows packages were not affected. The merge of upstream had left the web build's hook with two names for one directory, and the right-click PDF converter's error box asked Android's stand-in for `rfd` for a message box it does not have. Both build again. Nothing changes in the application.
